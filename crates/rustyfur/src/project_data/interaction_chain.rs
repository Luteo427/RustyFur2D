use super::{
    multi_tap::MultiTapState, timed::TimedState, ActionInteraction2D, InputGuid,
    InteractionProgress2D, MultiTap2D,
};
use serde::{Deserialize, Serialize};

/// Interactions observe the same samples. Declaration order resolves ties.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub enum InteractionStep2D {
    Timed(ActionInteraction2D),
    MultiTap(MultiTap2D),
}

impl InteractionStep2D {
    pub(super) fn valid(&self, id: InputGuid) -> bool {
        match self {
            Self::Timed(v) => v.valid(),
            Self::MultiTap(v) => v.action == id && v.valid(),
        }
    }
}

#[derive(Default)]
struct Candidate {
    timed: TimedState,
    taps: MultiTapState,
    active: bool,
    pending: bool,
}

#[derive(Default)]
pub(crate) struct InteractionChain {
    settings: Vec<InteractionStep2D>,
    states: Vec<Candidate>,
    driver: Option<usize>,
    winner: Option<usize>,
    previous_time: Option<f64>,
}

impl InteractionChain {
    pub(crate) fn sample(
        &mut self,
        steps: &[InteractionStep2D],
        value: f32,
        now: f64,
        press: f32,
        ratio: f32,
    ) -> (bool, bool) {
        if self.settings != steps || self.previous_time.is_some_and(|t| now < t) {
            *self = Self {
                settings: steps.to_vec(),
                states: (0..steps.len()).map(|_| Candidate::default()).collect(),
                ..Default::default()
            };
        }
        self.previous_time = Some(now);
        // Keep the original start time of every fallback, even while a tap
        // or multi-tap is waiting to decide whether to yield the action.
        for (i, (state, step)) in self.states.iter_mut().zip(steps).enumerate() {
            if self.winner.is_some_and(|index| index != i) || state.pending {
                continue;
            }
            let (active, performed) = match step {
                InteractionStep2D::Timed(settings) => {
                    state.timed.sample(*settings, value, now, press, ratio)
                }
                InteractionStep2D::MultiTap(settings) => {
                    match state.taps.sample(settings, value, now) {
                        InteractionProgress2D::Started => (true, false),
                        InteractionProgress2D::Performed => (false, true),
                        InteractionProgress2D::Waiting => (false, false),
                    }
                }
            };
            state.active = active;
            state.pending = performed;
        }
        let eligible = |state: &Candidate| state.active || state.pending;
        self.driver = self
            .driver
            .filter(|&i| eligible(&self.states[i]))
            .or_else(|| self.states.iter().position(eligible));
        let Some(i) = self.driver else {
            if self.winner.take().is_some() {
                self.reset_candidates();
            }
            return (false, false);
        };
        let performed = std::mem::take(&mut self.states[i].pending);
        let active = self.states[i].active;
        if performed {
            if active {
                self.winner = Some(i);
                for (j, state) in self.states.iter_mut().enumerate() {
                    if i != j {
                        *state = Candidate::default();
                    }
                }
            } else {
                self.reset_candidates();
            }
        }
        (active, performed)
    }
    fn reset_candidates(&mut self) {
        self.driver = None;
        self.winner = None;
        for state in &mut self.states {
            *state = Candidate::default();
        }
    }
}
