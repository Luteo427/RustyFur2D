use super::*;
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, serde::Serialize, serde::Deserialize)]
pub enum InputDevice2D {
    Keyboard,
    Mouse,
    Touchscreen,
    Gamepad(u8),
    /// A device supplied by a platform or application input backend.
    External(u64),
}

#[derive(Clone, Copy, Default)]
pub(super) struct DeviceAccess {
    pub disabled: bool,
    pub receive_while_disabled: bool,
}
impl DeviceAccess {
    pub fn receives(self) -> bool {
        !self.disabled || self.receive_while_disabled
    }
}
/// Canonical control data supplied by a device layout, in declaration order.
#[derive(Clone, Debug, Default)]
pub struct InputControlDescription2D {
    /// Positive actuation threshold supplied by a button control layout.
    pub press_point: Option<f32>,
    pub path: String,
    pub layout: String,
    pub base_layouts: Vec<String>,
    pub aliases: Vec<String>,
    pub usages: Vec<String>,
    pub display_name: String,
}

#[derive(Default)]
pub(super) struct ExternalDeviceState {
    layouts: Vec<String>,
    paths: Vec<InputControlDescription2D>,
    access: DeviceAccess,
    controls: std::collections::HashMap<String, f32>,
    typed: std::collections::HashMap<String, crate::project_data::CustomActionValue2D>,
}

impl Input {
    pub fn set_device_display_name(&mut self, device: InputDevice2D, name: &str) {
        if name.is_empty() {
            self.device_display_names.remove(&device);
        } else {
            self.device_display_names.insert(device, name.into());
        }
    }

    pub(crate) fn device_display_name(&self, device: InputDevice2D) -> Option<&str> {
        self.device_display_names.get(&device).map(String::as_str)
    }

    pub fn set_device_name(&mut self, device: InputDevice2D, name: &str) {
        if name.is_empty() {
            self.device_names.remove(&device);
        } else {
            self.device_names.insert(device, name.into());
        }
    }

    pub(crate) fn device_name(&self, device: InputDevice2D) -> Option<&str> {
        self.device_names
            .get(&device)
            .map(String::as_str)
            .or_else(|| {
                if let InputDevice2D::External(id) = device {
                    self.external_devices
                        .get(&id)?
                        .layouts
                        .first()
                        .map(String::as_str)
                } else {
                    None
                }
            })
    }

    pub fn set_device_usages(&mut self, device: InputDevice2D, usages: &[&str]) {
        if usages.is_empty() {
            self.device_usages.remove(&device);
        } else {
            self.device_usages
                .insert(device, usages.iter().map(|u| (*u).to_owned()).collect());
        }
    }

    pub fn device_usages(&self, device: InputDevice2D) -> &[String] {
        self.device_usages
            .get(&device)
            .map(Vec::as_slice)
            .unwrap_or_default()
    }

    /// Describe a device before any controls send values. Layouts are ordered from
    /// the device's concrete layout to its most general base layout.
    pub fn register_external_layout(
        &mut self,
        device: u64,
        layouts: &[&str],
        controls: &[&str],
    ) -> bool {
        self.register_external_controls(
            device,
            layouts,
            controls
                .iter()
                .map(|path| InputControlDescription2D {
                    path: (*path).into(),
                    ..Default::default()
                })
                .collect(),
        )
    }

    pub fn register_external_controls(
        &mut self,
        device: u64,
        layouts: &[&str],
        mut controls: Vec<InputControlDescription2D>,
    ) -> bool {
        if layouts.is_empty() || layouts.iter().any(|name| name.is_empty()) {
            return false;
        }
        let mut paths = std::collections::HashSet::new();
        for control in &controls {
            if control
                .press_point
                .is_some_and(|v| !v.is_finite() || v <= 0.)
                || control.path.split('/').any(str::is_empty)
                || !paths.insert(control.path.to_lowercase())
            {
                return false;
            }
        }
        let mut parents = Vec::new();
        for control in &controls {
            for (end, _) in control.path.match_indices('/') {
                let parent = &control.path[..end];
                if paths.insert(parent.to_lowercase()) {
                    parents.push(InputControlDescription2D {
                        path: parent.to_owned(),
                        ..Default::default()
                    });
                }
            }
        }
        controls.extend(parents);
        self.external_devices.insert(
            device,
            ExternalDeviceState {
                layouts: layouts.iter().map(|name| name.to_lowercase()).collect(),
                paths: controls,
                ..Default::default()
            },
        );
        true
    }

    /// Supply backend-specific ancestors above the standard Gamepad layout,
    /// most specific first. An empty slice restores the generic layout.
    pub fn set_gamepad_layouts(&mut self, slot: u8, derived: &[&str]) {
        if derived.is_empty() {
            self.gamepad_layouts.remove(&slot);
        } else {
            self.gamepad_layouts
                .insert(slot, derived.iter().map(|name| (*name).into()).collect());
        }
    }

    pub(crate) fn device_layout_prefix(&self, device: InputDevice2D) -> &[String] {
        static XINPUT: std::sync::OnceLock<[String; 2]> = std::sync::OnceLock::new();
        if let InputDevice2D::Gamepad(slot @ 1..=4) = device {
            if self.xinput_connected[usize::from(slot - 1)]
                && !self.gamepad_layouts.contains_key(&slot)
            {
                return XINPUT
                    .get_or_init(|| ["XInputControllerWindows".into(), "XInputController".into()]);
            }
        }
        match device {
            InputDevice2D::External(id) => self
                .external_devices
                .get(&id)
                .map(|state| state.layouts.as_slice()),
            InputDevice2D::Gamepad(slot) => self.gamepad_layouts.get(&slot).map(Vec::as_slice),
            _ => None,
        }
        .unwrap_or_default()
    }

    pub(crate) fn external_controls(&self, device: u64) -> Option<&[InputControlDescription2D]> {
        self.external_devices
            .get(&device)
            .map(|state| state.paths.as_slice())
    }

    /// Submit a control's current value from an external device backend.
    pub fn update_external_control(&mut self, device: u64, path: &str, value: f32) -> bool {
        if path.is_empty() || !value.is_finite() {
            return false;
        }
        let state = self.external_devices.entry(device).or_default();
        if !state.access.receives() {
            return false;
        }
        let key = if let Some((layout, control)) =
            path.strip_prefix('<').and_then(|p| p.split_once(">/"))
        {
            if state.layouts.is_empty() {
                state.layouts.push(layout.to_lowercase());
            }
            if !state
                .layouts
                .iter()
                .any(|name| name.eq_ignore_ascii_case(layout))
                || control.is_empty()
            {
                return false;
            }
            control.to_lowercase()
        } else {
            path.to_lowercase()
        };
        if !state.controls.contains_key(&key)
            && !state
                .paths
                .iter()
                .any(|p| p.path.eq_ignore_ascii_case(&key))
        {
            for (end, _) in key.match_indices('/') {
                let parent = &key[..end];
                if !state
                    .paths
                    .iter()
                    .any(|p| p.path.eq_ignore_ascii_case(parent))
                {
                    state.paths.push(InputControlDescription2D {
                        path: parent.into(),
                        ..Default::default()
                    });
                }
            }
            state.paths.push(InputControlDescription2D {
                path: key.clone(),
                ..Default::default()
            });
        }
        state.typed.remove(&key);
        state.controls.insert(key, value);
        true
    }

    pub fn update_external_typed(&mut self, device:u64, path:&str, value:crate::project_data::CustomActionValue2D)->bool {
        if !self.update_external_control(device,path,value.magnitude){return false}
        let key=path.strip_prefix('<').and_then(|p|p.split_once(">/")).map_or(path,|(_,k)|k);
        self.external_devices.get_mut(&device).unwrap().typed.insert(key.to_lowercase(),value);
        true
    }

    pub(crate) fn external_typed_value(&self, device:u64, path:&str)->Option<&crate::project_data::CustomActionValue2D> {
        self.external_devices.get(&device).filter(|s|!s.access.disabled)?.typed.get(&path.to_lowercase())
    }

    pub fn external_control_value(&self, device: u64, path: &str) -> f32 {
        self.external_devices
            .get(&device)
            .filter(|s| !s.access.disabled)
            .and_then(|s| {
                let key = if let Some((layout, control)) =
                    path.strip_prefix('<').and_then(|p| p.split_once(">/"))
                {
                    if !s
                        .layouts
                        .iter()
                        .any(|name| name.eq_ignore_ascii_case(layout))
                    {
                        return None;
                    }
                    control
                } else {
                    path
                };
                s.controls.get(&key.to_lowercase())
            })
            .copied()
            .unwrap_or_default()
    }

    pub fn disconnect_external_device(&mut self, device: u64) {
        self.external_devices.remove(&device);
        self.device_usages.remove(&InputDevice2D::External(device));
        self.device_names.remove(&InputDevice2D::External(device));
        self.device_display_names
            .remove(&InputDevice2D::External(device));
    }

    pub fn set_device_enabled(
        &mut self,
        device: InputDevice2D,
        enabled: bool,
        keep_receiving: bool,
    ) -> bool {
        let access = DeviceAccess {
            disabled: !enabled,
            receive_while_disabled: !enabled && keep_receiving,
        };
        match device {
            InputDevice2D::External(id) => {
                let state = self.external_devices.entry(id).or_default();
                if access.disabled && !access.receive_while_disabled {
                    state.controls.clear();
                    state.typed.clear();
                }
                state.access = access;
            }
            InputDevice2D::Gamepad(slot) => {
                return self.set_gamepad_enabled(slot, enabled, keep_receiving);
            }
            InputDevice2D::Keyboard => {
                self.keyboard_access = access;
                if !enabled {
                    self.symbols=Default::default();
                    self.held.clear();
                    self.pressed.clear();
                    self.released.clear();
                }
            }
            InputDevice2D::Mouse => {
                self.mouse_access = access;
                if !enabled {
                    self.mouse_held.clear();
                    self.mouse_pressed.clear();
                    self.mouse_released.clear();
                    self.cursor = None;
                    self.mouse_delta = Vec2::ZERO;
                    self.wheel_delta = Vec2::ZERO;
                }
            }
            InputDevice2D::Touchscreen => {
                self.touch_access = access;
                if !enabled {
                    self.touches.clear();
                    self.touch_history.clear();
                }
            }
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn disabled_keyboard_hides_physical_input_without_suppressing_virtual_keys() {
        let mut input = Input::default();
        input.set_virtual(&[KeyCode::Space]);
        input.set_device_enabled(InputDevice2D::Keyboard, false, true);
        input.key(KeyCode::KeyD, ElementState::Pressed);
        assert!(input.down(KeyCode::Space));
        assert!(!input.down(KeyCode::KeyD));
        assert_eq!(input.held_keys().collect::<Vec<_>>(), [KeyCode::Space]);
        input.end_frame();
        input.set_device_enabled(InputDevice2D::Keyboard, true, false);
        assert!(input.down(KeyCode::KeyD));
        assert!(!input.pressed(KeyCode::KeyD));
        input.set_device_enabled(InputDevice2D::Keyboard, false, false);
        input.key(KeyCode::KeyA, ElementState::Pressed);
        input.set_device_enabled(InputDevice2D::Keyboard, true, false);
        assert!(!input.down(KeyCode::KeyA));
    }
}
