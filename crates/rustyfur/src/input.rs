mod action_updates;
pub use action_updates::{ActionEvent2D,ActionUpdateMode2D,ActionUpdates2D};
pub mod named;
mod capture;
use glam::Vec2;
use std::collections::HashSet;
pub use winit::event::ElementState as ButtonState;
use winit::{event::ElementState, keyboard::KeyCode};

#[cfg(windows)]
mod xinput;
#[cfg(any(all(test,windows),target_os="linux",target_os="macos",target_arch="wasm32"))]
mod joysticks;

/// Normalize a driver's inclusive range. Compute the center in f64 so
/// full signed and unsigned 32-bit device ranges cannot overflow.
#[cfg(any(test,windows,target_os="linux",target_os="macos",target_arch="wasm32"))]
fn legacy_axis(value:f64,min:f64,max:f64)->f32{
    if min>=max{return 0.;}
    let center=((max+min)*0.5).ceil().min(max-1.);
    let span=if value<center{center-min}else{max-center};
    if span<=0.{return 0.;}
    ((value-center)/span).clamp(-1.,1.) as f32
}

fn slot_names(slots:impl IntoIterator<Item=Option<String>>)->Vec<String>{
    let mut names=Vec::new();
    for (i,name) in slots.into_iter().enumerate(){
        if let Some(name)=name {
            names.resize(i,String::new());
            names.push(name);
        }
    }
    names
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum GamepadControl {
    DpadUp,
    DpadDown,
    DpadLeft,
    DpadRight,
    Start,
    Back,
    LeftStickClick,
    RightStickClick,
    LeftShoulder,
    RightShoulder,
    A,
    B,
    X,
    Y,
    LeftTrigger,
    RightTrigger,
    LeftStickLeft,
    LeftStickRight,
    LeftStickDown,
    LeftStickUp,
    RightStickLeft,
    RightStickRight,
    RightStickDown,
    RightStickUp,
}

impl GamepadControl {
    pub const ALL: [Self; 24] = [
        Self::DpadUp,
        Self::DpadDown,
        Self::DpadLeft,
        Self::DpadRight,
        Self::Start,
        Self::Back,
        Self::LeftStickClick,
        Self::RightStickClick,
        Self::LeftShoulder,
        Self::RightShoulder,
        Self::A,
        Self::B,
        Self::X,
        Self::Y,
        Self::LeftTrigger,
        Self::RightTrigger,
        Self::LeftStickLeft,
        Self::LeftStickRight,
        Self::LeftStickDown,
        Self::LeftStickUp,
        Self::RightStickLeft,
        Self::RightStickRight,
        Self::RightStickDown,
        Self::RightStickUp,
    ];

    pub fn value(self, state: GamepadState) -> f32 {
        match self {
            Self::DpadUp => f32::from(state.buttons & 0x0001 != 0),
            Self::DpadDown => f32::from(state.buttons & 0x0002 != 0),
            Self::DpadLeft => f32::from(state.buttons & 0x0004 != 0),
            Self::DpadRight => f32::from(state.buttons & 0x0008 != 0),
            Self::Start => f32::from(state.buttons & 0x0010 != 0),
            Self::Back => f32::from(state.buttons & 0x0020 != 0),
            Self::LeftStickClick => f32::from(state.buttons & 0x0040 != 0),
            Self::RightStickClick => f32::from(state.buttons & 0x0080 != 0),
            Self::LeftShoulder => f32::from(state.buttons & 0x0100 != 0),
            Self::RightShoulder => f32::from(state.buttons & 0x0200 != 0),
            Self::A => f32::from(state.buttons & 0x1000 != 0),
            Self::B => f32::from(state.buttons & 0x2000 != 0),
            Self::X => f32::from(state.buttons & 0x4000 != 0),
            Self::Y => f32::from(state.buttons & 0x8000 != 0),
            Self::LeftTrigger => (state.left_trigger).clamp(0.0, 1.0),
            Self::RightTrigger => (state.right_trigger).clamp(0.0, 1.0),
            Self::LeftStickLeft => (-state.left_stick.x).clamp(0.0, 1.0),
            Self::LeftStickRight => (state.left_stick.x).clamp(0.0, 1.0),
            Self::LeftStickDown => (-state.left_stick.y).clamp(0.0, 1.0),
            Self::LeftStickUp => (state.left_stick.y).clamp(0.0, 1.0),
            Self::RightStickLeft => (-state.right_stick.x).clamp(0.0, 1.0),
            Self::RightStickRight => (state.right_stick.x).clamp(0.0, 1.0),
            Self::RightStickDown => (-state.right_stick.y).clamp(0.0, 1.0),
            Self::RightStickUp => (state.right_stick.y).clamp(0.0, 1.0),
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct GamepadState {
    pub left_stick: Vec2,
    pub right_stick: Vec2,
    pub left_trigger: f32,
    pub right_trigger: f32,
    pub buttons: u16,
}

impl GamepadState {
    pub fn movement(self) -> Vec2 {
        let right = i8::from(self.buttons & 0x0008 != 0);
        let left = i8::from(self.buttons & 0x0004 != 0);
        let up = i8::from(self.buttons & 0x0001 != 0);
        let down = i8::from(self.buttons & 0x0002 != 0);
        let dpad = Vec2::new(f32::from(right - left), f32::from(up - down));
        if dpad == Vec2::ZERO {
            self.left_stick
        } else {
            dpad.normalize()
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum TouchPhase2D {
    Began,
    Moved,
    Stationary,
    Ended,
    Cancelled,
}

#[derive(Clone, Copy, Debug)]
pub struct Touch2D {
    pub device: winit::event::DeviceId,
    pub id: u64,
    pub position: Vec2,
    pub delta: Vec2,
    pub phase: TouchPhase2D,
}

mod devices;
pub use devices::{InputControlDescription2D, InputDevice2D};
#[derive(Default)]
pub struct Input {
    symbols: named::legacy::Symbols,
    action_frame: u64,
    xinput_connected: [bool; 4],
    gamepad_layouts: std::collections::HashMap<u8, Vec<String>>,
    device_display_names: std::collections::HashMap<InputDevice2D,String>,
    device_names: std::collections::HashMap<InputDevice2D,String>,
    device_usages: std::collections::HashMap<InputDevice2D,Vec<String>>,
    external_devices: std::collections::HashMap<u64,devices::ExternalDeviceState>,
    keyboard_access: devices::DeviceAccess,
    mouse_access: devices::DeviceAccess,
    touch_access: devices::DeviceAccess,
    touch_history_users: usize,
    touch_history: std::collections::VecDeque<Touch2D>,
    disabled_gamepads: [bool; 4],
    poll_disabled_gamepads: [bool; 4],
    touches: Vec<Touch2D>,
    mouse_held: HashSet<winit::event::MouseButton>,
    mouse_pressed: HashSet<winit::event::MouseButton>,
    mouse_released: HashSet<winit::event::MouseButton>,
    cursor: Option<Vec2>,
    captured: bool,
    mouse_delta: Vec2,
    wheel_delta: Vec2,
    held: HashSet<KeyCode>,
    pressed: HashSet<KeyCode>,
    released: HashSet<KeyCode>,
    virtual_released: HashSet<KeyCode>,
    virtual_held: HashSet<KeyCode>,
    virtual_pressed: HashSet<KeyCode>,
    #[cfg(any(all(test,windows),target_os="linux",target_os="macos",target_arch="wasm32"))]
    joysticks:joysticks::Joysticks,
    legacy_buttons:[u32;16],
    legacy_pressed:[u32;16],
    legacy_released:[u32;16],
    gamepads: [Option<GamepadState>; 4],
    legacy_axes: [Option<GamepadState>; 16],
}
impl Input {
    pub(crate) fn is_pointer_event(event: &winit::event::WindowEvent) -> bool {
        use winit::event::WindowEvent;
        matches!(event,WindowEvent::CursorMoved{..}|WindowEvent::CursorLeft{..}|WindowEvent::MouseInput{..}|WindowEvent::MouseWheel{..}|WindowEvent::Touch(_))
    }

    pub fn enable_touch_history(&mut self) {
        self.touch_history_users = self.touch_history_users.saturating_add(1);
    }
    pub fn disable_touch_history(&mut self) {
        self.touch_history_users = self.touch_history_users.saturating_sub(1);
        if self.touch_history_users == 0 {
            self.touch_history.clear();
        }
    }
    /// Recent accepted touch events in arrival order, including multiple transitions per frame.
    pub fn touch_history(&self) -> impl DoubleEndedIterator<Item = &Touch2D> {
        self.touch_history
            .iter()
            .filter(|_| !self.touch_access.disabled)
    }

    pub fn touches(&self) -> &[Touch2D] {
        if self.touch_access.disabled {
            &[]
        } else {
            &self.touches
        }
    }
    pub fn touch(&self, index: usize) -> Option<Touch2D> {
        self.touches().get(index).copied()
    }

    fn touch_event(&mut self, touch: &winit::event::Touch, consumed: bool) {
        use winit::event::TouchPhase;
        let pos = Vec2::new(touch.location.x as f32, touch.location.y as f32);
        if !pos.is_finite() {
            return;
        }
        let existing = self.touches.iter().rposition(|t| {
            t.device == touch.device_id
                && t.id == touch.id
                && !matches!(t.phase, TouchPhase2D::Ended | TouchPhase2D::Cancelled)
        });
        let update = match touch.phase {
            TouchPhase::Started if !consumed && existing.is_none() => {
                self.touches.push(Touch2D {
                    device: touch.device_id,
                    id: touch.id,
                    position: pos,
                    delta: Vec2::ZERO,
                    phase: TouchPhase2D::Began,
                });
                self.touches.len() - 1
            }
            TouchPhase::Started => return,
            phase => {
                let Some(index) = existing else { return };
                let t = &mut self.touches[index];
                t.delta += pos - t.position;
                t.position = pos;
                t.phase = match phase {
                    TouchPhase::Moved => TouchPhase2D::Moved,
                    TouchPhase::Ended => TouchPhase2D::Ended,
                    _ => TouchPhase2D::Cancelled,
                };
                index
            }
        };
        if self.touch_history_users > 0 {
            if self.touch_history.len() == 1024 {
                self.touch_history.pop_front();
            }
            self.touch_history.push_back(self.touches[update]);
        }
    }

    /// Last cursor position in physical pixels in the input window.
    pub fn cursor_position(&self) -> Option<Vec2> {
        if self.mouse_access.disabled {
            None
        } else {
            self.cursor
        }
    }
    /// Physical pixel movement during this frame. Positive Y points up.
    pub fn mouse_delta(&self) -> Vec2 {
        if self.mouse_access.disabled { Vec2::ZERO } else { self.mouse_delta }
    }
    /// Wheel displacement in lines. Pixel-scrolling devices use 40 physical pixels per line.
    pub fn wheel_delta(&self) -> Vec2 {
        if self.mouse_access.disabled { Vec2::ZERO } else { self.wheel_delta }
    }
    pub fn mouse_down(&self, button: winit::event::MouseButton) -> bool {
        !self.mouse_access.disabled && self.mouse_held.contains(&button)
    }
    pub fn mouse_pressed(&self, button: winit::event::MouseButton) -> bool {
        !self.mouse_access.disabled && self.mouse_pressed.contains(&button)
    }
    pub fn mouse_released(&self, button: winit::event::MouseButton) -> bool {
        !self.mouse_access.disabled && self.mouse_released.contains(&button)
    }

    pub(crate) fn pointer_event(&mut self, event: &winit::event::WindowEvent, consumed: bool) {
        use winit::event::WindowEvent;
        if matches!(event, WindowEvent::Touch(_)) {
            if !self.touch_access.receives() {
                return;
            }
        } else if !self.mouse_access.receives() {
            return;
        }
        match event {
            WindowEvent::Touch(t) => self.touch_event(t, consumed),
            WindowEvent::CursorMoved { position, .. } => {
                let next = Vec2::new(position.x as f32, position.y as f32);
                if next.is_finite() {
                    if let Some(previous) = self.cursor.replace(next) {
                        if !consumed && !self.captured {
                            self.mouse_delta += (next - previous) * Vec2::new(1., -1.);
                        }
                    }
                }
            }
            WindowEvent::MouseWheel { delta, .. } if !consumed => {
                use winit::event::MouseScrollDelta;
                let amount = match delta {
                    MouseScrollDelta::LineDelta(x, y) => Vec2::new(*x, *y),
                    MouseScrollDelta::PixelDelta(p) => Vec2::new(p.x as f32, p.y as f32) / 40.,
                };
                if amount.is_finite() { self.wheel_delta += amount; }
            }
            WindowEvent::CursorLeft { .. } => self.cursor = None,
            WindowEvent::MouseInput {
                button,
                state: ElementState::Pressed,
                ..
            } if !consumed => {
                if self.mouse_held.insert(*button) {
                    self.mouse_pressed.insert(*button);
                }
            }
            WindowEvent::MouseInput {
                button,
                state: ElementState::Released,
                ..
            } => {
                if self.mouse_held.remove(button) {
                    self.mouse_released.insert(*button);
                }
            }
            _ => {}
        }
    }

    pub fn key(&mut self, key: KeyCode, state: ElementState) {
        if state==ElementState::Released { self.symbols.release(key); }
        if !self.keyboard_access.receives() {
            return;
        }
        if state == ElementState::Pressed {
            if self.held.insert(key) {
                self.pressed.insert(key);
            }
        } else if self.held.remove(&key) && !self.virtual_held.contains(&key) {
            self.released.insert(key);
        }
    }
    pub fn down(&self, key: KeyCode) -> bool {
        (!self.keyboard_access.disabled && self.held.contains(&key))
            || self.virtual_held.contains(&key)
    }
    pub fn pressed(&self, key: KeyCode) -> bool {
        (!self.keyboard_access.disabled && self.pressed.contains(&key))
            || self.virtual_pressed.contains(&key)
    }
    pub fn released(&self, key: KeyCode) -> bool {
        (!self.keyboard_access.disabled && self.released.contains(&key))
            || self.virtual_released.contains(&key)
    }
    pub fn held_keys(&self) -> impl Iterator<Item = KeyCode> + '_ {
        self.virtual_held
            .iter()
            .chain(
                self.held
                    .difference(&self.virtual_held)
                    .filter(|_| !self.keyboard_access.disabled),
            )
            .copied()
    }
    pub fn pressed_keys(&self) -> impl Iterator<Item = KeyCode> + '_ {
        self.virtual_pressed
            .iter()
            .chain(
                self.pressed
                    .difference(&self.virtual_pressed)
                    .filter(|_| !self.keyboard_access.disabled),
            )
            .copied()
    }
    pub(crate) fn action_frame(&self) -> u64 { self.action_frame }

    pub fn end_frame(&mut self) {
        self.action_frame = self.action_frame.wrapping_add(1);
        self.mouse_delta = Vec2::ZERO;
        self.wheel_delta = Vec2::ZERO;
        self.symbols.finish();
        self.legacy_pressed.fill(0);
        self.legacy_released.fill(0);
        self.touches.retain_mut(|t| {
            if matches!(t.phase, TouchPhase2D::Ended | TouchPhase2D::Cancelled) {
                return false;
            }
            t.phase = TouchPhase2D::Stationary;
            t.delta = Vec2::ZERO;
            true
        });
        self.mouse_pressed.clear();
        self.mouse_released.clear();
        self.pressed.clear();
        self.virtual_pressed.clear();
        self.virtual_released.clear();
        self.released.clear();
    }
    pub fn clear(&mut self) {
        self.clear_physical();
        self.virtual_held.clear();
        self.virtual_pressed.clear();
        self.virtual_released.clear();
        self.released.clear();
    }
    pub(crate) fn clear_physical(&mut self) {
        self.symbols=Default::default();
        self.mouse_delta = Vec2::ZERO;
        self.wheel_delta = Vec2::ZERO;
        self.touches.clear();
        self.touch_history.clear();
        self.mouse_held.clear();
        self.mouse_pressed.clear();
        self.mouse_released.clear();
        self.cursor = None;
        self.held.clear();
        self.pressed.clear();
        self.released.clear();
        self.gamepads = [None; 4];
        self.legacy_axes = [None; 16];
        self.legacy_buttons.fill(0);self.legacy_pressed.fill(0);self.legacy_released.fill(0);
    }

    /// Connected legacy joystick product names. Windows multimedia IDs may differ from XInput slots.
    pub fn joystick_names(&self) -> Vec<String> {
        #[cfg(windows)]
        {
            xinput::joystick_names()
        }
        #[cfg(any(target_os="linux",target_os="macos",target_arch="wasm32"))]
        { self.joysticks.names() }
        #[cfg(not(any(windows,target_os="linux",target_os="macos",target_arch="wasm32")))]
        { Vec::new() }
    }

    pub fn set_gamepad_enabled(&mut self, slot: u8, enabled: bool, keep_polling: bool) -> bool {
        let Some(index) = slot.checked_sub(1).map(usize::from).filter(|i| *i < 4) else {
            return false;
        };
        self.disabled_gamepads[index] = !enabled;
        if !enabled {
            self.legacy_buttons[index]=0;self.legacy_pressed[index]=0;self.legacy_released[index]=0;
        }
        self.poll_disabled_gamepads[index] = !enabled && keep_polling;
        if !enabled && !keep_polling {
            self.gamepads[index] = None;
            self.legacy_axes[index] = None;
        }
        true
    }

    pub fn gamepad(&self, slot: u8) -> Option<GamepadState> {
        let index = usize::from(slot.checked_sub(1)?);
        if *self.disabled_gamepads.get(index)? {
            return None;
        }
        self.gamepads[index]
    }

    fn update_legacy_buttons(&mut self,slot:usize,next:u32) {
        let previous=std::mem::replace(&mut self.legacy_buttons[slot],next);
        self.legacy_pressed[slot]|=next & !previous;
        self.legacy_released[slot]|=previous & !next;
    }
    pub(crate) fn poll_gamepads(&mut self) {
        #[cfg(any(target_os="linux",target_os="macos",target_arch="wasm32"))]
        self.poll_joysticks();
        #[cfg(windows)]
        {
            let samples: [_;4] = std::array::from_fn(|i| {
                if self.disabled_gamepads[i] && !self.poll_disabled_gamepads[i] {
                    None
                } else {
                    xinput::sample(i as u32)
                }
            });
            self.gamepads=samples.map(|sample|sample.map(|s|s.0));
            self.legacy_axes[..4].copy_from_slice(&samples.map(|sample|sample.map(|s|s.1)));
            self.xinput_connected = self.gamepads.map(|state| state.is_some());
            for slot in 0..16 {
                let legacy=xinput::legacy_sample(slot as u32);
                if slot>=4 || self.legacy_axes[slot].is_none(){
                    self.legacy_axes[slot]=legacy.map(|(_,axes)|axes);
                }
                let value=if self.disabled_gamepads.get(slot)==Some(&true) {0} else {legacy.map(|(buttons,_)|buttons).unwrap_or_else(||self.gamepads.get(slot).copied().flatten().map_or(0,|p|{
                    [0x1000,0x2000,0x4000,0x8000,0x100,0x200,0x20,0x10,0x40,0x80].iter().enumerate().fold(0,|bits,(i,&mask)|bits | (u32::from(p.buttons&mask!=0)<<i))
                }))};
                self.update_legacy_buttons(slot,value);
            }
        }
    }
    pub(crate) fn set_virtual(&mut self, keys: &[KeyCode]) {
        let next: HashSet<_> = keys.iter().copied().collect();
        self.virtual_pressed = next.difference(&self.virtual_held).copied().collect();
        self.virtual_released.extend(
            self.virtual_held
                .difference(&next)
                .filter(|key| self.keyboard_access.disabled || !self.held.contains(key))
                .copied(),
        );
        self.virtual_held = next;
    }
    pub(crate) fn physical_down(&self, key: KeyCode) -> bool {
        !self.keyboard_access.disabled && self.held.contains(&key)
    }
    pub fn movement(&self) -> Vec2 {
        let right = self.down(KeyCode::KeyD) || self.down(KeyCode::ArrowRight);
        let left = self.down(KeyCode::KeyA) || self.down(KeyCode::ArrowLeft);
        let up = self.down(KeyCode::KeyW) || self.down(KeyCode::ArrowUp);
        let down = self.down(KeyCode::KeyS) || self.down(KeyCode::ArrowDown);
        Vec2::new(
            right as i32 as f32 - left as i32 as f32,
            up as i32 as f32 - down as i32 as f32,
        )
        .normalize_or_zero()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        canvas::{apply_player_input_maps, UiPlayer2D},
        components::{Rigidbody2D, Velocity},
        project_data::{self, InputActions, InputMaps},
    };
    use std::collections::BTreeMap;

    #[test]
    fn players_use_distinct_saved_maps_and_analog_bindings() -> anyhow::Result<()> {
        let project = tempfile::tempdir()?;
        let mut maps = InputMaps::default();
        maps.maps.insert("Pilot".into(), InputActions::default());
        maps.gamepads.insert(
            "Pilot".into(),
            BTreeMap::from([
                ("MoveLeft".into(), vec![GamepadControl::RightStickLeft]),
                ("MoveUp".into(), vec![GamepadControl::A]),
            ]),
        );
        project_data::save(project.path(), &maps)?;
        let maps = InputMaps::load(project.path())?;
        let mut input = Input::default();
        input.key(KeyCode::KeyD, ElementState::Pressed);
        input.gamepads[0] = Some(GamepadState {
            left_stick: Vec2::X,
            right_stick: Vec2::new(-0.6, 0.0),
            buttons: 0x1000,
            ..Default::default()
        });
        let mut world = hecs::World::new();
        let keyboard = world.spawn((
            UiPlayer2D::default(),
            Rigidbody2D::default(),
            Velocity(Vec2::ZERO),
        ));
        let controller = world.spawn((
            UiPlayer2D {
                player: 2,
                gamepad: 1,
                ..Default::default()
            },
            Rigidbody2D::default(),
            Velocity(Vec2::ZERO),
        ));
        {
            let mut player = world.get::<&mut UiPlayer2D>(controller)?;
            player.switch_current_action_map(&maps, "pILOT")?;
            player.switch_current_action_map(&maps, &maps.map_id("Pilot").unwrap().to_string())?;
            assert!(player.switch_current_action_map(&maps, "Missing").is_err());
            assert_eq!(player.input_map, "Pilot");
            assert_eq!(player.gamepad, 1);
        }
        assert_eq!(maps.active, "Gameplay");
        apply_player_input_maps(&mut world, &maps, &input);
        assert_eq!(world.get::<&Velocity>(keyboard)?.0, Vec2::X * 5.0);
        assert!(
            (world.get::<&Velocity>(controller)?.0 - Vec2::new(-0.6, 1.0).normalize() * 5.0)
                .length()
                < 1e-5
        );
        input.gamepads[0] = None;
        apply_player_input_maps(&mut world, &maps, &input);
        assert_eq!(world.get::<&Velocity>(controller)?.0, Vec2::ZERO);
        Ok(())
    }
}

#[cfg(test)]
mod pointer_edge_tests {
    use super::*;
    use winit::event::{DeviceId, MouseButton, WindowEvent};
    #[test]
    fn touch_history_is_reference_counted_and_retains_end_events_across_frames() {
        use winit::event::{Touch, TouchPhase};
        let mut input = Input::default();
        input.enable_touch_history();
        input.enable_touch_history();
        for (x, phase) in [
            (0., TouchPhase::Started),
            (7., TouchPhase::Moved),
            (9., TouchPhase::Ended),
        ] {
            input.touch_event(
                &Touch {
                    device_id: DeviceId::dummy(),
                    phase,
                    location: winit::dpi::PhysicalPosition::new(x, 0.),
                    force: None,
                    id: 2,
                },
                false,
            );
        }
        input.end_frame();
        input.disable_touch_history();
        assert_eq!(input.touches().len(), 0);
        assert_eq!(
            input.touch_history().map(|t| t.phase).collect::<Vec<_>>(),
            [
                TouchPhase2D::Began,
                TouchPhase2D::Moved,
                TouchPhase2D::Ended
            ]
        );
        input.disable_touch_history();
        assert_eq!(input.touch_history().count(), 0);
    }
    #[test]
    fn paused_gamepad_is_hidden_until_reenabled() {
        let mut input = Input::default();
        input.gamepads[3] = Some(Default::default());
        assert!(input.set_gamepad_enabled(4, false, true));
        assert!(input.gamepad(4).is_none());
        assert!(input.set_gamepad_enabled(4, true, false));
        assert!(input.gamepad(4).is_some());
        assert!(!input.set_gamepad_enabled(5, true, false));
    }
    #[test]
    fn releases_are_delivered_once_and_consumed_presses_are_ignored() {
        let mut input = Input::default();
        let event = |state| WindowEvent::MouseInput {
            device_id: DeviceId::dummy(),
            state,
            button: MouseButton::Left,
        };
        input.pointer_event(&event(ElementState::Pressed), true);
        assert!(!input.mouse_down(MouseButton::Left));
        input.pointer_event(&event(ElementState::Pressed), false);
        assert!(input.mouse_pressed(MouseButton::Left));
        input.end_frame();
        input.pointer_event(&event(ElementState::Released), true);
        assert!(input.mouse_released(MouseButton::Left));
        assert!(!input.mouse_down(MouseButton::Left));
        input.key(KeyCode::KeyA, ElementState::Pressed);
        input.set_virtual(&[KeyCode::KeyA]);
        input.key(KeyCode::KeyA, ElementState::Released);
        assert!(!input.released(KeyCode::KeyA));
        input.set_virtual(&[]);
        assert!(input.released(KeyCode::KeyA));
        input.end_frame();
        assert!(!input.released(KeyCode::KeyA));
        assert!(!input.mouse_released(MouseButton::Left));
    }
}
