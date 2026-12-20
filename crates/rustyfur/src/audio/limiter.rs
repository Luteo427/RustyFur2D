use super::{gain_step, sample_peak, AudioLimiter2D};

pub(super) struct Limiter {
    gain: f32,
}

impl Default for Limiter {
    fn default() -> Self {
        Self { gain: 1.0 }
    }
}

impl Limiter {
    pub(super) fn apply(
        &mut self,
        samples: &mut [f32],
        channels: u16,
        sample_rate: u32,
        settings: AudioLimiter2D,
        silent: bool,
    ) {
        if silent || !settings.enabled || !settings.has_valid_settings() {
            self.gain = 1.0;
            return;
        }
        let ceiling = 10.0_f32.powf(settings.ceiling_db / 20.0);
        let release = gain_step(sample_rate, settings.release_ms);
        for frame in samples.chunks_exact_mut(usize::from(channels)) {
            let peak = sample_peak(frame);
            // Pull down all channels together on this frame and recover gradually.
            let required = ceiling / peak.max(ceiling);
            self.gain = (self.gain + (1.0 - self.gain) * release).min(required);
            for sample in frame {
                *sample = (*sample * self.gain).clamp(-ceiling, ceiling);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn caps_the_first_peak_preserves_balance_and_recovers_gradually() {
        let mut limiter = Limiter::default();
        let settings = AudioLimiter2D {
            enabled: true,
            ..Default::default()
        };
        let ceiling = 10.0_f32.powf(-1.0 / 20.0);
        let mut impulse = [-2.0, 0.5];
        limiter.apply(&mut impulse, 2, 1000, settings, false);
        assert_eq!(impulse, [-ceiling, ceiling * 0.25]);

        let mut quiet = [0.1; 500];
        limiter.apply(&mut quiet, 1, 1000, settings, false);
        assert!(quiet[0] < 0.05 && quiet[99] > 0.075);
        assert!((quiet[499] - 0.1).abs() < 0.001);

        let mut dry = [2.0];
        limiter.apply(&mut dry, 1, 1000, AudioLimiter2D::default(), false);
        assert_eq!(dry, [2.0]);
    }
}
