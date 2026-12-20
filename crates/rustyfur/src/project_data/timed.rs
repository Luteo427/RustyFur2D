use serde::{Deserialize, Serialize};

/// Times are in unscaled seconds. A missing press point uses the project setting.
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq)]
pub struct ActionInteraction2D {
    pub kind: InteractionKind2D,
    pub press_point: Option<f32>,
}
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq)]
pub enum InteractionKind2D {
    Tap(f64),
    SlowTap(f64),
    Hold(f64),
    PressOnly,
    ReleaseOnly,
    PressAndRelease,
}

#[derive(Default)]
pub(crate) struct TimedState {
    settings: Option<ActionInteraction2D>,
    start: Option<f64>,
    fired: bool,
    expired: bool,
}
impl ActionInteraction2D {
    pub(super) fn valid(self) -> bool {
        use InteractionKind2D::*;
        self.press_point.map_or(true, |v| v.is_finite() && v > 0.)
            && match self.kind {
                Tap(t) | SlowTap(t) | Hold(t) => t.is_finite() && t > 0.,
                _ => true,
            }
    }
}
impl TimedState {
    /// Returns (in progress, performed this sample). Hold remains active after the timer.
    pub(crate) fn sample(
        &mut self,
        settings: ActionInteraction2D,
        value: f32,
        now: f64,
        default_press: f32,
        ratio: f32,
    ) -> (bool, bool) {
        use InteractionKind2D::*;
        if self.settings != Some(settings) || self.start.is_some_and(|t| now < t) {
            *self = Self {
                settings: Some(settings),
                ..Self::default()
            };
        }
        let press = settings.press_point.unwrap_or(default_press);
        let release = press * ratio;
        let pressed = value > 0. && value >= press;
        let released = value == 0. || value < release;
        if self.expired {
            self.expired = !released;
            return (false, false);
        }
        let Some(start) = self.start else {
            if pressed {
                self.start = Some(now);
            }
            return match settings.kind {
                PressOnly | PressAndRelease => (value > 0., pressed),
                ReleaseOnly => (value > 0., false),
                _ => (pressed, false),
            };
        };
        let elapsed = now - start;
        match settings.kind {
            Tap(duration) => {
                if released || elapsed >= duration + 0.00001 {
                    self.start = None;
                    self.expired = !released;
                    return (false, released && elapsed <= duration);
                }
            }
            SlowTap(duration) if !pressed => {
                self.start = None;
                return (false, elapsed >= duration);
            }
            Hold(duration) => {
                let fire = !self.fired && elapsed >= duration;
                self.fired |= fire;
                if value == 0. || (self.fired && !pressed) {
                    self.start = None;
                    self.fired = false;
                    return (false, fire);
                }
                return (true, fire);
            }
            PressOnly | ReleaseOnly | PressAndRelease if value <= release => {
                self.start = None;
                return (
                    settings.kind == PressOnly && value > 0.,
                    settings.kind != PressOnly,
                );
            }
            _ => {}
        }
        (true, false)
    }
}

#[cfg(test)]
mod tests {
    use super::{InteractionKind2D::*, *};
    #[test]
    fn timing_edges_and_hysteresis() {
        for (kind, expected) in [
            (Tap(0.5), [(true, false), (true, false), (false, true)]),
            (
                SlowTap(0.5),
                [(true, false), (false, false), (false, false)],
            ),
            (PressOnly, [(true, true), (true, false), (false, false)]),
            (ReleaseOnly, [(true, false), (false, true), (false, false)]),
            (
                PressAndRelease,
                [(true, true), (false, true), (false, false)],
            ),
        ] {
            let mut state = TimedState::default();
            let config = ActionInteraction2D {
                kind,
                press_point: Some(0.5),
            };
            for ((time, value), result) in [(0., 0.5), (0.25, 0.375), (0.5, 0.)]
                .into_iter()
                .zip(expected)
            {
                assert_eq!(
                    state.sample(config, value, time, 0.9, 0.75),
                    result,
                    "{kind:?} {time}"
                );
            }
        }
        let mut state = TimedState::default();
        for (kind, time, v, result) in [
            (Tap(0.5), 0., 1., (true, false)),
            (Tap(0.5), 0.51, 1., (false, false)),
            (Tap(0.5), 0.52, 0.9, (false, false)),
            (Tap(0.5), 0.53, 0., (false, false)),
            (SlowTap(0.5), 1., 1., (true, false)),
            (SlowTap(0.5), 1.5, 0., (false, true)),
        ] {
            assert_eq!(
                state.sample(
                    ActionInteraction2D {
                        kind,
                        press_point: None
                    },
                    v,
                    time,
                    0.5,
                    0.75
                ),
                result
            );
        }
    }
}
