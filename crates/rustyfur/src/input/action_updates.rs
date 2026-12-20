use super::*;
use crate::{canvas, project_data::InputMaps};
use anyhow::{ensure, Result};
use std::collections::VecDeque;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ActionUpdateMode2D {
    #[default]
    Dynamic,
    Fixed,
    Manual,
}

#[derive(Clone, Debug)]
pub enum ActionEvent2D {
    Key(KeyCode, ButtonState),
    Gamepad(u8, Option<GamepadState>),
    External {
        device: u64,
        path: String,
        value: f32,
    },
    Typed {
        device: u64,
        path: String,
        value: crate::project_data::CustomActionValue2D,
    },
    Reset,
}

/// Queue for games that sample player actions on a different clock than rendering.
/// Timestamped events use unscaled seconds, including the fixed-update cutoff.
/// Each player observes all changes, while movement is written only once per update.
#[derive(Default)]
pub struct ActionUpdates2D {
    pub mode: ActionUpdateMode2D,
    input: Input,
    pending: VecDeque<(f64, ActionEvent2D)>,
    last: Option<f64>,
}

impl ActionUpdates2D {
    pub fn input(&self) -> &Input {
        &self.input
    }
    /// Configure layouts, usages and paired devices before queuing their values.
    pub fn input_mut(&mut self) -> &mut Input {
        &mut self.input
    }
    pub fn enqueue(&mut self, time: f64, event: ActionEvent2D) -> Result<()> {
        ensure!(
            time.is_finite() && self.last.is_none_or(|t| time >= t),
            "Outdated or invalid input timestamp"
        );
        match &event {
            ActionEvent2D::Gamepad(slot, state) => {
                ensure!((1..=4).contains(slot), "Unknown gamepad slot");
                if let Some(p) = state {
                    ensure!(
                        p.left_stick.is_finite()
                            && p.right_stick.is_finite()
                            && p.left_trigger.is_finite()
                            && p.right_trigger.is_finite(),
                        "Invalid gamepad sample"
                    );
                }
            }
            ActionEvent2D::External { value, path, .. } => ensure!(
                value.is_finite() && !path.is_empty(),
                "Invalid control sample"
            ),
            _ => {}
        }
        let index = self.pending.partition_point(|(at, _)| *at <= time);
        self.pending.insert(index, (time, event));
        Ok(())
    }

    /// A non-selected update does not consume events or clear action edges.
    pub fn update(
        &mut self,
        phase: ActionUpdateMode2D,
        now: f64,
        world: &mut hecs::World,
        maps: &InputMaps,
    ) -> Result<bool> {
        if self.mode != phase {
            return Ok(false);
        }
        ensure!(
            now.is_finite() && self.last.is_none_or(|last| last <= now),
            "Input clock moved backwards"
        );
        self.input.end_frame();
        let mut sampled = None;
        while self.pending.front().is_some_and(|(t, _)| *t <= now) {
            let (time, event) = self.pending.pop_front().unwrap();
            match event {
                ActionEvent2D::Key(key, state) => self.input.key(key, state),
                ActionEvent2D::Gamepad(slot, value) => {
                    let i = usize::from(slot - 1);
                    if !self.input.disabled_gamepads[i] || self.input.poll_disabled_gamepads[i] {
                        self.input.gamepads[i] = value;
                        self.input.legacy_axes[i] = value;
                    }
                }
                ActionEvent2D::External {
                    device,
                    path,
                    value,
                } => {
                    self.input.update_external_control(device, &path, value);
                }
                ActionEvent2D::Typed {
                    device,
                    path,
                    value,
                } => {
                    self.input.update_external_typed(device, &path, value);
                }
                ActionEvent2D::Reset => self.input.clear(),
            }
            canvas::sample_player_actions_at(world, maps, &self.input, time);
            sampled = Some(time);
        }
        if sampled != Some(now) {
            canvas::sample_player_actions_at(world, maps, &self.input, now);
        }
        canvas::apply_player_bindings(world, maps.active_actions(), Some(maps), &self.input);
        self.last = Some(now);
        Ok(true)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::canvas::UiPlayer2D;
    #[test]
    fn short_presses_survive_clock_boundaries_and_same_time_events() -> Result<()> {
        use ActionUpdateMode2D::*;
        use ButtonState::*;
        for mode in [Dynamic, Fixed, Manual] {
            let mut queue = ActionUpdates2D {
                mode,
                ..Default::default()
            };
            let mut world = hecs::World::new();
            let e = world.spawn((UiPlayer2D::default(),));
            let maps = InputMaps::default();
            let step = |q: &mut ActionUpdates2D, world: &mut hecs::World, t| {
                q.update(mode, t, world, &maps)
            };
            step(&mut queue, &mut world, 0.)?;
            for (time, state) in [(0.8, Pressed), (0.1, Pressed), (0.1, Released)] {
                queue.enqueue(time, ActionEvent2D::Key(KeyCode::KeyA, state))?;
            }
            step(&mut queue, &mut world, 0.2)?;
            let other = if mode == Dynamic { Fixed } else { Dynamic };
            assert!(!queue.update(other, 0.9, &mut world, &maps)?);
            {
                let p = world.get::<&UiPlayer2D>(e)?;
                assert!(p.was_action_pressed_this_frame("Gameplay", "MoveLeft", queue.input()));
                assert!(p.was_action_released_this_frame("Gameplay", "MoveLeft", queue.input()));
                assert!(p.was_action_performed_this_frame("Gameplay", "MoveLeft", queue.input()));
                assert!(!p.is_action_pressed("Gameplay", "MoveLeft"));
            }
            step(&mut queue, &mut world, 0.3)?;
            assert!(!world.get::<&UiPlayer2D>(e)?.was_action_pressed_this_frame(
                "Gameplay",
                "MoveLeft",
                queue.input()
            ));
            step(&mut queue, &mut world, 0.8)?;
            assert!(world
                .get::<&UiPlayer2D>(e)?
                .is_action_pressed("Gameplay", "MoveLeft"));
            assert!(queue.enqueue(0.7, ActionEvent2D::Reset).is_err());
            assert!(step(&mut queue, &mut world, 0.1).is_err());
        }
        Ok(())
    }
}
