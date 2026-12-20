/// Caps catch-up after a stall; simulation always receives a constant step.
pub struct FixedClock {
    accumulator: f64,
    step: f64,
}
impl Default for FixedClock {
    fn default() -> Self {
        Self {
            accumulator: 0.0,
            step: 1.0 / 60.0,
        }
    }
}
impl FixedClock {
    pub fn tween_times(&self) -> (f32, f32) {
        ((self.accumulator / self.step).clamp(0.,1.) as f32, self.accumulator as f32)
    }
    pub fn push(&mut self, dt: f64) {
        self.accumulator += dt.clamp(0.0, 0.25);
    }
    pub fn take_step(&mut self) -> Option<f32> {
        if self.accumulator + f64::EPSILON < self.step {
            return None;
        }
        self.accumulator = (self.accumulator - self.step).max(0.0);
        Some(self.step as f32)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn catch_up_is_bounded() {
        let mut c = FixedClock::default();
        c.push(20.0);
        let mut n = 0;
        while c.take_step().is_some() {
            n += 1;
        }
        assert_eq!(n, 15);
    }
}
