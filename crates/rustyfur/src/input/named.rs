//! Frame sampling of named button and axis bindings from the project's active input map.
use super::{GamepadControl,Input};
pub(super) mod legacy;
pub use legacy::is_legacy_key_name;
use crate::project_data::InputMaps;
use anyhow::{ensure, Result};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Copy, Debug)]
pub enum MouseAxis2D {
    X,
    Y,
    ScrollX,
    ScrollY,
}

#[derive(Clone, Debug)]
pub struct AxisBinding2D {
    pub negative: String,
    pub positive: String,
    pub sensitivity: f32,
    pub gravity: f32,
    pub dead_zone: f32,
    pub snap: bool,
}
impl AxisBinding2D {
    pub fn new(negative: impl Into<String>, positive: impl Into<String>) -> Self {
        Self {
            negative: negative.into(),
            positive: positive.into(),
            sensitivity: 3.0,
            gravity: 3.0,
            dead_zone: 0.001,
            snap: true,
        }
    }
}
#[derive(Default)]
struct ButtonSample {
    value: f32,
    down: bool,
    up: bool,
}
#[derive(Default)]
struct AxisSample {
    analog: f32,
    raw: f32,
    smoothed: f32,
}

pub struct NamedInput2D {
    enabled: bool,
    disabled_maps: BTreeSet<String>,
    disabled_actions: BTreeMap<String, BTreeSet<String>>,
    bindings: BTreeMap<String, AxisBinding2D>,
    pad_axes: BTreeMap<String, (GamepadControl,GamepadControl,f32,f32)>,
    mouse_bindings: BTreeMap<String, (MouseAxis2D, f32)>,
    axes: BTreeMap<String, AxisSample>,
    buttons: BTreeMap<String, ButtonSample>,
    active: String,
}
impl Default for NamedInput2D {
    fn default() -> Self {
        Self {
            enabled: true,
            disabled_maps: Default::default(),
            disabled_actions: Default::default(),
            bindings: BTreeMap::from([
                (
                    "Horizontal".into(),
                    AxisBinding2D::new("MoveLeft", "MoveRight"),
                ),
                ("Vertical".into(), AxisBinding2D::new("MoveDown", "MoveUp")),
            ]),
            axes: Default::default(),
            pad_axes:BTreeMap::from([
                ("Horizontal".into(),(GamepadControl::LeftStickLeft,GamepadControl::LeftStickRight,0.19,1.)),
                ("Vertical".into(),(GamepadControl::LeftStickDown,GamepadControl::LeftStickUp,0.19,1.)),
            ]),
            mouse_bindings: BTreeMap::from([
                ("Mouse X".into(), (MouseAxis2D::X, 0.1)),
                ("Mouse Y".into(), (MouseAxis2D::Y, 0.1)),
                ("Mouse ScrollWheel".into(), (MouseAxis2D::ScrollY, 0.1)),
            ]),
            buttons: Default::default(),
            active: String::new(),
        }
    }
}
impl NamedInput2D {
    pub fn set_enabled(&mut self, enabled: bool) {
        self.enabled = enabled;
        if !enabled {
            self.buttons.clear();
            self.axes.clear();
        }
    }

    pub fn set_map_enabled(&mut self, map: &str, enabled: bool) {
        if enabled {
            self.disabled_maps.remove(map);
        } else {
            self.disabled_maps.insert(map.to_owned());
            if self.active == map {
                self.buttons.clear();
                self.axes.clear();
            }
        }
    }

    pub fn set_action_enabled(&mut self, map: &str, name: &str, enabled: bool) {
        let actions = self.disabled_actions.entry(map.to_owned()).or_default();
        if enabled {
            actions.remove(name);
        } else {
            actions.insert(name.to_owned());
            if self.active == map {
                self.buttons.remove(name);
                for (id, binding) in &self.bindings {
                    if binding.negative == name || binding.positive == name {
                        self.axes.remove(id);
                    }
                }
            }
        }
    }

    pub fn action_value(&self, name: &str) -> Option<f32> {
        self.buttons.get(name).map(|s| s.value)
    }

    pub fn bind_axis(&mut self, name: impl Into<String>, binding: AxisBinding2D) -> Result<()> {
        ensure!(
            binding.sensitivity.is_finite()
                && binding.sensitivity >= 0.0
                && binding.gravity.is_finite()
                && binding.gravity >= 0.0
                && (0.0..1.0).contains(&binding.dead_zone),
            "Invalid axis response"
        );
        let name = name.into();
        ensure!(!name.is_empty(), "Missing axis name");
        self.axes.remove(&name);
        self.mouse_bindings.remove(&name);
        self.pad_axes.remove(&name);
        self.bindings.insert(name, binding);
        Ok(())
    }
    /// Scale the accumulated displacement without smoothing or frame-time multiplication.
    pub fn bind_mouse_axis(&mut self, name: impl Into<String>, axis: MouseAxis2D, scale: f32) -> Result<()> {
        let name = name.into();
        ensure!(!name.is_empty() && scale.is_finite(), "Invalid mouse axis");
        self.axes.remove(&name);
        self.bindings.remove(&name);
        self.pad_axes.remove(&name);
        self.mouse_bindings.insert(name, (axis, scale));
        Ok(())
    }
    /// Add an independent analog source. Negative scale inverts the axis.
    /// The strongest absolute reading wins, independently for raw and smoothed queries.
    pub fn bind_gamepad_axis(&mut self,name:impl Into<String>,negative:GamepadControl,positive:GamepadControl,dead_zone:f32,scale:f32)->Result<()> {
        let name=name.into();
        ensure!(!name.is_empty() && (0.0..1.0).contains(&dead_zone) && scale.is_finite(),"Invalid gamepad axis");
        self.pad_axes.insert(name,(negative,positive,dead_zone,scale));
        Ok(())
    }

    /// Sample before Input::end_frame, once per rendered frame. None combines all connected gamepads.
    pub fn update(&mut self, input: &Input, maps: &InputMaps, slot: Option<u8>, dt: f32) {
        if self.active != maps.active {
            self.buttons.clear();
            self.axes.clear();
            self.active.clone_from(&maps.active);
        }
        if !self.enabled || self.disabled_maps.contains(&maps.active) {
            return;
        }
        let disabled = self.disabled_actions.get(&maps.active);
        let actions = maps.active_actions();
        self.buttons.retain(|name, _| actions.0.contains_key(name));
        for (name, keys) in &actions.0 {
            if disabled.is_some_and(|set| set.contains(name)) {
                continue;
            }
            let sample = self.buttons.entry(name.clone()).or_default();
            let held = actions.down(name, input);
            let analog = (1..=4)
                .filter(|i| slot.is_none_or(|s| s == *i))
                .filter_map(|i| input.gamepad(i))
                .map(|pad| maps.gamepad_action_value(&maps.active, name, pad))
                .fold(0.0, f32::max);
            let next = if held { 1.0 } else { analog };
            let before = sample.value > 0.5;
            let after = next > 0.5;
            let tapped =
                !before && !after && keys.iter().any(|k| input.pressed(*k) && input.released(*k));
            sample.down = (!before && after) || tapped;
            sample.up = (before && !after) || tapped;
            sample.value = next;
        }
        let dt = if dt.is_finite() { dt.max(0.0) } else { 0.0 };
        for (name,&(negative,positive,dead,scale)) in &self.pad_axes {
            let axis=self.axes.entry(name.clone()).or_default();
            axis.analog=0.;
            for (index, sample) in input.legacy_axes.iter().enumerate() {
                let id = (index+1) as u8;
                if slot.is_some_and(|s|s!=id) || input.disabled_gamepads.get(index)==Some(&true){continue;}
                let Some(pad)=sample.or_else(||input.gamepad(id)) else {continue};
                let value=positive.value(pad)-negative.value(pad);
                if value.abs()>dead && value.is_finite(){
                    // Legacy joystick axes rescale each component after the
                    // dead zone, including GetAxisRaw (no time smoothing).
                    let response=value.signum()*((value.abs()-dead)/(1.-dead));
                    axis.analog=strongest(axis.analog,(response*scale).clamp(-1.,1.));
                }
            }
        }
        for (name, &(axis, scale)) in &self.mouse_bindings {
            let delta = match axis {
                MouseAxis2D::X => input.mouse_delta().x,
                MouseAxis2D::Y => input.mouse_delta().y,
                MouseAxis2D::ScrollX => input.wheel_delta().x,
                MouseAxis2D::ScrollY => input.wheel_delta().y,
            } * scale;
            let sample = self.axes.entry(name.clone()).or_default();
            sample.raw = delta;
            sample.smoothed = delta;
        }
        for (name, binding) in &self.bindings {
            let value = |name: &str| self.buttons.get(name).map_or(0.0, |button| button.value);
            let axis = self.axes.entry(name.clone()).or_default();
            let target = value(&binding.positive) - value(&binding.negative);
            axis.raw = if target.abs() < binding.dead_zone {
                0.0
            } else {
                target
            };
            if binding.snap && axis.raw * axis.smoothed < 0.0 {
                axis.smoothed = 0.0;
            }
            let rate = if axis.raw == 0.0 {
                binding.gravity
            } else {
                binding.sensitivity
            };
            axis.smoothed = crate::math2d::move_towards(axis.smoothed, axis.raw, rate * dt);
        }
    }
    pub fn axis(&self, name: &str) -> f32 {
        self.axes.get(name).map_or(0.0, |a| strongest(a.smoothed,a.analog))
    }
    pub fn axis_raw(&self, name: &str) -> f32 {
        self.axes.get(name).map_or(0.0, |a| strongest(a.raw,a.analog))
    }
    pub fn button(&self, name: &str) -> bool {
        self.buttons.get(name).is_some_and(|s| s.value > 0.5)
    }
    pub fn button_down(&self, name: &str) -> bool {
        self.buttons.get(name).is_some_and(|s| s.down)
    }
    pub fn button_up(&self, name: &str) -> bool {
        self.buttons.get(name).is_some_and(|s| s.up)
    }
}
fn strongest(a:f32,b:f32)->f32{if b.abs()>a.abs(){b}else{a}}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::KeyCode;
    use winit::event::ElementState::*;
    #[test]
    fn mouse_axes_accumulate_only_game_events_and_reset_each_frame() -> Result<()> {
        use winit::{dpi::PhysicalPosition, event::{DeviceId, MouseScrollDelta, TouchPhase, WindowEvent}};
        let mut input = Input::default();
        let mut named = NamedInput2D::default();
        let maps = InputMaps::default();
        let device_id = DeviceId::dummy();
        let moved = |x, y| WindowEvent::CursorMoved { device_id, position: PhysicalPosition::new(x, y) };
        input.pointer_event(&moved(300., 200.), false);
        input.pointer_event(&moved(320., 210.), true);
        input.pointer_event(&moved(350., 150.), false);
        input.pointer_event(&moved(360., 160.), false);
        input.pointer_event(&WindowEvent::MouseWheel {
            device_id, delta: MouseScrollDelta::LineDelta(0., -2.), phase: TouchPhase::Moved
        }, false);
        named.update(&input, &maps, None, 0.);
        assert_eq!(named.axis_raw("Mouse X"), 4.);
        assert_eq!(named.axis("Mouse Y"), 5.);
        assert_eq!(named.axis("Mouse ScrollWheel"), -0.2);
        named.bind_mouse_axis("Horizontal", MouseAxis2D::X, -0.5)?;
        named.update(&input, &maps, None, 1.);
        assert_eq!(named.axis("Horizontal"), -20.);
        input.end_frame();
        input.pointer_event(&WindowEvent::CursorLeft { device_id }, false);
        input.pointer_event(&moved(0., 0.), false);
        named.update(&input, &maps, None, 1.);
        assert_eq!(named.axis("Horizontal"), 0.);
        assert_eq!(named.axis_raw("Mouse ScrollWheel"), 0.);
        Ok(())
    }
    #[test]
    fn disabled_actions_maps_and_assets_stop_sampling_and_resume_independently() {
        let maps = InputMaps::default();
        let mut input = Input::default();
        let mut named = NamedInput2D::default();
        input.key(KeyCode::KeyD, Pressed);
        named.update(&input, &maps, None, 0.1);
        assert_eq!(named.action_value("MoveRight"), Some(1.));
        named.set_action_enabled(&maps.active, "MoveRight", false);
        assert_eq!(named.axis_raw("Horizontal"), 0.);
        named.set_map_enabled(&maps.active, false);
        named.set_enabled(false);
        named.set_action_enabled(&maps.active, "MoveRight", true);
        named.set_enabled(true);
        named.update(&input, &maps, None, 0.1);
        assert!(named.action_value("MoveRight").is_none());
        named.set_map_enabled(&maps.active, true);
        named.update(&input, &maps, None, 0.1);
        assert!(named.button_down("MoveRight"));
    }

    #[test]
    fn independent_analog_sources_keep_their_own_dead_zone_and_slot() -> Result<()> {
        use crate::input::GamepadState;
        let mut named=NamedInput2D::default();
        let mut input=Input::default();
        let maps=InputMaps::default();
        input.gamepads[0]=Some(GamepadState{left_stick:glam::vec2(-0.7,0.18),..Default::default()});
        input.gamepads[1]=Some(GamepadState{left_stick:glam::vec2(0.6,0.9),..Default::default()});
        input.key(KeyCode::KeyD,Pressed);
        named.update(&input,&maps,None,0.1);
        assert!((named.axis("Horizontal") - (-0.62962963)).abs()<1e-6);
        assert_eq!(named.axis_raw("Horizontal"),1.);
        assert!((named.axis("Vertical") - (0.8765432)).abs()<1e-6);
        named.update(&input,&maps,Some(1),0.);
        assert_eq!(named.axis("Vertical"),0.);
        named.bind_gamepad_axis("Aim",GamepadControl::LeftStickDown,GamepadControl::LeftStickUp,0.1,-2.)?;
        named.update(&input,&maps,Some(1),0.);
        assert!((named.axis_raw("Aim") - (-0.17777778)).abs()<1e-6);
        input.set_gamepad_enabled(1,false,true);
        named.update(&input,&maps,Some(1),0.);
        assert_eq!(named.axis("Aim"),0.);
        assert!((named.axis("Horizontal")-0.3).abs()<1e-6);
        Ok(())
    }

    #[test]
    fn axes_decay_and_combined_button_edges_survive_key_handover() {
        let mut named = NamedInput2D::default();
        let mut input = Input::default();
        let maps = InputMaps::default();
        input.key(KeyCode::KeyD, Pressed);
        named.update(&input, &maps, None, 0.1);
        assert!(named.button_down("MoveRight"));
        assert_eq!(named.axis_raw("Horizontal"), 1.0);
        assert!((named.axis("Horizontal") - 0.3).abs() < 1e-6);
        input.end_frame();
        input.key(KeyCode::ArrowRight, Pressed);
        input.key(KeyCode::KeyD, Released);
        named.update(&input, &maps, None, 0.1);
        assert!(!named.button_down("MoveRight") && !named.button_up("MoveRight"));
        input.end_frame();
        input.key(KeyCode::ArrowRight, Released);
        named.update(&input, &maps, None, 0.1);
        assert!(named.button_up("MoveRight"));
        assert_eq!(named.axis_raw("Horizontal"), 0.0);
        assert!((named.axis("Horizontal") - 0.3).abs() < 1e-6);
    }
}

/// Legacy-style keyboard names, including ASCII letters, top row digits and bracketed keypad keys.
pub fn key_from_name(name: &str) -> Option<crate::KeyCode> {
    use crate::KeyCode::*;
    let text = name.trim().to_ascii_lowercase();
    let code = match text.as_str() {
        "left" => ArrowLeft,
        "right" => ArrowRight,
        "up" => ArrowUp,
        "down" => ArrowDown,
        "return" | "enter" => Enter,
        "escape" => Escape,
        "space" => Space,
        "backspace" => Backspace,
        "tab" => Tab,
        "delete" => Delete,
        "insert" => Insert,
        "home" => Home,
        "end" => End,
        "page up" => PageUp,
        "page down" => PageDown,
        "left shift" => ShiftLeft,
        "right shift" => ShiftRight,
        "left ctrl" | "left control" => ControlLeft,
        "right ctrl" | "right control" => ControlRight,
        "left alt" => AltLeft,
        "right alt" | "alt gr" => AltRight,
        "left cmd" | "left super" | "left command" | "left windows" => SuperLeft,
        "right cmd" | "right super" | "right command" | "right windows" => SuperRight,
        "caps lock" => CapsLock,
        "numlock" | "num lock" => NumLock,
        "scroll lock" => ScrollLock,
        "pause" | "break" => Pause,
        "sys req" | "print screen" => PrintScreen,
        "clear" => NumpadClear,
        "menu" => ContextMenu,
        "help" => Help,
        "-" => Minus,
        "=" => Equal,
        "[" => BracketLeft,
        "]" => BracketRight,
        ";" => Semicolon,
        "'" => Quote,
        "," => Comma,
        "." => Period,
        "/" => Slash,
        "\\" => Backslash,
        "`" => Backquote,
        "[.]" => NumpadDecimal,
        "[/]" => NumpadDivide,
        "[*]" => NumpadMultiply,
        "[-]" => NumpadSubtract,
        "[+]" => NumpadAdd,
        "[enter]" => NumpadEnter,
        "[=]" => NumpadEqual,
        text if text.len() == 1 && text.as_bytes()[0].is_ascii_lowercase() => [
            KeyA, KeyB, KeyC, KeyD, KeyE, KeyF, KeyG, KeyH, KeyI, KeyJ, KeyK, KeyL, KeyM, KeyN,
            KeyO, KeyP, KeyQ, KeyR, KeyS, KeyT, KeyU, KeyV, KeyW, KeyX, KeyY, KeyZ,
        ][(text.as_bytes()[0] - b'a') as usize],
        text if text.len() == 1 && text.as_bytes()[0].is_ascii_digit() => [
            Digit0, Digit1, Digit2, Digit3, Digit4, Digit5, Digit6, Digit7, Digit8, Digit9,
        ][(text.as_bytes()[0] - b'0') as usize],
        text if text.len() == 3
            && text.starts_with('[')
            && text.ends_with(']')
            && text.as_bytes()[1].is_ascii_digit() =>
        {
            [
                Numpad0, Numpad1, Numpad2, Numpad3, Numpad4, Numpad5, Numpad6, Numpad7, Numpad8,
                Numpad9,
            ][(text.as_bytes()[1] - b'0') as usize]
        }
        text if text.starts_with('f') => *[
            F1, F2, F3, F4, F5, F6, F7, F8, F9, F10, F11, F12, F13, F14, F15, F16, F17, F18, F19,
            F20, F21, F22, F23, F24,
        ]
        .get(text[1..].parse::<usize>().ok()?.checked_sub(1)?)?,
        _ => return None,
    };
    Some(code)
}
#[derive(Clone, Copy)]
enum NamedPhase {
    Held,
    Pressed,
    Released,
}
impl Input {
    fn named_button(&self, name: &str, phase: NamedPhase) -> bool {
        let normalized = name.trim().to_ascii_lowercase();
        if let Some(number) = normalized.strip_prefix("mouse ") {
            use winit::event::MouseButton::*;
            let button = match number {
                "0" => Left,
                "1" => Right,
                "2" => Middle,
                "3" => Back,
                "4" => Forward,
                "5" => Other(5),
                "6" => Other(6),
                _ => return false,
            };
            return match phase {
                NamedPhase::Held => self.mouse_down(button),
                NamedPhase::Pressed => self.mouse_pressed(button),
                NamedPhase::Released => self.mouse_released(button),
            };
        }
        if let Some(rest) = normalized.strip_prefix("joystick ") {
            let Some((device, button)) = rest.rsplit_once("button ") else {
                return false;
            };
            let Ok(number) = button.parse::<u32>() else {
                return false;
            };
            if number >= 20 {
                return false;
            }
            let bits = match phase {
                NamedPhase::Held => &self.legacy_buttons,
                NamedPhase::Pressed => &self.legacy_pressed,
                NamedPhase::Released => &self.legacy_released,
            };
            return match device.trim() {
                "" => bits.iter().any(|b| b & (1 << number) != 0),
                device => device
                    .parse::<usize>()
                    .ok()
                    .and_then(|v| v.checked_sub(1))
                    .and_then(|i| bits.get(i))
                    .is_some_and(|b| b & (1 << number) != 0),
            };
        }
        self.named_symbol(&normalized,phase) || key_from_name(&normalized).is_some_and(|k| match phase {
            NamedPhase::Held => self.down(k),
            NamedPhase::Pressed => self.pressed(k),
            NamedPhase::Released => self.released(k),
        })
    }
    pub fn key_held_named(&self, name: &str) -> bool {
        self.named_button(name, NamedPhase::Held)
    }
    pub fn key_pressed_named(&self, name: &str) -> bool {
        self.named_button(name, NamedPhase::Pressed)
    }
    pub fn key_released_named(&self, name: &str) -> bool {
        self.named_button(name, NamedPhase::Released)
    }
}

#[cfg(test)]
mod binding_tests {
    use super::*;
    use crate::{
        input::{GamepadControl, GamepadState},
        KeyCode,
    };
    #[test]
    fn legacy_axes_include_all_slots_and_forget_disconnected_devices() {
        let mut input = Input::default();
        let maps = InputMaps::default();
        let mut named = NamedInput2D::default();
        for (min,mid,max) in [(-32768.,0.,32767.),(0.,32768.,65535.),(-128.,0.,127.)] {
            for (value,expected) in [(min,-1.),(mid,0.),(max,1.)] {
                assert_eq!(crate::input::legacy_axis(value,min,max),expected);
            }
        }
        for id in 1..=16 {
            let slot = (id-1) as usize;
            input.legacy_axes[slot] = Some(GamepadState {
                left_stick: glam::vec2(-0.75,0.5), ..Default::default()
            });
            named.update(&input,&maps,Some(id),0.016);
            assert!((named.axis_raw("Horizontal") - (-0.691358)).abs()<1e-6);
            assert!((named.axis("Vertical") - (0.38271605)).abs()<1e-6);
            named.update(&input,&maps,Some(id%16+1),0.016);
            assert_eq!(named.axis("Vertical"),0.);
            named.update(&input,&maps,None,0.016);
            assert!((named.axis("Horizontal") - (-0.691358)).abs()<1e-6);
            input.legacy_axes[slot] = None;
            named.update(&input,&maps,None,0.016);
            assert_eq!(named.axis_raw("Horizontal"),0.);
        }
    }

    #[test]
    fn legacy_buttons_track_per_device_edges_and_same_frame_release() {
        let mut input = Input::default();
        input.update_legacy_buttons(7, 1 << 19);
        assert!(input.key_pressed_named("joystick 8 button 19"));
        assert!(input.key_held_named("joystick button 19"));
        assert!(!input.key_pressed_named("joystick 1 button 19"));
        input.update_legacy_buttons(7, 0);
        assert!(input.key_released_named("joystick button 19"));
        assert!(input.key_pressed_named("joystick button 19"));
        input.end_frame();
        assert!(!input.key_released_named("joystick button 19"));
        input.mouse_held.insert(winit::event::MouseButton::Right);
        assert!(input.key_held_named("mouse 1"));
    }
    #[test]
    fn fourth_pad_is_sampled_and_keyboard_names_are_unambiguous() {
        let mut input = Input::default();
        input.gamepads[3] = Some(GamepadState {
            buttons: 0x1000,
            ..Default::default()
        });
        let mut maps = InputMaps::default();
        maps.gamepads.insert(
            maps.active.clone(),
            BTreeMap::from([("MoveRight".into(), vec![GamepadControl::A])]),
        );
        let mut named = NamedInput2D::default();
        named.update(&input, &maps, None, 0.1);
        assert!(named.button("MoveRight"));
        named.update(&input, &maps, Some(3), 0.1);
        assert!(named.button_up("MoveRight"));
        assert_eq!(key_from_name("F12"), Some(KeyCode::F12));
        assert_eq!(key_from_name("[1]"), Some(KeyCode::Numpad1));
        assert_eq!(key_from_name("1"), Some(KeyCode::Digit1));
        assert_eq!(key_from_name("Left Shift"), Some(KeyCode::ShiftLeft));
        assert_eq!(key_from_name("f25"), None);
    }
}
