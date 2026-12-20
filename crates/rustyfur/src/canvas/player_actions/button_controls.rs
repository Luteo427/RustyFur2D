use crate::{
    input::InputDevice2D,
    project_data::{ActionControlId, ActionKind2D, BindingSample},
};
type Source = (ActionControlId, Option<InputDevice2D>);

#[derive(Clone, Copy, Default, PartialEq, Eq, Debug)]
pub(super) enum PressPhase {
    #[default]
    Waiting,
    Started,
    Performed,
}

struct Control {
    sample: BindingSample,
    phase: PressPhase,
    waiting_for_release: bool,
}

/// The control driving a press interaction may differ from the control whose
/// magnitude most recently won conflict resolution.
#[derive(Default)]
pub(super) struct DrivingControl {
    driver: Option<Source>,
    interaction: Option<Source>,
    magnitude: f32,
    concurrent: bool,
    pub phase: PressPhase,
    controls: Vec<Control>,
}

impl DrivingControl {
    pub(super) fn driver_id(&self)->Option<ActionControlId>{self.driver.map(|s|s.0)}
    pub fn driving_value(&self) -> Option<crate::project_data::ActionValue2D> {
        let key = self.driver?;
        self.controls
            .iter()
            .find(|c| c.sample.key == key)
            .map(|c| c.sample.value.clone())
    }
    pub fn is_tracking(&self) -> bool {
        !self.controls.is_empty()
    }

    pub fn process(
        &mut self,
        input: &[BindingSample],
        release_ratio: f32,
        kind: ActionKind2D,
        mut notify: impl FnMut(BindingSample),
    ) -> bool {
        let mut performed = false;
        let removed: Vec<_> = self
            .controls
            .iter()
            .filter(|c| c.sample.magnitude() != 0. && !input.iter().any(|s| s.key == c.sample.key))
            .map(|c| BindingSample {
                actuation:None,
                value: c.sample.value.zero(),
                ..c.sample
            })
            .collect();
        for sample in removed {
            performed |= self.change(sample, release_ratio, kind, &mut notify);
        }
        self.controls
            .retain(|old| input.iter().any(|s| s.key == old.sample.key));
        for sample in input.iter().cloned() {
            performed |= self.change(sample, release_ratio, kind, &mut notify);
        }
        performed
    }

    fn change(
        &mut self,
        sample: BindingSample,
        release_ratio: f32,
        kind: ActionKind2D,
        notify: &mut impl FnMut(BindingSample),
    ) -> bool {
        let index = if let Some(index) = self
            .controls
            .iter()
            .position(|c| c.sample.key == sample.key)
        {
            let old = &mut self.controls[index];
            if old.sample.value == sample.value
                && old.sample.press == sample.press
                && old.sample.explicit == sample.explicit
            {
                return false;
            }
            old.sample = sample;
            index
        } else {
            self.controls.push(Control {
                sample:sample.clone(),
                phase: PressPhase::Waiting,
                waiting_for_release: false,
            });
            if sample.magnitude() == 0. {
                return false;
            }
            self.controls.len() - 1
        };
        let (selected, accepted) = if kind == ActionKind2D::PassThrough {
            (index, true)
        } else {
            self.resolve_change(index)
        };
        let sample = self.controls[selected].sample.clone();
        if accepted {
            notify(sample.clone());
        }
        if sample.explicit {
            self.step_interaction(selected, release_ratio)
        } else if accepted {
            match kind {
                ActionKind2D::PassThrough => self.apply_phase(sample, PressPhase::Performed),
                ActionKind2D::Button => self.step_button(sample, release_ratio),
                ActionKind2D::Value => {
                    if sample.magnitude() == 0. {
                        self.apply_phase(sample, PressPhase::Waiting);
                        false
                    } else {
                        self.apply_phase(sample, PressPhase::Performed);
                        self.phase = PressPhase::Started;
                        true
                    }
                }
            }
        } else {
            false
        }
    }

    fn resolve_change(&mut self, index: usize) -> (usize, bool) {
        let sample = self.controls[index].sample.clone();
        let driving = self.driver == Some(sample.key);
        if self.driver.is_none() || sample.magnitude() > self.magnitude {
            self.concurrent |= self.driver.is_some() && !driving && self.magnitude > 0.;
            self.magnitude = sample.magnitude();
            return (index, true);
        }
        if !driving {
            self.concurrent |= sample.magnitude() > 0.;
            return (index, false);
        }
        if sample.magnitude() < self.magnitude {
            if !self.concurrent {
                self.magnitude = sample.magnitude();
            } else {
                let mut highest = index;
                let mut actuated = 0;
                for (i, control) in self.controls.iter().enumerate() {
                    actuated += usize::from(control.sample.magnitude() > 0.);
                    if control.sample.magnitude() > self.controls[highest].sample.magnitude() {
                        highest = i;
                    }
                }
                self.concurrent = actuated > 1;
                if highest != index {
                    if let Some(old) = self
                        .controls
                        .iter_mut()
                        .find(|c| Some(c.sample.key) == self.interaction)
                    {
                        old.phase = PressPhase::Waiting;
                        old.waiting_for_release = false;
                    }
                    let winner = &self.controls[highest];
                    if winner.phase != PressPhase::Waiting {
                        self.interaction = Some(winner.sample.key);
                    }
                    self.driver = Some(winner.sample.key);
                    self.magnitude = winner.sample.magnitude();
                    return (highest, true);
                }
            }
        }
        (index, true)
    }

    fn step_interaction(&mut self, index: usize, release_ratio: f32) -> bool {
        use PressPhase::*;
        let control = &mut self.controls[index];
        let sample = control.sample.clone();
        let next = if control.waiting_for_release {
            if sample.magnitude() > sample.press * release_ratio {
                return false;
            }
            control.waiting_for_release = false;
            if sample.magnitude() == 0. {
                Waiting
            } else {
                Started
            }
        } else if sample.magnitude() >= sample.press {
            control.waiting_for_release = true;
            Performed
        } else if sample.magnitude() > 0. && control.phase != Started {
            Started
        } else if sample.magnitude() == 0. && control.phase == Started {
            Waiting
        } else {
            return false;
        };
        control.phase = next;
        if self.phase != Waiting && self.interaction != Some(sample.key) {
            return false;
        }
        self.apply_phase(sample, next)
    }

    fn step_button(&mut self, sample: BindingSample, release_ratio: f32) -> bool {
        use PressPhase::*;
        let next = if sample.magnitude() == 0. {
            Waiting
        } else if sample.magnitude() >= sample.press
            || (self.phase == Performed && sample.magnitude() > sample.press * release_ratio)
        {
            Performed
        } else {
            Started
        };
        if next == self.phase {
            return false;
        }
        self.apply_phase(sample, next)
    }

    fn apply_phase(&mut self, sample: BindingSample, next: PressPhase) -> bool {
        if self.phase == next && next != PressPhase::Performed {
            return false;
        }
        self.phase = next;
        self.driver = (next != PressPhase::Waiting).then_some(sample.key);
        self.interaction = if sample.explicit { self.driver } else { None };
        self.magnitude = sample.magnitude();
        next == PressPhase::Performed
    }
}
