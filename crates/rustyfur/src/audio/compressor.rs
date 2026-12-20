use super::{gain_step, sample_peak, AudioCompressor2D};

pub(super) struct Compressor {
    gain: f32,
}

impl Default for Compressor {
    fn default() -> Self {
        Self { gain: 1.0 }
    }
}

impl Compressor {
    pub(super) fn apply(
        &mut self,
        samples: &mut [f32],
        channels: u16,
        sample_rate: u32,
        settings: AudioCompressor2D,
        silent: bool,
    ) {
        if silent || !settings.enabled || !settings.has_valid_settings() {
            self.gain = 1.0;
            return;
        }
        let threshold = 10.0_f32.powf(settings.threshold_db / 20.0);
        let makeup = 10.0_f32.powf(settings.makeup_db / 20.0);
        let exponent = settings.ratio.recip() - 1.0;
        let attack = gain_step(sample_rate, settings.attack_ms);
        let release = gain_step(sample_rate, settings.release_ms);

        for frame in samples.chunks_exact_mut(usize::from(channels)) {
            // Link the channels so a transient on one side preserves the stereo balance.
            let peak = sample_peak(frame);
            let target = if peak > threshold {
                (peak / threshold).powf(exponent)
            } else {
                1.0
            };
            let step = if target < self.gain { attack } else { release };
            self.gain += (target - self.gain) * step;
            let gain = self.gain * makeup;
            for sample in frame {
                *sample *= gain;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn attack_and_release_change_gain_over_time_and_makeup_applies_afterwards() {
        let mut compressor = Compressor::default();
        let settings = AudioCompressor2D {
            enabled: true,
            threshold_db: -20.0,
            attack_ms: 10.0,
            release_ms: 100.0,
            ..Default::default()
        };
        let mut loud = [1.0; 200];
        compressor.apply(&mut loud, 1, 1000, settings, false);
        assert!(loud[0] > 0.9 && loud[9] < 0.6);
        assert!((loud[199] - 0.1778).abs() < 0.001);

        let mut quiet = [0.05; 500];
        compressor.apply(&mut quiet, 1, 1000, settings, false);
        assert!(quiet[0] < 0.01 && quiet[99] > 0.034);
        assert!((quiet[499] - 0.05).abs() < 0.001);

        let mut quiet = [0.05; 2];
        compressor.apply(
            &mut quiet,
            1,
            1000,
            AudioCompressor2D {
                makeup_db: 6.0,
                ..settings
            },
            false,
        );
        assert!((quiet[1] - 0.0998).abs() < 0.002);
    }
}
