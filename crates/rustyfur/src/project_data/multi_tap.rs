use super::InputGuid;
use serde::{Deserialize, Serialize};

/// Timed sequence of presses and releases for one action. Durations use unscaled seconds.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct MultiTap2D {
    pub action: InputGuid,
    pub tap_count: u32,
    pub tap_time: f64,
    pub tap_delay: f64,
    pub press_point: f32,
    pub release_ratio: f32,
}

impl MultiTap2D {
    pub(super) fn valid(&self) -> bool {
        self.tap_count > 0 && self.tap_time.is_finite() && self.tap_time > 0.
            && self.tap_delay.is_finite() && self.tap_delay > 0.
            && self.press_point.is_finite() && self.press_point > 0.
            && self.release_ratio > 0. && self.release_ratio <= 1.
    }

    pub fn new(action: InputGuid) -> Self {
        Self {
            action,
            tap_count: 2,
            tap_time: 0.2,
            tap_delay: 0.75,
            press_point: 0.5,
            release_ratio: 0.75,
        }
    }
}

#[derive(Default)]
pub(crate) struct MultiTapState {
    deadline: Option<f64>,
    completed: u32,
    waiting_for_release: bool,
    previous: f32,
}

/// An interaction can wait for input, stay in progress across samples, or finish successfully.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InteractionProgress2D {
    Waiting,
    Started,
    Performed,
}

impl MultiTapState {
    pub(crate) fn sample(
        &mut self,
        settings: &MultiTap2D,
        magnitude: f32,
        time: f64,
    ) -> InteractionProgress2D {
        let changed = self.previous != magnitude;
        self.previous = magnitude;
        if self
            .deadline
            .is_some_and(|deadline| time > deadline || (!changed && time >= deadline))
        {
            self.deadline = None;
            self.completed = 0;
            self.waiting_for_release = false;
            return InteractionProgress2D::Waiting;
        }
        if changed && !self.waiting_for_release && magnitude >= settings.press_point {
            self.waiting_for_release = true;
            self.deadline = Some(time + settings.tap_time);
        } else if changed
            && self.waiting_for_release
            && magnitude < settings.press_point * settings.release_ratio
        {
            self.waiting_for_release = false;
            self.completed += 1;
            if self.completed >= settings.tap_count {
                self.completed = 0;
                self.deadline = None;
                return InteractionProgress2D::Performed;
            }
            self.deadline = Some(time + settings.tap_delay);
        }
        if self.deadline.is_some() {
            InteractionProgress2D::Started
        } else {
            InteractionProgress2D::Waiting
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn multi_tap_respects_time_limits_and_separate_press_and_release_thresholds() {
        let settings = MultiTap2D::new(InputGuid([1; 16]));
        let mut state = MultiTapState::default();
        use InteractionProgress2D::{Performed, Started, Waiting};
        for (time, magnitude, expected) in [
            (0., 0.49, Waiting),
            (0.01, 0.5, Started),
            (0.03, 0.4, Started),
            (0.04, 0.3, Started),
            (0.79, 0.3, Waiting),
            (1., 0.8, Started),
            (1.2, 0.3, Started),
            (1.95, 0.6, Started),
            (2., 0., Performed),
            (2.1, 1., Started),
            (2.31, 1., Waiting),
            (2.32, 0., Waiting),
        ] {
            assert_eq!(
                state.sample(&settings, magnitude, time),
                expected,
                "at {time}"
            );
        }
    }
}
