use rodio::Source;
use std::time::Duration;

/// Prepend complete silent frames. A large delay does not allocate samples or overflow their count.
pub(super) struct DelayedClip<S> {
    source: S,
    delay: Duration,
    remaining: u128,
}
impl<S: Source<Item = i16>> DelayedClip<S> {
    pub(super) fn new(source: S, delay: Duration) -> Self {
        let mut clip = Self {
            source,
            delay,
            remaining: 0,
        };
        clip.remaining = clip.silence_samples(delay);
        clip
    }
    fn silence_samples(&self, duration: Duration) -> u128 {
        let frames = (duration.as_nanos() * u128::from(self.source.sample_rate()) + 500_000_000)
            / 1_000_000_000;
        frames * u128::from(self.source.channels())
    }
}
impl<S: Source<Item = i16>> Iterator for DelayedClip<S> {
    type Item = i16;
    fn next(&mut self) -> Option<i16> {
        if self.remaining == 0 {
            return self.source.next();
        }
        self.remaining -= 1;
        Some(0)
    }
}
impl<S: Source<Item = i16>> Source for DelayedClip<S> {
    fn channels(&self) -> u16 {
        self.source.channels()
    }
    fn sample_rate(&self) -> u32 {
        self.source.sample_rate()
    }
    fn current_frame_len(&self) -> Option<usize> {
        if self.remaining == 0 {
            self.source.current_frame_len()
        } else {
            // Conversion code expects complete frames when channel count changes.
            let channels = usize::from(self.channels().max(1));
            Some(
                self.remaining
                    .min((usize::MAX / channels * channels) as u128) as usize,
            )
        }
    }
    fn total_duration(&self) -> Option<Duration> {
        self.source.total_duration()?.checked_add(self.delay)
    }
    fn try_seek(&mut self, pos: Duration) -> Result<(), rodio::source::SeekError> {
        self.source.try_seek(pos.saturating_sub(self.delay))?;
        self.remaining = self.silence_samples(self.delay.saturating_sub(pos));
        Ok(())
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn delay_stays_channel_aligned_and_maximum_delay_can_stream() {
        let src = || rodio::buffer::SamplesBuffer::new(2, 44100, vec![42i16, 17]);
        assert_eq!(
            DelayedClip::new(src(), Duration::from_nanos(22676)).collect::<Vec<_>>(),
            [0, 0, 42, 17]
        );
        assert_eq!(
            DelayedClip::new(src(), Duration::MAX)
                .take(4)
                .collect::<Vec<_>>(),
            [0; 4]
        );
    }
}
