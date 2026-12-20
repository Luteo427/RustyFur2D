use super::AudioFilters2D;

#[derive(Default)]
pub(super) struct BusFilters {
    high_pass: OnePole,
    low_pass: OnePole,
}

impl BusFilters {
    pub(super) fn apply(
        &mut self,
        samples: &mut [f32],
        channels: u16,
        sample_rate: u32,
        filters: AudioFilters2D,
        silent: bool,
    ) {
        if silent {
            samples.fill(0.0);
            self.high_pass.reset();
            self.low_pass.reset();
            return;
        }
        self.high_pass
            .apply(samples, channels, sample_rate, filters.high_pass_hz, true);
        self.low_pass
            .apply(samples, channels, sample_rate, filters.low_pass_hz, false);
    }
}

#[derive(Default)]
struct OnePole {
    delay: Vec<f32>,
}

impl OnePole {
    fn reset(&mut self) {
        self.delay.fill(0.0);
    }

    fn apply(
        &mut self,
        samples: &mut [f32],
        channels: u16,
        sample_rate: u32,
        cutoff: Option<f32>,
        high_pass: bool,
    ) {
        let Some(cutoff) = cutoff.filter(|hz| hz.is_finite()) else {
            self.reset();
            return;
        };
        // The output device may run at a lower sample rate than the authored cutoff permits.
        let normalized = (cutoff / sample_rate as f32).clamp(0.000_01, 0.49);
        let k = (std::f32::consts::PI * normalized).tan();
        let feedback = (1.0 - k) / (1.0 + k);
        let b0 = if high_pass { 1.0 } else { k } / (1.0 + k);
        let b1 = if high_pass { -b0 } else { b0 };
        let channels = usize::from(channels);
        self.delay.resize(channels, 0.0);
        for frame in samples.chunks_exact_mut(channels) {
            for (sample, delay) in frame.iter_mut().zip(&mut self.delay) {
                let filtered = b0 * *sample + *delay;
                let next_delay = b1 * *sample + feedback * filtered;
                *delay = if next_delay.abs() < 1e-20 {
                    0.0
                } else {
                    next_delay
                };
                *sample = filtered;
            }
        }
    }
}
