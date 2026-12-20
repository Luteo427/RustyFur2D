mod control_path;
use super::*;
use crate::{canvas::UiPlayer2D, input::InputDevice2D};
use glam::Vec2;

/// Value retained by a player action in its control's native 2D representation.
#[derive(Clone, PartialEq, Debug)]
pub enum ActionValue2D {
    Scalar(f32),
    Vector(Vec2),
    Custom(CustomActionValue2D),
}
impl Default for ActionValue2D {
    fn default() -> Self {
        Self::Scalar(0.)
    }
}
impl ActionValue2D {
    pub fn magnitude(&self) -> f32 {
        match self {
            Self::Scalar(v) => v.abs(),
            Self::Vector(v) => v.length(),
            Self::Custom(v) => v.magnitude,
        }
    }
    pub fn zero(&self) -> Self {
        match self {
            Self::Scalar(_) => Self::Scalar(0.),
            Self::Vector(_) => Self::Vector(Vec2::ZERO),
            Self::Custom(v) => Self::Custom(v.neutral()),
        }
    }
}

impl TryFrom<ActionValue2D> for f32 {
    type Error = anyhow::Error;
    fn try_from(value: ActionValue2D) -> Result<Self> {
        match value {
            ActionValue2D::Scalar(value) => Ok(value),
            _ => anyhow::bail!("Cannot read the control as a scalar"),
        }
    }
}
impl TryFrom<ActionValue2D> for Vec2 {
    type Error = anyhow::Error;
    fn try_from(value: ActionValue2D) -> Result<Self> {
        match value {
            ActionValue2D::Vector(value) => Ok(value),
            _ => anyhow::bail!("Cannot read the control as a vector"),
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum ActionControlId {
    Binding(InputGuid),
    Resolved(InputGuid,usize),
    Composite(InputGuid),
    Key(KeyCode),
    Gamepad(GamepadControl),
}

#[derive(Clone)]
pub(crate) struct BindingSample {
    pub actuation:Option<f32>,
    pub key: (ActionControlId, Option<InputDevice2D>),
    pub value: ActionValue2D,
    pub press: f32,
    pub explicit: bool,
    pub control_threshold: Option<f32>,
}

impl BindingSample {
    fn legacy(control: ActionControlId, device: InputDevice2D, value: f32, press: f32) -> Self {
        Self {
            actuation:None,
            key: (control, Some(device)),
            value: ActionValue2D::Scalar(value),
            press,
            explicit: false,
            control_threshold: None,
        }
    }
    pub fn magnitude(&self) -> f32 {
        self.actuation.unwrap_or_else(||self.value.magnitude())
    }
}

#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum SchemeDevice2D {
    ControlPath(String),
    Keyboard,
    Mouse,
    Touchscreen,
    Gamepad,
    Pointer,
    Any,
}

impl SchemeDevice2D {
    fn match_control(&self, device: InputDevice2D, input: Option<&Input>) -> Option<(String, f32)> {
        if let Self::ControlPath(path) = self {
            return resolve_path(path, device, input);
        }
        let layout = match self {
            Self::Mouse => "Mouse",
            Self::Keyboard => "Keyboard",
            Self::Gamepad => "Gamepad",
            Self::Touchscreen => "Touchscreen",
            Self::Pointer => "Pointer",
            Self::Any => return Some((String::new(), 1.)),
            Self::ControlPath(_) => unreachable!(),
        };
        Some((String::new(), layout_score(device, layout, input)?))
    }
}

fn layout_score(device: InputDevice2D, pattern: &str, input: Option<&Input>) -> Option<f32> {
    let builtin: &[&str] = match device {
        InputDevice2D::Keyboard => &["Keyboard"],
        InputDevice2D::Gamepad(_) => &["Gamepad"],
        InputDevice2D::Mouse => &["Mouse", "Pointer"],
        InputDevice2D::Touchscreen => &["Touchscreen", "Pointer"],
        InputDevice2D::External(_) => &[],
    };
    let prefix = input
        .map(|state| state.device_layout_prefix(device))
        .unwrap_or_default();
    let mut matched = false;
    for (depth, layout) in prefix
        .iter()
        .map(String::as_str)
        .chain(builtin.iter().copied())
        .enumerate()
    {
        if control_path::selector_matches(pattern, layout) {
            matched = true;
            if pattern.eq_ignore_ascii_case(layout)
                || (pattern.contains('\\') && !pattern.contains('*'))
            {
                return Some(1. + 1. / (1. + depth as f32));
            }
        }
    }
    matched.then_some(1.)
}

fn resolve_path(path:&str, device:InputDevice2D,input:Option<&Input>)->Option<(String,f32)> {
    let (control,score)=device_match(path,device,input)?;
    let mut found=None;
    control_path::visit_matches(device,control,input,|_,canonical|{
        found=Some((canonical.to_lowercase(),score));
        true
    });
    found
}

fn device_match<'a>(path:&'a str,device:InputDevice2D,input:Option<&Input>)->Option<(&'a str,f32)> {
    let path = path.strip_prefix('/').unwrap_or(path);
    let (root, control) = control_path::split_step(path);
    let (layout, mut suffix) = if let Some(spec) = root.strip_prefix('<') {
        control_path::split_selector(spec, '>')?
    } else {
        ("*", root)
    };
    while let Some(spec) = suffix.strip_prefix('{') {
        let (usage, rest) = control_path::split_selector(spec, '}')?;
        if !input?
            .device_usages(device)
            .iter()
            .any(|u| control_path::selector_matches(usage, u))
        {
            return None;
        }
        suffix = rest;
    }
    let default_name = match device {
        InputDevice2D::Keyboard => "Keyboard".into(),
        InputDevice2D::Mouse => "Mouse".into(),
        InputDevice2D::Touchscreen => "Touchscreen".into(),
        InputDevice2D::Gamepad(1) => "Gamepad".into(),
        InputDevice2D::Gamepad(slot) => format!("Gamepad{}", slot.saturating_sub(1)),
        InputDevice2D::External(_) => String::new(),
    };
    let name = input
        .and_then(|state| state.device_name(device))
        .unwrap_or(&default_name);
    if let Some(spec) = suffix.strip_prefix("#(") {
        let (display, rest) = control_path::split_selector(spec, ')')?;
        let actual = input
            .and_then(|state| state.device_display_name(device))
            .unwrap_or(name);
        if !control_path::selector_matches(display, actual) {
            return None;
        }
        suffix = rest;
    }
    if !suffix.is_empty() && !control_path::name_matches(suffix, name) {
        return None;
    }
    let score = if root.starts_with('<') {
        layout_score(device, layout, input)?
    } else {
        1.
    };
    Some((control,score))
}

fn keyboard_path(control: &str) -> Option<KeyCode> {
    use KeyCode::*;
    Some(match control.to_ascii_lowercase().as_str() {
        "leftarrow" => ArrowLeft,
        "rightarrow" => ArrowRight,
        "uparrow" => ArrowUp,
        "downarrow" => ArrowDown,
        "leftctrl" => ControlLeft,
        "rightctrl" => ControlRight,
        "leftshift" => ShiftLeft,
        "rightshift" => ShiftRight,
        "leftalt" => AltLeft,
        "rightalt" => AltRight,
        "leftmeta" => SuperLeft,
        "rightmeta" => SuperRight,
        _ => return crate::input::named::key_from_name(control),
    })
}
#[cfg(test)]
fn read_binding(
    device: InputDevice2D,
    path: &str,
    input: &Input,
) -> Option<(ActionValue2D, Option<f32>)> {
    let (path, _) = resolve_path(path, device, Some(input))?;
    Some(resolved_binding_value(device, &path, input))
}

fn resolved_binding_value(
    device: InputDevice2D,
    path: &str,
    input: &Input,
) -> (ActionValue2D, Option<f32>) {
    use ActionValue2D::{Scalar, Vector};
    if let InputDevice2D::External(id) = device {
        let desc = input
            .external_controls(id)
            .and_then(|nodes| nodes.iter().find(|c| c.path.eq_ignore_ascii_case(path)));
        if let Some(value)=input.external_typed_value(id,path) {
            return (ActionValue2D::Custom(value.clone()),desc.and_then(|c|c.press_point));
        }
        if desc.is_some_and(|c| {
            c.layout.eq_ignore_ascii_case("Vector2")
                || c.base_layouts
                    .iter()
                    .any(|p| p.eq_ignore_ascii_case("Vector2"))
        }) {
            return (
                Vector(Vec2::new(
                    input.external_control_value(id, &format!("{path}/x")),
                    input.external_control_value(id, &format!("{path}/y")),
                )),
                None,
            );
        }
        return (
            Scalar(input.external_control_value(id, path)),
            desc.and_then(|c| c.press_point),
        );
    }
    let vector = match (device, path) {
        (InputDevice2D::Mouse, "position") => Some(input.cursor_position().unwrap_or_default()),
        (InputDevice2D::Mouse, "delta") => Some(input.mouse_delta()),
        (InputDevice2D::Mouse, "scroll") => Some(input.wheel_delta()),
        (InputDevice2D::Gamepad(slot), "leftstick") => {
            Some(input.gamepad(slot).map_or(Vec2::ZERO, |s| s.left_stick))
        }
        (InputDevice2D::Gamepad(slot), "rightstick") => {
            Some(input.gamepad(slot).map_or(Vec2::ZERO, |s| s.right_stick))
        }
        (InputDevice2D::Gamepad(slot), "dpad") => {
            Some(input.gamepad(slot).map_or(Vec2::ZERO, |s| {
                Vec2::new(
                    GamepadControl::DpadRight.value(s) - GamepadControl::DpadLeft.value(s),
                    GamepadControl::DpadUp.value(s) - GamepadControl::DpadDown.value(s),
                )
                .normalize_or_zero()
            }))
        }
        (InputDevice2D::Touchscreen, "position" | "primarytouch/position") => {
            Some(input.touches().first().map_or(Vec2::ZERO, |t| t.position))
        }
        (InputDevice2D::Touchscreen, "delta" | "primarytouch/delta") => {
            Some(input.touches().first().map_or(Vec2::ZERO, |t| t.delta))
        }
        _ => None,
    };
    (
        vector.map_or_else(|| Scalar(scalar_control(device, path, input)), Vector),
        None,
    )
}

fn scalar_control(device: InputDevice2D, path: &str, input: &Input) -> f32 {
    match device {
        InputDevice2D::External(id) => input.external_control_value(id, path),
        InputDevice2D::Keyboard => keyboard_path(path).map_or(0., |key| f32::from(input.down(key))),
        InputDevice2D::Gamepad(slot) => input.gamepad(slot).map_or(0., |state| match path {
            "leftstick/x" => state.left_stick.x,
            "leftstick/y" => state.left_stick.y,
            "rightstick/x" => state.right_stick.x,
            "rightstick/y" => state.right_stick.y,
            _ => GamepadControl::ALL
                .iter()
                .find(|&&c| {
                    BindingControl2D::Gamepad(c).input_path()["<Gamepad>/".len()..]
                        .eq_ignore_ascii_case(path)
                })
                .map_or(0., |c| c.value(state)),
        }),
        InputDevice2D::Mouse => {
            use winit::event::MouseButton::*;
            let button = match path {
                "press" | "leftbutton" => Some(Left),
                "rightbutton" => Some(Right),
                "middlebutton" => Some(Middle),
                "forwardbutton" => Some(Forward),
                "backbutton" => Some(Back),
                _ => None,
            };
            if let Some(button) = button {
                return f32::from(input.mouse_down(button));
            }
            let Some((axis, component)) = path.split_once('/') else {
                return 0.;
            };
            let value = match axis {
                "position" => input.cursor_position().unwrap_or_default(),
                "delta" => input.mouse_delta(),
                "scroll" => input.wheel_delta(),
                _ => return 0.,
            };
            match component {
                "x" => value.x,
                "y" => value.y,
                "left" => (-value.x).max(0.),
                "right" => value.x.max(0.),
                "up" => value.y.max(0.),
                "down" => (-value.y).max(0.),
                _ => 0.,
            }
        }
        InputDevice2D::Touchscreen if matches!(path, "press" | "primarytouch/press") => {
            f32::from(input.touches().iter().any(|t| {
                !matches!(
                    t.phase,
                    crate::input::TouchPhase2D::Ended | crate::input::TouchPhase2D::Cancelled
                )
            }))
        }
        _ => 0.,
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct SchemeRequirement2D {
    pub device: SchemeDevice2D,
    #[serde(default)]
    pub optional: bool,
    #[serde(default)]
    pub or_previous: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ControlScheme2D {
    pub name: String,
    #[serde(default)]
    pub binding_group: String,
    #[serde(default)]
    pub requirements: Vec<SchemeRequirement2D>,
}

impl ControlScheme2D {
    fn score(&self, devices: &[InputDevice2D], input: Option<&Input>) -> Option<f32> {
        if self.requirements.is_empty() {
            return Some(0.5);
        }
        let mut used = std::collections::HashSet::new();
        let mut score = 0.;

        let mut chain_matched = false;
        let mut chain_needs_match = false;
        for (i, requirement) in self.requirements.iter().enumerate() {
            if requirement.or_previous && chain_matched {
                continue;
            }
            if matches!(&requirement.device,SchemeDevice2D::ControlPath(p) if p.is_empty()) {
                score += 1.;
                continue;
            }
            let found = devices.iter().copied().find_map(|device| {
                let (control, weight) = requirement.device.match_control(device, input)?;
                let key = (device, control);
                (!used.contains(&key)).then_some((key, weight))
            });
            let matched = found.is_some();
            if let Some((key, weight)) = found {
                used.insert(key);
                score += weight;
            }
            if self
                .requirements
                .get(i + 1)
                .is_some_and(|next| next.or_previous)
            {
                chain_matched |= matched;
                chain_needs_match |= !matched && !requirement.optional;
            } else if requirement.or_previous && i + 1 == self.requirements.len() {
                if !matched && chain_needs_match {
                    return None;
                }
            } else {
                if !matched && !requirement.optional {
                    return None;
                }
                if i > 0 && self.requirements[i - 1].or_previous {
                    if !chain_matched && chain_needs_match {
                        return None;
                    }
                    chain_matched = false;
                }
            }
        }
        Some(score)
    }
}

impl InputMaps {
    pub fn control_scheme(&self, name: &str) -> Option<&ControlScheme2D> {
        self.control_schemes
            .iter()
            .find(|scheme| input_ids::named(&scheme.name, name))
    }

    pub(super) fn validate_control_schemes(&self) -> Result<()> {
        let mut names = std::collections::HashSet::new();
        for scheme in &self.control_schemes {
            ensure!(
                has_name(&scheme.name) && names.insert(scheme.name.to_lowercase()),
                "Invalid or duplicate control scheme"
            );
        }
        Ok(())
    }
}

type ControlObserver = Box<dyn Fn(&UiPlayer2D) + Send + Sync>;

/// Runtime subscriptions belong to one player instance and are excluded from scene data.
#[derive(Default)]
pub struct PlayerControlListeners2D(std::collections::BTreeMap<u64, ControlObserver>);
impl Clone for PlayerControlListeners2D {
    fn clone(&self) -> Self {
        Self::default()
    }
}
impl PartialEq for PlayerControlListeners2D {
    fn eq(&self, _other: &Self) -> bool {
        true
    }
}
impl std::fmt::Debug for PlayerControlListeners2D {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("PlayerControlListeners2D")
            .field("count", &self.0.len())
            .finish()
    }
}

impl UiPlayer2D {
    pub fn subscribe_controls_changed(
        &mut self,
        observer: impl Fn(&UiPlayer2D) + Send + Sync + 'static,
    ) -> u64 {
        use std::sync::atomic::{AtomicU64, Ordering};
        static NEXT: AtomicU64 = AtomicU64::new(1);
        let id = NEXT
            .try_update(Ordering::Relaxed, Ordering::Relaxed, |id| id.checked_add(1))
            .expect("Exhausted player subscriptions");
        self.controls_changed.0.insert(id, Box::new(observer));
        id
    }

    pub fn unsubscribe_controls_changed(&mut self, id: u64) -> bool {
        self.controls_changed.0.remove(&id).is_some()
    }

    pub fn switch_named_control_scheme(
        &mut self,
        maps: &InputMaps,
        name: &str,
        devices: &[InputDevice2D],
    ) -> Result<()> {
        let scheme = maps
            .control_scheme(name)
            .context("Unknown control scheme")?;
        self.pair_scheme(scheme, devices)
    }

    pub fn switch_matching_control_scheme(
        &mut self,
        maps: &InputMaps,
        devices: &[InputDevice2D],
    ) -> Result<bool> {
        self.select_matching_scheme(maps, devices, None)
    }

    pub fn switch_matching_scheme_with_input(
        &mut self,
        maps: &InputMaps,
        devices: &[InputDevice2D],
        input: &Input,
    ) -> Result<bool> {
        self.select_matching_scheme(maps, devices, Some(input))
    }

    fn select_matching_scheme(
        &mut self,
        maps: &InputMaps,
        devices: &[InputDevice2D],
        input: Option<&Input>,
    ) -> Result<bool> {
        let mut best = None;
        for scheme in &maps.control_schemes {
            if let Some(score) = scheme.score(devices, input) {
                if best.is_none_or(|(current, _)| score > current) {
                    best = Some((score, scheme));
                }
            }
        }
        let Some((_, scheme)) = best else {
            return Ok(false);
        };
        self.pair_scheme(scheme, devices)?;
        Ok(true)
    }

    fn pair_scheme(&mut self, scheme: &ControlScheme2D, devices: &[InputDevice2D]) -> Result<()> {
        ensure!(
            devices
                .iter()
                .all(|d| !matches!(d,InputDevice2D::Gamepad(slot) if !(1..=4).contains(slot))),
            "Invalid gamepad slot"
        );
        if self.control_scheme.as_ref() == Some(&scheme.name)
            && self.paired_devices.iter().all(|d| devices.contains(d))
            && devices.iter().all(|d| self.paired_devices.contains(d))
        {
            return Ok(());
        }
        if self.control_scheme.is_none() && self.paired_devices.is_empty() {
            let previous = if self.gamepad == 0 {
                InputDevice2D::Keyboard
            } else {
                InputDevice2D::Gamepad(self.gamepad)
            };
            if devices.contains(&previous) {
                self.paired_devices.push(previous);
            }
        }
        self.paired_devices.retain(|d| devices.contains(d));
        for &device in devices {
            if !self.paired_devices.contains(&device) {
                self.paired_devices.push(device);
            }
        }
        self.control_scheme = Some(scheme.name.clone());
        for callback in self.controls_changed.0.values() {
            callback(self);
        }
        Ok(())
    }

    pub(crate) fn scheme_movement(
        &self,
        maps: &InputMaps,
        map: &str,
        prefix: &str,
        input: &Input,
    ) -> Vec2 {
        let names = ["MoveLeft", "MoveRight", "MoveDown", "MoveUp"].map(|s| format!("{prefix}{s}"));
        let [left, right, down, up] = self
            .read_scheme_actions(maps, map, names.each_ref().map(String::as_str), input)
            .unwrap_or_default();
        Vec2::new(right - left, up - down).clamp_length_max(1.)
    }

    /// Read a scalar action from the active scheme's group and paired devices.
    pub fn scheme_action_value(
        &self,
        maps: &InputMaps,
        action: &str,
        input: &Input,
    ) -> Result<f32> {
        let map = if self.input_map.is_empty() {
            &maps.active
        } else {
            &self.input_map
        };
        Ok(self.read_scheme_actions(maps, map, [action], input)?[0])
    }

    fn read_scheme_actions<const N: usize>(
        &self,
        maps: &InputMaps,
        map: &str,
        names: [&str; N],
        input: &Input,
    ) -> Result<[f32; N]> {
        let mut axes = [0.0f32; N];
        if self.control_scheme.is_some() {
            let mut chords = self.action_state.chords.get(map).cloned().unwrap_or_default();
            let mut shortcuts = self.action_state.shortcuts.get(map).cloned().unwrap_or_default();
            self.visit_input_actions(maps, map, input, &mut chords, &mut shortcuts, |action, sample| {
                let ActionValue2D::Scalar(value) = sample.value else {
                    return;
                };
                if let Some(i) = names.iter().position(|&a| a == action) {
                    if value.abs() > axes[i].abs() {
                        axes[i] = value;
                    }
                }
            })?;
        }
        Ok(axes)
    }

    pub(crate) fn visit_input_actions(
        &self,
        maps: &InputMaps,
        map: &str,
        input: &Input,
        states: &mut BTreeMap<InputGuid, super::modifiers::ChordState>,
        shortcuts: &mut super::shortcuts::ShortcutState,
        mut visit: impl FnMut(&str, BindingSample),
    ) -> Result<()> {
        if maps.shortcut_mode == ShortcutMode2D::Independent {
            return self.visit_composites(maps, map, input, states, visit);
        }
        let mut samples = Vec::new();
        self.visit_composites(maps, map, input, states, |name, sample| {
            samples.push((name.to_owned(), sample));
        })?;
        shortcuts.filter(maps, map, states, &mut samples)?;
        for (name, sample) in samples {
            visit(&name, sample);
        }
        Ok(())
    }

    fn visit_composites(
        &self,
        maps: &InputMaps,
        map: &str,
        input: &Input,
        states: &mut BTreeMap<InputGuid, super::modifiers::ChordState>,
        mut visit: impl FnMut(&str, BindingSample),
    ) -> Result<()> {
        if !self.accepts_map_input(map) { states.clear(); return Ok(()); }
        states.retain(|id, _| maps.modifier_composites.iter().any(|config| config.id == *id));
        if maps.modifier_composites.is_empty() && maps.direction_composites.is_empty() && maps.axis_composites.is_empty() {
            return self.visit_raw_actions(maps, map, input, visit);
        }
        let mut chords: Vec<_> = maps.modifier_composites.iter().filter_map(|config| {
            maps.find_action_guid(Some(map), config.action)
                .map(|a| super::modifiers::Chord::new(a.name, config))
        }).collect();
        let mut axes:Vec<_>=maps.axis_composites.iter().filter_map(|config|{
            maps.find_action_guid(Some(map),config.action).map(|a|super::axis_composite::AxisParts{name:a.name,config,values:[0.;2]})
        }).collect();
        let mut groups: Vec<_> = maps
            .direction_composites
            .iter()
            .filter_map(|config| {
                maps.find_action_guid(Some(map), config.action)
                    .map(|a| super::direction_composites::Directions::new(a.name, config))
            })
            .collect();
        self.visit_raw_actions(maps, map, input, |name, sample| {
            if let ActionControlId::Binding(id) | ActionControlId::Resolved(id,_) = sample.key.0 {
                let mut part=sample.clone();
                if let Some(chain)=maps.processors.get(&id){
                    part.value=chain.iter().fold(part.value,|v,p|p.apply(v));
                }
                if chords.iter_mut().any(|chord| chord.accept(id, part.clone(), maps.button_thresholds.press_point))
                    || axes.iter_mut().any(|axis|axis.accept(id,part.clone()))||groups.iter_mut().any(|group| group.accept(id, part.clone(), maps.button_thresholds.press_point)) {
                    return;
                }
            }
            visit(name, sample);
        })?;
        for chord in chords {
            visit(chord.name, chord.sample(maps.button_thresholds.press_point, states));
        }
        for axis in axes {visit(axis.name,axis.sample(maps.button_thresholds.press_point));}
        for group in groups {
            visit(group.name, group.sample(maps.button_thresholds.press_point));
        }
        Ok(())
    }

    fn visit_raw_actions(
        &self,
        maps: &InputMaps,
        map: &str,
        input: &Input,
        mut visit: impl FnMut(&str, BindingSample),
    ) -> Result<()> {
        if !self.accepts_map_input(map) {
            return Ok(());
        }
        if self.control_scheme.is_none()
            && maps.binding_layout.is_empty()
            && maps.modifier_composites.is_empty()
            && maps.direction_composites.is_empty() && maps.axis_composites.is_empty()
        {
            if self.gamepad == 0 {
                if let Some(actions) = maps.maps.get(map) {
                    for (name, keys) in &actions.0 {
                        for &key in keys {
                            visit(
                                name,
                                BindingSample::legacy(
                                    ActionControlId::Key(key),
                                    InputDevice2D::Keyboard,
                                    f32::from(input.down(key)),
                                    maps.button_thresholds.press_point,
                                ),
                            );
                        }
                    }
                }
            } else if let (Some(actions), Some(state)) =
                (maps.gamepads.get(map), input.gamepad(self.gamepad))
            {
                for (name, controls) in actions {
                    for control in controls {
                        visit(
                            name,
                            BindingSample::legacy(
                                ActionControlId::Gamepad(*control),
                                InputDevice2D::Gamepad(self.gamepad),
                                control.value(state),
                                maps.button_thresholds.press_point,
                            ),
                        );
                    }
                }
            }
            return Ok(());
        }
        let legacy = [if self.gamepad == 0 {
            InputDevice2D::Keyboard
        } else {
            InputDevice2D::Gamepad(self.gamepad)
        }];
        let (group, devices) = if let Some(name) = &self.control_scheme {
            let Some(scheme) = maps.control_scheme(name) else {
                return Ok(());
            };
            let group = if scheme.binding_group.is_empty() {
                &scheme.name
            } else {
                &scheme.binding_group
            };
            (Some(group), self.paired_devices.as_slice())
        } else {
            (None, legacy.as_slice())
        };
        maps.scan_bindings(Some(map), |hit, desc| {
            if let (Some(group), Some(desc)) = (group, desc) {
                if !desc.groups.is_empty() && !binding_lookup::shares_item(group, &desc.groups)? {
                    return Ok(false);
                }
            }
            for &device in devices {
                let mut emit=|control,value,control_threshold|{
                let interaction = desc.and_then(|d| d.press_point).filter(|v| *v > 0.);
                visit(
                    hit.action,
                    BindingSample {
                        actuation:None,
                        key: (control, Some(device)),
                        value,
                        press: interaction
                            .or(control_threshold)
                            .unwrap_or(maps.button_thresholds.press_point),
                        explicit: interaction.is_some(),
                        control_threshold,
                    },
                );
                };
                match (device,hit.control) {
                    (InputDevice2D::Keyboard, BindingControl2D::Key(key))=>emit(ActionControlId::Binding(hit.id()),ActionValue2D::Scalar(f32::from(input.down(key))),None),
                    (InputDevice2D::Gamepad(slot),BindingControl2D::Gamepad(c))=>emit(ActionControlId::Binding(hit.id()),ActionValue2D::Scalar(input.gamepad(slot).map_or(0.,|s|c.value(s))),None),
                    (_,BindingControl2D::Path)=>{
                        let Some((control,_))=desc.and_then(|d|device_match(&d.path,device,Some(input))) else {continue};
                        control_path::visit_matches(device,control,Some(input),|index,canonical|{
                            let (value,threshold)=resolved_binding_value(device,&canonical.to_lowercase(),input);
                            emit(ActionControlId::Resolved(hit.id(),index),value,threshold);
                            false
                        });
                    }
                    _=>{}
                }
            }
            Ok(false)
        })?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use InputDevice2D::{Gamepad, Keyboard, Mouse};
    fn scheme(name: &str, requirements: &[(SchemeDevice2D, bool, bool)]) -> ControlScheme2D {
        ControlScheme2D {
            name: name.into(),
            binding_group: name.into(),
            requirements: requirements
                .iter()
                .map(|(device, optional, or_previous)| SchemeRequirement2D {
                    device: device.clone(),
                    optional: *optional,
                    or_previous: *or_previous,
                })
                .collect(),
        }
    }
    #[test]
    fn external_layout_aliases_usages_and_display_names_select_and_drive_the_player() -> Result<()>
    {
        use crate::input::InputControlDescription2D;
        let mut input = Input::default();
        let device = InputDevice2D::External(81);
        assert!(input.register_external_controls(
            81,
            &["RustyWheelProbe", "Gamepad", "InputDevice"],
            vec![InputControlDescription2D {
                path: "throttle".into(),
                layout: "Axis".into(),
                aliases: vec!["gas".into()],
                usages: vec!["Accelerate".into()],
                display_name: "Pedal".into(),
                ..Default::default()
            }]
        ));
        input.set_device_usages(device, &["Driver"]);
        assert!(input.update_external_control(81, "<RustyWheelProbe>/throttle", 0.7));
        for line in include_str!("testdata/unity_player_external_layout.tsv").lines() {
            let (path, expected) = line.split_once('\t').unwrap();
            let found = resolve_path(path, device, Some(&input)).map(|hit| hit.0);
            assert_eq!(
                found,
                (expected != "null").then(|| expected.to_owned()),
                "{line}"
            );
            assert_eq!(
                read_binding(device, path, &input).map_or(0., |v| v.0.magnitude()),
                if expected == "null" { 0. } else { 0.7 },
                "{line}"
            );
        }
        let mut maps = InputMaps::default();
        maps.control_schemes = vec![scheme(
            "Wheel",
            &[(
                SchemeDevice2D::ControlPath("<Gamepad>{Driver}/{Accelerate}".into()),
                false,
                false,
            )],
        )];
        let mut player = UiPlayer2D::default();
        assert!(player.switch_matching_scheme_with_input(&maps, &[device], &input)?);
        assert_eq!(player.control_scheme.as_deref(), Some("Wheel"));
        Ok(())
    }

    #[test]
    fn layout_paths_resolve_to_the_same_controls_as_input_system() {
        for line in include_str!("testdata/unity_player_control_paths.txt").lines() {
            let mut fields = line.split(' ');
            let device = match fields.next().unwrap() {
                "Keyboard" => Keyboard,
                "Mouse" => Mouse,
                "Touchscreen" => InputDevice2D::Touchscreen,
                "Gamepad" => Gamepad(1),
                _ => unreachable!(),
            };
            let requirement = SchemeDevice2D::ControlPath(fields.next().unwrap().into());
            let expected = fields.next().unwrap().to_ascii_lowercase();
            assert_eq!(
                requirement.match_control(device, None).map(|m| m.0),
                Some(expected),
                "{line}"
            );
        }
        let mut input = Input::default();
        input.set_device_usages(Gamepad(1), &["LeftHand"]);
        for line in include_str!("testdata/unity_player_device_usage.tsv").lines() {
            let (path, expected) = line.split_once('\t').unwrap();
            let found = resolve_path(path, Gamepad(1), Some(&input)).map(|hit| hit.0);
            assert_eq!(
                found,
                (expected != "null").then(|| expected.to_lowercase()),
                "{line}"
            );
        }
        input.set_device_name(Gamepad(1), "PlayerWheel");
        input.set_device_name(Gamepad(2), "DeskPad");
        for line in include_str!("testdata/unity_player_device_names.tsv")
            .lines()
            .chain(include_str!("testdata/unity_player_nested_paths.tsv").lines())
        {
            let mut fields = line.split('\t');
            let device = match fields.next().unwrap() {
                "PlayerWheel" => Gamepad(1),
                "DeskPad" => Gamepad(2),
                _ => unreachable!(),
            };
            let path = fields.next().unwrap();
            let expected = fields.next().unwrap();
            assert_eq!(
                resolve_path(path, device, Some(&input)).map(|hit| hit.0),
                (expected != "null").then(|| expected.to_lowercase()),
                "{line}"
            );
        }
        let mut maps = InputMaps::default();
        maps.control_schemes = vec![scheme(
            "Collision",
            &[
                (
                    SchemeDevice2D::ControlPath("<Gamepad>/a".into()),
                    false,
                    false,
                ),
                (
                    SchemeDevice2D::ControlPath("<Gamepad>/{PrimaryAction}".into()),
                    false,
                    false,
                ),
            ],
        )];
        let mut player = UiPlayer2D::default();
        assert!(
            !player
                .switch_matching_control_scheme(&maps, &[Gamepad(1)])
                .unwrap()
        );
        assert!(
            player
                .switch_matching_control_scheme(&maps, &[Gamepad(1), Gamepad(2)])
                .unwrap()
        );
    }

    #[test]
    fn ranking_uses_unique_controls_layout_distance_and_declaration_order() -> Result<()> {
        use SchemeDevice2D::{ControlPath, Pointer};
        let south = ControlPath("<Gamepad>/buttonSouth".into());
        let north = ControlPath("<Gamepad>/buttonNorth".into());
        let mut maps = InputMaps::default();
        maps.control_schemes = vec![
            scheme("Empty", &[]),
            scheme("Pointer", &[(Pointer, false, false)]),
            scheme("Mouse", &[(SchemeDevice2D::Mouse, false, false)]),
            scheme("Pad", &[(SchemeDevice2D::Gamepad, false, false)]),
            scheme(
                "Buttons",
                &[(south.clone(), false, false), (north, false, false)],
            ),
            scheme(
                "Twin",
                &[
                    (south.clone(), false, false),
                    (south, false, false),
                    (SchemeDevice2D::Mouse, true, false),
                ],
            ),
        ];
        let mut player = UiPlayer2D::default();
        let mut subtype = Input::default();
        subtype.set_gamepad_layouts(1, &["RacingPad"]);
        assert_eq!(layout_score(Gamepad(1), "G*pad", Some(&subtype)), Some(1.));
        assert_eq!(
            layout_score(Gamepad(1), "Gamepad", Some(&subtype)),
            Some(1.5)
        );
        assert_eq!(
            layout_score(Gamepad(1), "RacingPad", Some(&subtype)),
            Some(2.)
        );
        subtype.set_gamepad_layouts(1, &["XInputControllerWindows", "XInputController"]);
        assert_eq!(
            resolve_path("<XInputController>/menu", Gamepad(1), Some(&subtype)),
            Some(("start".into(), 1.5))
        );
        assert_eq!(
            resolve_path("<Gamepad>/#(Left Bumper)", Gamepad(1), Some(&subtype))
                .unwrap()
                .0,
            "leftshoulder"
        );
        let mut results = Vec::new();
        for devices in [
            vec![],
            vec![Mouse],
            vec![Gamepad(1)],
            vec![Gamepad(1), Gamepad(2)],
            vec![Gamepad(1), Gamepad(2), Mouse],
        ] {
            assert!(player.switch_matching_control_scheme(&maps, &devices)?);
            results.push(player.control_scheme.clone().unwrap());
        }
        assert_eq!(
            results,
            include_str!("testdata/unity_player_scheme_scores.txt")
                .lines()
                .collect::<Vec<_>>()
        );
        maps.control_schemes.push(scheme("Пульт", &[]));
        player.switch_named_control_scheme(&maps, "ПУЛЬТ", &[Mouse])?;
        assert_eq!(player.control_scheme.as_deref(), Some("Пульт"));
        let mut input = Input::default();
        assert!(input.register_external_layout(
            17,
            &["RacingWheel", "Steering", "InputDevice"],
            &["brake", "steer"]
        ));
        maps.control_schemes = vec![
            scheme(
                "Base",
                &[(ControlPath("<Steering>/brake".into()), false, false)],
            ),
            scheme(
                "Wheel",
                &[(ControlPath("<RacingWheel>/brake".into()), false, false)],
            ),
        ];
        assert!(player.switch_matching_scheme_with_input(
            &maps,
            &[InputDevice2D::External(17)],
            &input
        )?);
        assert_eq!(player.control_scheme.as_deref(), Some("Wheel"));
        Ok(())
    }

    #[test]
    fn explicitly_paired_external_devices_contribute_only_their_own_controls() -> Result<()> {
        let mut maps = InputMaps::default();
        maps.control_schemes.push(scheme("Flight", &[]));
        let map = maps.map_id("Gameplay").unwrap();
        let action = maps.action_id("Gameplay", "MoveRight").unwrap();
        maps.binding_layout.push(MapBindingLayout2D {
            map,
            bindings: vec![BindingDescriptor2D {
                press_point: None,
                action,
                action_reference: None,
                control: BindingControl2D::Path,
                occurrence: 0,
                id: InputGuid([17; 16]),
                path: "<Throttle>/lever".into(),
                name: String::new(),
                groups: "Flight".into(),
            }],
        });
        let mut input = Input::default();
        assert!(input.update_external_control(7, "<Throttle>/lever", 0.7));
        assert!(input.update_external_control(8, "<Throttle>/lever", 0.3));
        let mut player = UiPlayer2D {
            player: 2,
            ..Default::default()
        };
        player.switch_named_control_scheme(&maps, "Flight", &[InputDevice2D::External(8)])?;
        assert_eq!(
            player.scheme_movement(&maps, "Gameplay", "", &input),
            Vec2::X * 0.3
        );
        player.switch_named_control_scheme(
            &maps,
            "Flight",
            &[InputDevice2D::External(7), InputDevice2D::External(8)],
        )?;
        assert_eq!(
            player.scheme_movement(&maps, "Gameplay", "", &input),
            Vec2::X * 0.7
        );
        input.disconnect_external_device(7);
        assert_eq!(
            player.scheme_movement(&maps, "Gameplay", "", &input),
            Vec2::X * 0.3
        );
        Ok(())
    }

    #[test]
    fn paired_devices_and_automatic_selection_match_player_input() -> Result<()> {
        let mut maps = InputMaps::default();
        maps.control_schemes = vec![
            scheme(
                "Desk",
                &[
                    (SchemeDevice2D::Keyboard, false, false),
                    (SchemeDevice2D::Mouse, true, false),
                ],
            ),
            scheme("Pad", &[(SchemeDevice2D::Gamepad, false, false)]),
        ];
        let maps: InputMaps = ron::from_str(&ron::to_string(&maps)?)?;
        let mut player = UiPlayer2D {
            input_map: "Gameplay".into(),
            ..Default::default()
        };
        let events = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
        let observations = events.clone();
        let token = player.subscribe_controls_changed(move |p| {
            observations
                .lock()
                .unwrap()
                .push((p.control_scheme.clone().unwrap(), p.paired_devices.clone()))
        });
        let mut lines = Vec::new();
        let dump = |label: &str, p: &UiPlayer2D| {
            let devices = p
                .paired_devices
                .iter()
                .map(|d| match d {
                    Keyboard => "K",
                    Mouse => "M",
                    Gamepad(1) => "P",
                    _ => "other",
                })
                .collect::<Vec<_>>()
                .join(",");
            format!(
                "{label} {} {devices} {}",
                p.control_scheme.as_deref().unwrap(),
                p.input_map
            )
        };
        player.switch_named_control_scheme(&maps, "Pad", &[Keyboard, Mouse, Keyboard])?;
        lines.push(dump("mismatch", &player));
        player.switch_named_control_scheme(&maps, "desk", &[Mouse, Gamepad(1), Keyboard])?;
        lines.push(dump("retained", &player));
        player.switch_named_control_scheme(&maps, "Pad", &[])?;
        lines.push(dump("empty", &player));
        assert!(
            player
                .switch_named_control_scheme(&maps, "absent", &[Keyboard])
                .is_err()
        );
        lines.push("unknown ArgumentException".into());
        assert!(player.switch_matching_control_scheme(&maps, &[Gamepad(1)])?);
        lines.push("autoPad True".into());
        lines.push(dump("selected", &player));
        assert!(!player.switch_matching_control_scheme(&maps, &[])?);
        lines.push("autoNone False".into());
        lines.push(dump("unchanged", &player));
        assert_eq!(
            lines,
            include_str!("testdata/unity_player_scheme.txt")
                .lines()
                .collect::<Vec<_>>()
        );
        player.switch_named_control_scheme(&maps, "Pad", &[Gamepad(1), Gamepad(1)])?;
        assert_eq!(
            *events.lock().unwrap(),
            vec![
                ("Pad".into(), vec![Keyboard, Mouse]),
                ("Desk".into(), vec![Keyboard, Mouse, Gamepad(1)]),
                ("Pad".into(), vec![]),
                ("Pad".into(), vec![Gamepad(1)])
            ]
        );
        assert!(player.unsubscribe_controls_changed(token));
        player.switch_named_control_scheme(&maps, "Desk", &[Keyboard])?;
        assert_eq!(events.lock().unwrap().len(), 4);
        Ok(())
    }

    #[test]
    fn switching_scheme_changes_motion_without_switching_the_action_map() -> Result<()> {
        use crate::components::{Rigidbody2D, Velocity};
        let mut maps = InputMaps::default();
        maps.control_schemes.push(scheme("Desk", &[]));
        maps.capture_binding_order();
        let action = maps.action_id("Gameplay", "MoveRight").unwrap();
        for desc in &mut maps.binding_layout[0].bindings {
            if desc.action == action {
                desc.groups = "Pad".into();
            }
        }
        let mut input = Input::default();
        input.set_virtual(&[KeyCode::KeyD]);
        let mut world = hecs::World::new();
        let entity = world.spawn((
            UiPlayer2D::default(),
            Rigidbody2D::default(),
            Velocity(Vec2::ZERO),
        ));
        let apply = |world: &mut hecs::World| {
            crate::canvas::apply_player_input_maps(world, &maps, &input);
            world.get::<&Velocity>(entity).unwrap().0
        };
        assert_eq!(apply(&mut world), Vec2::X * 5.);
        world
            .get::<&mut UiPlayer2D>(entity)?
            .switch_named_control_scheme(&maps, "Desk", &[Keyboard])?;
        assert_eq!(apply(&mut world), Vec2::ZERO);
        maps.control_schemes[0].binding_group = "Pad".into();
        crate::canvas::apply_player_input_maps(&mut world, &maps, &input);
        assert_eq!(world.get::<&Velocity>(entity)?.0, Vec2::X * 5.);
        world
            .get::<&mut UiPlayer2D>(entity)?
            .switch_named_control_scheme(&maps, "Desk", &[Mouse])?;
        crate::canvas::apply_player_input_maps(&mut world, &maps, &input);
        assert_eq!(world.get::<&Velocity>(entity)?.0, Vec2::ZERO);
        Ok(())
    }
}
