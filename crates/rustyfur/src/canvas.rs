use glam::Vec2;
use serde::{Deserialize, Serialize};

/// Dirty notifications are synchronous. Rebuild notifications follow the
/// layout and graphics passes for the current canvas session.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CanvasUpdate2D {
    LayoutDirty,
    VerticesDirty,
    MaterialDirty,
    MeasureHorizontal,
    PlaceHorizontal,
    MeasureVertical,
    PlaceVertical,
    Geometry,
    Material,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct RectTransform2D {
    pub anchor: Vec2,
    /// Optional opposite corner of a stretched anchor rectangle in parent coordinates.
    pub anchor_max: Option<Vec2>,
    pub pivot: Vec2,
    pub offset: Vec2,
    pub size: Vec2,
}

impl Default for RectTransform2D {
    fn default() -> Self {
        Self {
            anchor: Vec2::ZERO,
            anchor_max: None,
            pivot: Vec2::ZERO,
            offset: Vec2::new(12.0, 12.0),
            size: Vec2::new(180.0, 32.0),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct CanvasGroup2D {
    pub opacity: f32,
    pub interactable: bool,
}

impl Default for CanvasGroup2D {
    fn default() -> Self {
        Self {
            opacity: 1.0,
            interactable: true,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct CanvasScaler2D {
    pub reference_size: Vec2,
}

impl Default for CanvasScaler2D {
    fn default() -> Self {
        Self {
            reference_size: Vec2::new(1280.0, 720.0),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct UiVisibility {
    pub enabled: bool,
}

impl Default for UiVisibility {
    fn default() -> Self {
        Self { enabled: true }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Canvas2D {
    pub reference_pixels_per_unit: f32,
    pub enabled: bool,
    pub world_space: bool,
    pub world_size: Vec2,
}

impl Default for Canvas2D {
    fn default() -> Self {
        Self {
            reference_pixels_per_unit: 100.,
            enabled: true,
            world_space: false,
            world_size: Vec2::new(8.0, 4.5),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct CanvasImage2D {
    pub mode: CanvasImageMode,
    /// Left, right, bottom and top edges in original sprite pixels.
    pub borders: [f32; 4],
    pub pixels_per_unit: f32,
    pub path: String,
    pub tint: [f32; 4],
    pub uv: [f32; 4],
}

impl Default for CanvasImage2D {
    fn default() -> Self {
        Self {
            mode: CanvasImageMode::Simple,
            borders: [0.; 4],
            pixels_per_unit: 100.,
            path: String::new(),
            tint: [1.0; 4],
            uv: [0.0, 0.0, 1.0, 1.0],
        }
    }
}

mod image_layout;
pub use image_layout::CanvasImageMode;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct CanvasText2D {
    pub text: String,
    pub font_size: f32,
    pub color: [f32; 4],
}

impl Default for CanvasText2D {
    fn default() -> Self {
        Self {
            text: "Text".into(),
            font_size: 19.0,
            color: [1.0; 4],
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct UiControl2D {
    pub label: String,
    pub event_id: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct UiRange2D {
    pub label: String,
    pub event_id: String,
    pub min: f32,
    pub max: f32,
    pub initial: f32,
}

impl Default for UiRange2D {
    fn default() -> Self {
        Self {
            label: String::new(),
            event_id: String::new(),
            min: 0.0,
            max: 1.0,
            initial: 0.5,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct UiDropdown2D {
    pub options: Vec<String>,
    #[serde(skip_serializing_if = "std::collections::BTreeMap::is_empty")]
    pub images: std::collections::BTreeMap<usize, CanvasImage2D>,
    pub event_id: String,
}

impl Default for UiDropdown2D {
    fn default() -> Self {
        Self {
            images: Default::default(),
            options: vec!["Option 1".into(), "Option 2".into()],
            event_id: String::new(),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct UiLayout2D {
    pub spacing: f32,
    pub columns: u16,
    #[serde(skip_serializing_if="Option::is_none")]
    pub cell_size: Option<Vec2>,
    pub padding_start: Vec2,
    pub padding_end: Vec2,
}

impl Default for UiLayout2D {
    fn default() -> Self {
        Self {
            spacing: 6.0,
            columns: 2,
            cell_size: None,
            padding_start: Vec2::ZERO,
            padding_end: Vec2::ZERO,
        }
    }
}

mod layout;
pub use layout::{UiLayoutElement2D, UiLayoutSource2D, UiLayoutMeasurement2D};

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct UiAspect2D {
    pub ratio: f32,
}

impl Default for UiAspect2D {
    fn default() -> Self {
        Self { ratio: 1.0 }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct UiShadow2D {
    pub offset: Vec2,
    pub color: [f32; 4],
}

impl Default for UiShadow2D {
    fn default() -> Self {
        Self {
            offset: Vec2::splat(2.0),
            color: [0.0, 0.0, 0.0, 0.85],
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct UiMask2D {
    pub padding: f32,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct UiScroll2D {
    pub horizontal: bool,
    pub vertical: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct UiDocument2D {
    pub layout: String,
}

impl Default for UiDocument2D {
    fn default() -> Self {
        Self {
            layout: "game_ui.rfui".into(),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct UiInputPolicy {
    pub pointer: bool,
    pub keyboard: bool,
}

impl Default for UiInputPolicy {
    fn default() -> Self {
        Self {
            pointer: true,
            keyboard: true,
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct UiEventRoute {
    pub event: String,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct UiActionModule {
    pub submit: String,
    pub cancel: String,
}

mod player_actions;
pub use player_actions::{PlayerActionCanceled2D, PlayerActionInteraction2D, PlayerActionState2D};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct UiPlayer2D {
    #[serde(skip)]
    pub action_state: PlayerActionState2D,
    pub component_enabled: bool,
    #[serde(skip)]
    pub controls_changed: crate::project_data::PlayerControlListeners2D,
    #[serde(skip_serializing_if="Option::is_none")]
    pub control_scheme: Option<String>,
    #[serde(skip_serializing_if="Vec::is_empty")]
    pub paired_devices: Vec<crate::input::InputDevice2D>,
    pub player: u8,
    pub gamepad: u8,
    pub action_prefix: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub input_map: String,
    pub speed: f32,
    pub enabled: bool,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum PlayerDevice2D {
    Keyboard,
    Gamepad(u8),
}

impl UiPlayer2D {
    pub fn activate_input(&mut self) { self.enabled = true; }
    pub fn deactivate_input(&mut self) {
        self.cancel_active_actions();
        self.action_state.clear_inactive_switch();
        self.enabled = false;
    }

    /// Selects this player's map without changing the project's active map or paired device.
    pub fn switch_current_action_map(
        &mut self,
        maps: &crate::project_data::InputMaps,
        name_or_id: &str,
    ) -> anyhow::Result<()> {
        anyhow::ensure!(self.component_enabled, "Player input component is disabled");
        let target = maps.map_name(name_or_id)?.to_owned();
        self.select_action_map(maps,target);
        Ok(())
    }

    /// Select a named scheme for one device, or a legacy map in a project without that scheme.
    pub fn switch_control_scheme(
        &mut self,
        maps: &crate::project_data::InputMaps,
        map: &str,
        device: PlayerDevice2D,
    ) -> anyhow::Result<()> {
        if maps.control_scheme(map).is_some() {
            let device = match device {
                PlayerDevice2D::Keyboard => crate::input::InputDevice2D::Keyboard,
                PlayerDevice2D::Gamepad(slot) => crate::input::InputDevice2D::Gamepad(slot),
            };
            return self.switch_named_control_scheme(maps, map, &[device]);
        }
        anyhow::ensure!(maps.maps.contains_key(map), "Unknown input map");
        let gamepad = match device {
            PlayerDevice2D::Keyboard => 0,
            PlayerDevice2D::Gamepad(slot @ 1..=4) => slot,
            PlayerDevice2D::Gamepad(_) => anyhow::bail!("Gamepad slot outside 1..=4"),
        };
        self.input_map = map.to_owned();
        self.gamepad = gamepad;
        self.control_scheme = None;
        self.paired_devices.clear();
        Ok(())
    }
}

impl Default for UiPlayer2D {
    fn default() -> Self {
        Self {
            component_enabled: true,
            action_state: Default::default(),
            controls_changed: Default::default(),
            control_scheme: None,
            paired_devices: Vec::new(),
            player: 1,
            gamepad: 0,
            action_prefix: String::new(),
            input_map: String::new(),
            speed: 5.0,
            enabled: true,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct PlayerLimit2D {
    pub maximum: u8,
}

impl Default for PlayerLimit2D {
    fn default() -> Self {
        Self { maximum: 4 }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct OnScreenButton2D {
    pub label: String,
    pub key: crate::KeyCode,
}

impl Default for OnScreenButton2D {
    fn default() -> Self {
        Self {
            label: "Action".into(),
            key: crate::KeyCode::Space,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct OnScreenStick2D {
    pub up: crate::KeyCode,
    pub down: crate::KeyCode,
    pub left: crate::KeyCode,
    pub right: crate::KeyCode,
    pub dead_zone: f32,
}

impl Default for OnScreenStick2D {
    fn default() -> Self {
        use crate::KeyCode::*;
        Self {
            up: KeyW,
            down: KeyS,
            left: KeyA,
            right: KeyD,
            dead_zone: 0.2,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct VirtualMouse2D {
    pub speed: f32,
    pub click: crate::KeyCode,
}

impl Default for VirtualMouse2D {
    fn default() -> Self {
        Self {
            speed: 400.0,
            click: crate::KeyCode::Enter,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct UiPlayerSlot {
    pub player: u8,
}

impl Default for UiPlayerSlot {
    fn default() -> Self {
        Self { player: 1 }
    }
}

impl Default for UiScroll2D {
    fn default() -> Self {
        Self {
            horizontal: false,
            vertical: true,
        }
    }
}

pub(crate) fn size_valid(size: Vec2) -> bool {
    size.is_finite()
        && (0.1..=16384.0).contains(&size.min_element())
        && size.max_element() <= 16384.0
}

pub(crate) fn rgba_valid(color: [f32; 4]) -> bool {
    color
        .into_iter()
        .all(|channel| (0.0..=1.0).contains(&channel))
}

pub fn apply_player_input(
    world: &mut hecs::World,
    bindings: &crate::project_data::InputActions,
    input: &crate::input::Input,
) {
    apply_player_bindings(world, bindings, None, input);
}

pub fn apply_player_input_maps(
    world: &mut hecs::World,
    maps: &crate::project_data::InputMaps,
    input: &crate::input::Input,
) {
    apply_player_input_maps_at(world, maps, input, player_input_time());
}

fn player_input_time() -> f64 {
    static START: std::sync::OnceLock<std::time::Instant> = std::sync::OnceLock::new();
    START.get_or_init(std::time::Instant::now).elapsed().as_secs_f64()
}

/// Deliver one input change before the next game tick, including short press/release sequences.
pub fn sample_player_actions(world: &mut hecs::World, maps: &crate::project_data::InputMaps, input: &crate::input::Input) {
    sample_player_actions_at(world, maps, input, player_input_time());
}

pub(crate) fn sample_player_actions_at(world: &mut hecs::World, maps: &crate::project_data::InputMaps, input: &crate::input::Input, time: f64) {
    for (_, player) in world.query_mut::<&mut UiPlayer2D>().without::<&crate::network::RemoteAuthority2D>() {
        player.update_action_state(maps, input, time);
    }
}

/// Sample player actions at the given monotonic, unscaled input time in seconds.
pub fn apply_player_input_maps_at(
    world: &mut hecs::World,
    maps: &crate::project_data::InputMaps,
    input: &crate::input::Input,
    time: f64,
) {
    sample_player_actions_at(world, maps, input, time);
    apply_player_bindings(world, maps.active_actions(), Some(maps), input);
}

pub(crate) fn apply_player_bindings(
    world: &mut hecs::World,
    bindings: &crate::project_data::InputActions,
    maps: Option<&crate::project_data::InputMaps>,
    input: &crate::input::Input,
) {
    let maximum = world
        .query::<&PlayerLimit2D>()
        .iter()
        .map(|(_, config)| config.maximum)
        .min()
        .unwrap_or(8);
    for (_, (config, body, velocity)) in world
        .query_mut::<(
            &UiPlayer2D,
            &crate::components::Rigidbody2D,
            &mut crate::components::Velocity,
        )>()
        .without::<&crate::network::RemoteAuthority2D>()
    {
        if body.body_type == crate::components::BodyType2D::Static {
            continue;
        }
        if config.receives_action_input() && config.player <= maximum {
            let explicit_map = maps.and_then(|maps| maps.maps.get_key_value(&config.input_map));
            let bindings = explicit_map.map_or(bindings, |(_, actions)| actions);
            let prefix =
                if config.control_scheme.is_none() && explicit_map.is_none() && config.action_prefix.is_empty() && config.player > 1 {
                    format!("P{}", config.player)
                } else {
                    config.action_prefix.clone()
                };
            let axis = |negative, positive| {
                bindings.axis(
                    &format!("{prefix}{negative}"),
                    &format!("{prefix}{positive}"),
                    input,
                )
            };
            let movement = maps.and_then(|maps| {
                let map = explicit_map.map_or(maps.active.as_str(), |(name, _)| name.as_str());
                match config.read_action_value(map, &format!("{prefix}Move")) {
                    Some(crate::project_data::ActionValue2D::Vector(v)) => Some(v.clamp_length_max(1.0)),
                    _ => None,
                }
            });
            let direction = if let Some(vector) = movement {
                vector
            } else if config.control_scheme.is_some() {
                maps.map_or(Vec2::ZERO, |maps| {
                    let map=explicit_map.map_or(maps.active.as_str(), |(name,_)| name.as_str());
                    config.scheme_movement(maps,map,&prefix,input)
                })
            } else if config.gamepad == 0 {
                Vec2::new(axis("MoveLeft", "MoveRight"), axis("MoveDown", "MoveUp"))
                    .normalize_or_zero()
            } else {
                input.gamepad(config.gamepad).map_or(Vec2::ZERO, |state| {
                    let Some(maps) = maps else {
                        return state.movement();
                    };
                    let map = explicit_map.map_or(maps.active.as_str(), |(name, _)| name.as_str());
                    let names = ["MoveLeft", "MoveRight", "MoveDown", "MoveUp"]
                        .map(|action| format!("{prefix}{action}"));
                    if !maps.gamepads.get(map).is_some_and(|actions| {
                        names.iter().any(|name| {
                            actions
                                .get(name)
                                .is_some_and(|controls| !controls.is_empty())
                        })
                    }) {
                        return state.movement();
                    }
                    let [left, right, down, up] =
                        names.map(|name| maps.gamepad_action_value(map, &name, state));
                    Vec2::new(right - left, up - down).clamp_length_max(1.0)
                })
            };
            velocity.0 = direction * config.speed;
        } else {
            velocity.0 = Vec2::ZERO;
        }
    }
}

mod text;
mod text_mesh;
pub use text_mesh::{CanvasTextMesh2D, CanvasFontMetrics2D, CanvasGlyphMetrics2D};
pub mod projection;
mod bounds;
pub use bounds::{RectBoundsNode2D, calculate_relative_rect_transform_bounds};

mod dropdown;
