use super::AudioEqualizer2D;

#[derive(Default)]
pub(super) struct Equalizer {
    low: Biquad,
    mid: Biquad,
    high: Biquad,
}

impl Equalizer {
    pub(super) fn apply(
        &mut self,
        samples: &mut [f32],
        channels: u16,
        sample_rate: u32,
        settings: AudioEqualizer2D,
        silent: bool,
    ) {
        if silent || !settings.enabled || !settings.has_valid_settings() {
            self.low.reset();
            self.mid.reset();
            self.high.reset();
            return;
        }
        for (stage, band, gain) in [
            (&mut self.low, Band::Low, settings.low_db),
            (&mut self.mid, Band::Mid, settings.mid_db),
            (&mut self.high, Band::High, settings.high_db),
        ] {
            if gain == 0.0 {
                stage.reset();
            } else {
                stage.apply(
                    samples,
                    usize::from(channels),
                    band.coefficients(sample_rate, gain),
                );
            }
        }
    }
}

#[derive(Default)]
struct Biquad {
    delays: Vec<[f64; 2]>,
}

impl Biquad {
    fn reset(&mut self) {
        self.delays.fill([0.0; 2]);
    }

    fn apply(&mut self, samples: &mut [f32], channels: usize, coefficients: Coefficients) {
        self.delays.resize(channels, [0.0; 2]);
        let [b0, b1, b2] = coefficients.b;
        let [a1, a2] = coefficients.a;
        for frame in samples.chunks_exact_mut(channels) {
            for (sample, delays) in frame.iter_mut().zip(&mut self.delays) {
                let input = f64::from(*sample);
                let output = b0 * input + delays[0];
                let next = [
                    b1 * input - a1 * output + delays[1],
                    b2 * input - a2 * output,
                ];
                *delays = next.map(|delay| if delay.abs() < 1e-30 { 0.0 } else { delay });
                *sample = output as f32;
            }
        }
    }
}

struct Coefficients {
    b: [f64; 3],
    a: [f64; 2],
}

enum Band {
    Low,
    Mid,
    High,
}

impl Band {
    fn coefficients(self, rate: u32, gain_db: f32) -> Coefficients {
        let hz = match self {
            Self::Low => 200.0,
            Self::Mid => 1000.0,
            Self::High => 4000.0,
        };
        let frequency = (hz / f64::from(rate)).min(0.45);
        let (sin, cos) = (std::f64::consts::TAU * frequency).sin_cos();
        let gain = 10.0_f64.powf(f64::from(gain_db) / 40.0);

        // Shelves use S = 1 and the peaking band uses Q = 1.
        // https://www.w3.org/TR/audio-eq-cookbook/
        let sum = gain + 1.0;
        let difference = gain - 1.0;
        let shelf = sin * (2.0 * gain).sqrt();
        let alpha = sin / 2.0;
        let (b, [a0, a1, a2]) = match self {
            Self::Low => (
                [
                    gain * (sum - difference * cos + shelf),
                    2.0 * gain * (difference - sum * cos),
                    gain * (sum - difference * cos - shelf),
                ],
                [
                    sum + difference * cos + shelf,
                    -2.0 * (difference + sum * cos),
                    sum + difference * cos - shelf,
                ],
            ),
            Self::Mid => (
                [1.0 + alpha * gain, -2.0 * cos, 1.0 - alpha * gain],
                [1.0 + alpha / gain, -2.0 * cos, 1.0 - alpha / gain],
            ),
            Self::High => (
                [
                    gain * (sum + difference * cos + shelf),
                    -2.0 * gain * (difference + sum * cos),
                    gain * (sum + difference * cos - shelf),
                ],
                [
                    sum - difference * cos + shelf,
                    2.0 * (difference - sum * cos),
                    sum - difference * cos - shelf,
                ],
            ),
        };
        Coefficients {
            b: b.map(|coefficient| coefficient / a0),
            a: [a1 / a0, a2 / a0],
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tone_gain_db(settings: AudioEqualizer2D, hz: f32) -> f32 {
        const RATE: u32 = 48_000;
        let dry: Vec<f32> = (0..RATE / 4)
            .map(|frame| (std::f32::consts::TAU * hz * frame as f32 / RATE as f32).sin())
            .collect();
        let mut wet = dry.clone();
        Equalizer::default().apply(&mut wet, 1, RATE, settings, false);
        let power = |samples: &[f32]| {
            samples[samples.len() / 2..]
                .iter()
                .map(|value| value * value)
                .sum::<f32>()
        };
        10.0 * (power(&wet) / power(&dry)).log10()
    }

    #[test]
    fn shelves_and_bell_change_their_own_ranges_by_the_authored_gain() {
        let neutral = AudioEqualizer2D {
            enabled: true,
            ..Default::default()
        };
        let low = AudioEqualizer2D {
            low_db: 6.0,
            ..neutral
        };
        assert!((tone_gain_db(low, 40.0) - 6.0).abs() < 0.1);
        assert!(tone_gain_db(low, 6_000.0).abs() < 0.1);
        let mid = AudioEqualizer2D {
            mid_db: -9.0,
            ..neutral
        };
        assert!((tone_gain_db(mid, 1_000.0) + 9.0).abs() < 0.1);
        assert!(tone_gain_db(mid, 50.0).abs() < 0.1);
        let high = AudioEqualizer2D {
            high_db: 6.0,
            ..neutral
        };
        assert!((tone_gain_db(high, 12_000.0) - 6.0).abs() < 0.1);
        assert!(tone_gain_db(high, 100.0).abs() < 0.1);
        assert_eq!(tone_gain_db(neutral, 1_000.0), 0.0);
    }
}
