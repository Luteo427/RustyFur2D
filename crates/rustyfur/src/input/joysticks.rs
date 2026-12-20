//! Legacy joystick IDs are one-based in bindings and zero-based in the driver.
use super::Input;
use gilrs_core::{EventType, Gilrs};
use std::sync::{Mutex, OnceLock};

#[derive(Default)]
struct Frame {
    held: [u32; 16],
    axes: [Option<super::GamepadState>; 16],
    pressed: [u32; 16],
    released: [u32; 16],
}

impl Frame {
    fn change(&mut self, slot: usize, next: u32) {
        let Some(held) = self.held.get_mut(slot) else {
            return;
        };
        self.pressed[slot] |= next & !*held;
        self.released[slot] |= *held & !next;
        *held = next;
    }

    fn button(&mut self, slot: usize, index: usize, down: bool) {
        if slot >= 16 || index >= 20 {
            return;
        }
        let bit = 1 << index;
        let held = self.held[slot];
        self.change(slot, if down { held | bit } else { held & !bit });
    }

    fn apply(&self, input: &mut Input) {
        for i in 0..16 {
            if input.disabled_gamepads.get(i) == Some(&true) {
                continue;
            }
            input.legacy_axes[i] = self.axes[i];
            input.update_legacy_buttons(i, self.held[i]);
            input.legacy_pressed[i] |= self.pressed[i];
            input.legacy_released[i] |= self.released[i];
        }
    }
}

struct Backend {
    devices: Gilrs,
    frame: Frame,
}

impl Backend {
    fn drain(&mut self) {
        while let Some(event) = self.devices.next_event() {
            let slot = event.id;
            match event.event {
                EventType::ButtonPressed(code) | EventType::ButtonReleased(code) => {
                    let Some(device) = self.devices.gamepad(slot) else {
                        continue;
                    };
                    if let Some(index) = device.buttons().iter().position(|&v| v == code) {
                        self.frame.button(
                            slot,
                            index,
                            matches!(event.event, EventType::ButtonPressed(_)),
                        );
                    }
                }
                EventType::AxisValueChanged(value, code) if slot < 16 => {
                    use gilrs_core::native_ev_codes as ev;
                    let Some(device) = self.devices.gamepad(slot) else {
                        continue;
                    };
                    let Some(info) = device.axis_info(code) else {
                        continue;
                    };
                    let x = super::legacy_axis(value.into(), info.min.into(), info.max.into());
                    let y = if gilrs_core::IS_Y_AXIS_REVERSED {
                        -x
                    } else {
                        x
                    };
                    let state = self.frame.axes[slot].get_or_insert_with(Default::default);
                    if code == ev::AXIS_LSTICKX {
                        state.left_stick.x = x;
                    } else if code == ev::AXIS_LSTICKY {
                        state.left_stick.y = y;
                    } else if code == ev::AXIS_RSTICKX {
                        state.right_stick.x = x;
                    } else if code == ev::AXIS_RSTICKY {
                        state.right_stick.y = y;
                    } else if code == ev::AXIS_LT2 {
                        state.left_trigger = (x + 1.) * 0.5;
                    } else if code == ev::AXIS_RT2 {
                        state.right_trigger = (x + 1.) * 0.5;
                    }
                }
                EventType::Disconnected => {
                    self.frame.change(slot, 0);
                    if let Some(axis) = self.frame.axes.get_mut(slot) {
                        *axis = None;
                    }
                }
                _ => {}
            }
        }
    }
}

/// A single queue handles both name queries and state polling. Looking up
/// device names must not swallow transitions between two game frames.
#[derive(Default)]
pub(super) struct Joysticks(OnceLock<Option<Mutex<Backend>>>);

impl Joysticks {
    fn read<T: Default>(&self, f: impl FnOnce(&mut Backend) -> T) -> T {
        let backend = self.0.get_or_init(|| {
            Gilrs::new().ok().map(|devices| {
                Mutex::new(Backend {
                    devices,
                    frame: Frame::default(),
                })
            })
        });
        let Some(lock) = backend else {
            return T::default();
        };
        let mut state = lock.lock().unwrap_or_else(|e| e.into_inner());
        state.drain();
        f(&mut state)
    }

    pub(super) fn names(&self) -> Vec<String> {
        self.read(|state| {
            super::slot_names((0..state.devices.last_gamepad_hint()).map(|i| {
                state
                    .devices
                    .gamepad(i)
                    .filter(|d| d.is_connected())
                    .map(|d| d.name().to_owned())
            }))
        })
    }

    fn take_frame(&self) -> Frame {
        self.read(|state| {
            let held = state.frame.held;
            let axes = state.frame.axes;
            std::mem::replace(
                &mut state.frame,
                Frame {
                    held,
                    axes,
                    ..Default::default()
                },
            )
        })
    }
}

impl Input {
    pub(super) fn poll_joysticks(&mut self) {
        self.joysticks.take_frame().apply(self);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn device_slots_and_edges_survive_gaps_and_disconnects() {
        let names = super::super::slot_names([
            None,
            Some("Second".into()),
            None,
            Some("Fourth".into()),
            None,
        ]);
        assert_eq!(names, ["", "Second", "", "Fourth"]);
        let mut input = Input::default();
        let mut frame = Frame::default();
        frame.button(15, 19, true);
        frame.button(1, 0, true);
        frame.button(1, 0, false);
        frame.button(16, 0, true);
        frame.button(0, 20, true);
        frame.apply(&mut input);
        assert!(input.key_pressed_named("joystick 16 button 19"));
        assert!(input.key_pressed_named("joystick 2 button 0"));
        assert!(input.key_released_named("joystick 2 button 0"));
        assert!(!input.key_held_named("joystick button 0"));
        input.end_frame();
        frame = Frame {
            held: frame.held,
            ..Default::default()
        };
        frame.change(15, 0);
        frame.apply(&mut input);
        assert!(input.key_released_named("joystick 16 button 19"));
        assert!(!input.key_held_named("joystick button 19"));
    }
    #[test]
    fn native_queue_can_be_polled_after_enumeration() {
        let mut input = Input::default();
        let _ = input.joysticks.names();
        input.poll_joysticks();
        input.end_frame();
        input.poll_joysticks();
        assert!(input.legacy_buttons.iter().all(|&bits| bits >> 20 == 0));
    }
}
