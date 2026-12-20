mod typed_controls;
pub use typed_controls::{CustomActionValue2D,TypedAction2D};
use crate::{
    assets::valid_asset_path,
    input::{GamepadControl, GamepadState, Input},
    KeyCode,
};
use anyhow::{ensure, Context, Result};
use serde::{de::DeserializeOwned, Deserialize, Serialize};
use std::{
    collections::BTreeMap,
    io::Write,
    path::{Path, PathBuf},
};

pub(crate) mod interaction_chain;
pub use interaction_chain::InteractionStep2D;
pub(crate) mod timed;
pub use timed::{ActionInteraction2D, InteractionKind2D};
pub(crate) mod multi_tap;
pub use multi_tap::{InteractionProgress2D, MultiTap2D};
mod control_schemes;
mod processors;
pub use processors::InputProcessor2D;
pub(crate) mod shortcuts;
pub use shortcuts::ShortcutMode2D;
pub(crate) mod modifiers;
pub use modifiers::ModifierComposite2D;
mod axis_composite;
pub use axis_composite::{AxisComposite2D,AxisPriority2D};
mod direction_composites;
pub use direction_composites::{DirectionComposite2D,DirectionMode2D};
pub(crate) use control_schemes::{BindingSample, ActionControlId};
pub use control_schemes::*;
mod input_ids;
mod binding_lookup;
pub use binding_lookup::*;
pub use input_ids::*;

pub(crate) trait ProjectAsset: Default + DeserializeOwned + Serialize {
    const FILE_NAME: &'static str;
    fn validate(&self) -> Result<()>;
}

pub(crate) fn load<T: ProjectAsset>(root: &Path) -> Result<T> {
    load_at(&root.join(T::FILE_NAME))
}

pub(crate) fn load_at<T: ProjectAsset>(path: &Path) -> Result<T> {
    let text = match std::fs::read_to_string(path) {
        Ok(text) => text,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(T::default()),
        Err(error) => return Err(error).with_context(|| format!("Reading {}", path.display())),
    };
    let asset: T = ron::from_str(&text).with_context(|| format!("Reading {}", path.display()))?;
    asset
        .validate()
        .with_context(|| format!("Validating {}", path.display()))?;
    Ok(asset)
}

pub(crate) fn save<T: ProjectAsset>(root: &Path, asset: &T) -> Result<()> {
    save_at(&root.join(T::FILE_NAME), asset)
}

pub(crate) fn save_at<T: ProjectAsset>(path: &Path, asset: &T) -> Result<()> {
    asset.validate()?;
    let directory = path
        .parent()
        .filter(|parent| !parent.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
    let mut temp = tempfile::NamedTempFile::new_in(directory)?;
    write!(
        temp,
        "{}",
        ron::ser::to_string_pretty(asset, Default::default())?
    )?;
    temp.as_file().sync_all()?;
    temp.persist(path)?;
    Ok(())
}

fn has_name(value: &str) -> bool {
    !value.is_empty() && value.trim() == value && !value.chars().any(char::is_control)
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct InputActions(pub BTreeMap<String, Vec<KeyCode>>);

impl Default for InputActions {
    fn default() -> Self {
        use KeyCode::*;
        Self(BTreeMap::from([
            ("MoveLeft".into(), vec![KeyA, ArrowLeft]),
            ("MoveRight".into(), vec![KeyD, ArrowRight]),
            ("MoveUp".into(), vec![KeyW, ArrowUp]),
            ("MoveDown".into(), vec![KeyS, ArrowDown]),
            ("ResetPlayer".into(), vec![KeyR]),
        ]))
    }
}

impl ProjectAsset for InputActions {
    const FILE_NAME: &'static str = "input_actions.rfinput";
    fn validate(&self) -> Result<()> {
        for (action, keys) in &self.0 {
            ensure!(has_name(action), "Invalid input action name");
            ensure!(
                !keys.contains(&KeyCode::Escape),
                "Escape is reserved by the editor"
            );
        }
        Ok(())
    }
}

impl InputActions {
    pub fn load(root: &Path) -> Result<Self> {
        Ok(InputMaps::load(root)?.active_actions().clone())
    }

    pub fn pressed(&self, action: &str, input: &Input) -> bool {
        self.0
            .get(action)
            .is_some_and(|keys| keys.iter().any(|&key| input.pressed(key)))
    }

    pub fn down(&self, action: &str, input: &Input) -> bool {
        self.0
            .get(action)
            .is_some_and(|keys| keys.iter().any(|&key| input.down(key)))
    }

    pub fn released(&self, action: &str, input: &Input) -> bool {
        self.0.get(action).is_some_and(|keys| {
            !keys.iter().any(|&key| input.down(key)) && keys.iter().any(|&key| input.released(key))
        })
    }

    pub fn axis(&self, negative: &str, positive: &str, input: &Input) -> f32 {
        i32::from(self.down(positive, input)) as f32 - i32::from(self.down(negative, input)) as f32
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum ActionKind2D {
    #[default]
    Value,
    Button,
    PassThrough,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ActionBehavior2D {
    pub action: InputGuid,
    pub kind: ActionKind2D,
    #[serde(default)]
    pub initial_state_check: bool,
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct ButtonThresholds2D {
    pub press_point: f32,
    pub release_ratio: f32,
}
impl Default for ButtonThresholds2D {
    fn default() -> Self { Self { press_point: 0.5, release_ratio: 0.75 } }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct InputMaps {
    #[serde(default)]
    pub shortcut_mode: ShortcutMode2D,
    #[serde(default, skip_serializing_if="BTreeMap::is_empty")]
    pub action_priorities: BTreeMap<InputGuid, u32>,
    #[serde(default,skip_serializing_if="Vec::is_empty")]
    pub axis_composites:Vec<AxisComposite2D>,
    #[serde(default, skip_serializing_if="Vec::is_empty")]
    pub modifier_composites: Vec<ModifierComposite2D>,
    #[serde(default,skip_serializing_if="BTreeMap::is_empty")]
    pub processors:BTreeMap<InputGuid,Vec<InputProcessor2D>>,
    #[serde(default,skip_serializing_if="Vec::is_empty")]
    pub direction_composites:Vec<DirectionComposite2D>,
    #[serde(default, skip_serializing_if="Vec::is_empty")]
    pub action_behaviors: Vec<ActionBehavior2D>,
    #[serde(default)]
    pub button_thresholds: ButtonThresholds2D,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub multi_taps: Vec<MultiTap2D>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub interactions: BTreeMap<InputGuid, ActionInteraction2D>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub interaction_chains: BTreeMap<InputGuid, Vec<InteractionStep2D>>,
    /// Action declaration order for synchronous callbacks. Old assets retain map key order.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub action_order: Vec<InputGuid>,
    #[serde(default, skip_serializing_if="Vec::is_empty")]
    pub control_schemes: Vec<ControlScheme2D>,
    #[serde(default, skip_serializing_if="Vec::is_empty")]
    pub binding_layout: Vec<MapBindingLayout2D>,
    #[serde(default,skip_serializing_if="InputIds2D::is_empty")]
    pub ids: InputIds2D,
    pub active: String,
    pub maps: BTreeMap<String, InputActions>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub gamepads: BTreeMap<String, BTreeMap<String, Vec<GamepadControl>>>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct PlayerSettings {
    pub title: String,
    pub width: u32,
    pub height: u32,
    pub resizable: bool,
    pub fullscreen: bool,
}

impl Default for PlayerSettings {
    fn default() -> Self {
        Self {
            title: "RustyFur2D".into(),
            width: 1280,
            height: 800,
            resizable: true,
            fullscreen: false,
        }
    }
}

impl ProjectAsset for PlayerSettings {
    const FILE_NAME: &'static str = "player.rfplayer";
    fn validate(&self) -> Result<()> {
        ensure!(
            has_name(&self.title)
                && (320..=7680).contains(&self.width)
                && (240..=4320).contains(&self.height),
            "Invalid Player window settings"
        );
        Ok(())
    }
}

impl PlayerSettings {
    pub fn load(root: &Path) -> Result<Self> {
        load(root)
    }
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct BuildProfile {
    pub target: String,
    pub release: bool,
    pub assets: Vec<String>,
    pub player: PlayerSettings,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct BuildProfiles {
    pub active: String,
    pub profiles: BTreeMap<String, BuildProfile>,
}

impl Default for BuildProfiles {
    fn default() -> Self {
        Self {
            active: "Development".into(),
            profiles: BTreeMap::from([("Development".into(), BuildProfile::default())]),
        }
    }
}

impl ProjectAsset for BuildProfiles {
    const FILE_NAME: &'static str = "build_profiles.rfbuild";
    fn validate(&self) -> Result<()> {
        ensure!(
            self.profiles.contains_key(&self.active),
            "The active build profile is missing"
        );
        for (name, profile) in &self.profiles {
            ensure!(has_name(name), "Invalid build profile name");
            ensure!(
                profile.target.len() <= 96
                    && profile
                        .target
                        .bytes()
                        .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'_' | b'-'))
                    && !profile.target.starts_with('-'),
                "Invalid Rust target triple"
            );
            ensure!(
                profile.assets.iter().all(|asset| valid_asset_path(asset)),
                "Invalid build asset path"
            );
            profile.player.validate()?;
        }
        Ok(())
    }
}

impl Default for InputMaps {
    fn default() -> Self {
        Self {
            active: "Gameplay".into(),
            processors:Default::default(),
            axis_composites:Vec::new(),
            modifier_composites: Vec::new(),
            shortcut_mode: ShortcutMode2D::Independent,
            action_priorities: BTreeMap::new(),
            direction_composites:Vec::new(),
            action_behaviors: Vec::new(),
            button_thresholds: Default::default(),
            multi_taps: Vec::new(),
            interactions: BTreeMap::new(),
            interaction_chains: BTreeMap::new(),
            action_order: Vec::new(),
            control_schemes: Vec::new(),
            binding_layout: Vec::new(),
            ids:Default::default(),
            maps: BTreeMap::from([("Gameplay".into(), InputActions::default())]),
            gamepads: BTreeMap::new(),
        }
    }
}

impl ProjectAsset for InputMaps {
    const FILE_NAME: &'static str = "input_maps.rfinput";

    fn validate(&self) -> Result<()> {
        ensure!(
            self.maps.contains_key(&self.active),
            "The active input map is missing"
        );
        ensure!(self.button_thresholds.press_point.is_finite() && self.button_thresholds.press_point > 0.
            && (0.0..=1.0).contains(&self.button_thresholds.release_ratio), "Invalid button thresholds");
        let mut behaviors = std::collections::BTreeSet::new();
        for behavior in &self.action_behaviors {
            ensure!(self.find_action_guid(None, behavior.action).is_some() && behaviors.insert(behavior.action), "Invalid or duplicate action behavior");
        }
        let mut configured = std::collections::BTreeSet::new();
        for &id in self.action_priorities.keys() {
            ensure!(self.find_action_guid(None, id).is_some(), "Invalid priority action");
        }
        for (&id, settings) in &self.interactions {
            ensure!(self.find_action_guid(None, id).is_some() && configured.insert(id) && settings.valid(), "Invalid action interaction");
        }
        for tap in &self.multi_taps {
            ensure!(self.find_action_guid(None, tap.action).is_some() && configured.insert(tap.action), "Invalid multi-tap action ID");
            ensure!(tap.valid(), "Invalid multi-tap settings");
        }
        for (&id, chain) in &self.interaction_chains {
            ensure!(self.find_action_guid(None, id).is_some() && configured.insert(id)
                && !chain.is_empty() && chain.iter().all(|step| step.valid(id)),
                "Invalid or duplicate action interaction chain");
        }
        self.validate_ids()?;
        self.validate_binding_layout()?;
        self.validate_direction_composites()?;
        self.validate_processors()?;
        self.validate_control_schemes()?;
        for (name, bindings) in &self.maps {
            ensure!(has_name(name), "Invalid input map name");
            bindings.validate()?;
        }
        for (map, bindings) in &self.gamepads {
            let actions = self
                .maps
                .get(map)
                .context("Gamepad bindings reference a missing map")?;
            ensure!(
                bindings.keys().all(|action| actions.0.contains_key(action)),
                "Gamepad bindings reference a missing action"
            );
        }
        Ok(())
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash, Serialize, Deserialize)]
pub enum BindingControl2D {
    /// An authored control path, including a device that is currently disconnected.
    Path,
    Key(KeyCode),
    Gamepad(GamepadControl),
}

#[derive(Clone, Copy, Debug, Default)]
pub struct BindingMask2D<'a> {
    pub map: Option<&'a str>,
    pub action: Option<&'a str>,
    pub control: Option<BindingControl2D>,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct BindingMatch2D<'a> {
    action_id: InputGuid,
    occurrence: usize,
    authored_id: Option<InputGuid>,
    pub map: &'a str,
    pub action: &'a str,
    pub action_index: usize,
    pub control: BindingControl2D,
}

impl InputMaps {
    /// Returns the first matching binding, with its index local to the action.
    /// In maps without authored ordering, keyboard bindings precede gamepad bindings.
    pub fn find_binding(&self, mask: BindingMask2D<'_>) -> Option<BindingMatch2D<'_>> {
        self.scan_bindings(mask.map, |candidate, _| {
            Ok(mask.map.is_none_or(|m|m == candidate.map)
                && mask.action.is_none_or(|a| a == candidate.action)
                && mask.control.is_none_or(|c| c == candidate.control))
        }).expect("Typed control matching is infallible")
    }

    pub fn load(root: &Path) -> Result<Self> {
        let mut maps: Self = match root.join(Self::FILE_NAME).try_exists()? {
            true => load(root),
            false => Ok(Self {
                maps: BTreeMap::from([("Gameplay".into(), load(root)?)]),
                ..Self::default()
            }),
        }?;
        for actions in maps.maps.values_mut() {
            actions.0.remove("TogglePerspective");
        }
        for actions in maps.gamepads.values_mut() {
            actions.remove("TogglePerspective");
        }
        for ids in maps.ids.actions.values_mut(){ids.remove("TogglePerspective");}
        Ok(maps)
    }

    pub fn switch_map(&mut self, name_or_id: &str) -> Result<()> {
        self.active = self.map_name(name_or_id)?.to_owned();
        Ok(())
    }

    /// Append an action while preserving the declaration sequence of existing actions.
    pub fn add_map_action(&mut self, map: &str, action: &str) -> Result<bool> {
        ensure!(has_name(action), "Invalid action name");
        let actions=self.maps.get(map).context("Unknown input map")?;
        if actions.0.contains_key(action) { return Ok(false); }
        let existing:Vec<_>=actions.0.keys().filter_map(|name|self.action_id(map,name)).collect();
        for id in existing {
            if !self.action_order.contains(&id) {self.action_order.push(id);}
        }
        self.maps.get_mut(map).expect("Existing map").0.insert(action.to_owned(), Vec::new());
        self.action_order.push(self.action_id(map, action).expect("New action"));
        Ok(true)
    }

    pub(crate) fn map_name(&self, name_or_id: &str) -> Result<&str> {
        self.find_map(name_or_id, false)?
            .map(|(name, _)| name)
            .with_context(|| format!("Unknown input map {name_or_id}"))
    }

    pub fn active_actions(&self) -> &InputActions {
        &self.maps[&self.active]
    }

    pub fn gamepad_action_value(&self, map: &str, action: &str, state: GamepadState) -> f32 {
        self.gamepads
            .get(if self.maps.contains_key(map) {
                map
            } else {
                &self.active
            })
            .and_then(|actions| actions.get(action))
            .into_iter()
            .flatten()
            .map(|control| control.value(state))
            .fold(0.0, f32::max)
    }
}

#[derive(Default, Serialize, Deserialize)]
pub struct LocalizationTables(pub BTreeMap<String, BTreeMap<String, String>>);

impl ProjectAsset for LocalizationTables {
    const FILE_NAME: &'static str = "localization.rflocale";
    fn validate(&self) -> Result<()> {
        for (locale, entries) in &self.0 {
            ensure!(has_name(locale), "Invalid locale name");
            ensure!(
                entries.keys().all(|key| has_name(key)),
                "Invalid translation key in {locale}"
            );
        }
        Ok(())
    }
}

impl LocalizationTables {
    pub fn load(root: &Path) -> Result<Self> {
        load(root)
    }

    pub fn text(&self, locale: &str, key: &str, fallback_locale: &str) -> Option<&str> {
        self.0
            .get(locale)
            .and_then(|entries| entries.get(key))
            .or_else(|| {
                self.0
                    .get(fallback_locale)
                    .and_then(|entries| entries.get(key))
            })
            .map(String::as_str)
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct GameLanguage {
    pub locale: String,
    pub fallback: String,
}

impl Default for GameLanguage {
    fn default() -> Self {
        Self {
            locale: "en".into(),
            fallback: "en".into(),
        }
    }
}

impl ProjectAsset for GameLanguage {
    const FILE_NAME: &'static str = "language.rflang";

    fn validate(&self) -> Result<()> {
        ensure!(
            has_name(&self.locale) && has_name(&self.fallback),
            "Invalid locale or fallback language"
        );
        Ok(())
    }
}

impl GameLanguage {
    pub fn load(root: &Path) -> Result<Self> {
        load(root)
    }
}

#[derive(Default, Serialize, Deserialize)]
pub struct AddressablesGroups(pub BTreeMap<String, BTreeMap<String, String>>);

impl ProjectAsset for AddressablesGroups {
    const FILE_NAME: &'static str = "addressables.rfaddress";
    fn validate(&self) -> Result<()> {
        for (group, entries) in &self.0 {
            ensure!(has_name(group), "Invalid address group");
            for (address, path) in entries {
                ensure!(
                    has_name(address) && valid_asset_path(path),
                    "Invalid address or asset path"
                );
            }
        }
        Ok(())
    }
}

impl AddressablesGroups {
    pub fn load(root: &Path) -> Result<Self> {
        load(root)
    }

    pub fn path(&self, root: &Path, group: &str, address: &str) -> Result<PathBuf> {
        let relative = self
            .0
            .get(group)
            .and_then(|entries| entries.get(address))
            .context("Address not found")?;
        ensure!(valid_asset_path(relative), "Invalid asset path");
        let root = root.canonicalize()?;
        let path = root.join(relative).canonicalize()?;
        ensure!(
            path.starts_with(root) && path.is_file(),
            "Address is outside Assets or unavailable"
        );
        Ok(path)
    }

    pub fn load_group_async(&self, root: &Path, name: &str) -> Result<AssetGroupLoad> {
        let entries = self.0.get(name).context("Address group not found")?.clone();
        let name = name.to_owned();
        let root = root.to_owned();
        let cancel = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
        let cancelled = cancel.clone();
        let worker = std::thread::Builder::new()
            .name("asset-group-loader".into())
            .spawn(move || {
                let snapshot = Self(BTreeMap::from([(name.clone(), entries)]));
                let mut assets = BTreeMap::new();
                for address in snapshot.0[&name].keys() {
                    ensure!(
                        !cancelled.load(std::sync::atomic::Ordering::Relaxed),
                        "Group loading cancelled"
                    );
                    let path = snapshot.path(&root, &name, address)?;
                    let bytes = std::fs::read(&path)
                        .with_context(|| format!("Reading {}", path.display()))?;
                    assets.insert(address.clone(), bytes.into());
                }
                Ok(LoadedAssetGroup { name, assets })
            })?;
        Ok(AssetGroupLoad {
            worker: Some(worker),
            cancel,
        })
    }
}

pub struct LoadedAssetGroup {
    pub name: String,
    pub assets: BTreeMap<String, std::sync::Arc<[u8]>>,
}

pub struct AssetGroupLoad {
    worker: Option<std::thread::JoinHandle<Result<LoadedAssetGroup>>>,
    cancel: std::sync::Arc<std::sync::atomic::AtomicBool>,
}

impl AssetGroupLoad {
    pub fn is_finished(&self) -> bool {
        self.worker
            .as_ref()
            .is_none_or(|worker| worker.is_finished())
    }

    /// Blocks until the group is assembled. Poll `is_finished` in frame loops.
    pub fn finish(mut self) -> Result<LoadedAssetGroup> {
        self.worker
            .take()
            .expect("Asset group load already consumed")
            .join()
            .map_err(|_| anyhow::anyhow!("Asset group loader stopped unexpectedly"))?
    }
}

impl Drop for AssetGroupLoad {
    fn drop(&mut self) {
        self.cancel
            .store(true, std::sync::atomic::Ordering::Relaxed);
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum UiElementKind {
    #[default]
    Label,
    Button,
    Toggle,
    TextInput,
    Row,
    Column,
}

impl UiElementKind {
    pub const ALL: [Self; 6] = [
        Self::Label,
        Self::Button,
        Self::Toggle,
        Self::TextInput,
        Self::Row,
        Self::Column,
    ];

    pub fn container(self) -> bool {
        matches!(self, Self::Row | Self::Column)
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::Label => "Label",
            Self::Button => "Button",
            Self::Toggle => "Toggle",
            Self::TextInput => "Text input",
            Self::Row => "Row",
            Self::Column => "Column",
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct UiElement {
    pub id: String,
    pub kind: UiElementKind,
    pub label: String,
    pub enabled: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub parent: Option<String>,
}

#[derive(Default, Serialize, Deserialize)]
#[serde(default)]
pub struct GameUiLayout {
    pub visible: bool,
    pub title: String,
    pub elements: Vec<UiElement>,
}

impl ProjectAsset for GameUiLayout {
    const FILE_NAME: &'static str = "game_ui.rfui";

    fn validate(&self) -> Result<()> {
        let mut ids = std::collections::HashSet::new();
        for element in &self.elements {
            ensure!(
                has_name(&element.id) && ids.insert(&element.id),
                "Enter a unique ID for every UI element"
            );
        }
        let by_id: BTreeMap<_, _> = self
            .elements
            .iter()
            .map(|element| (element.id.as_str(), element))
            .collect();
        for element in &self.elements {
            let mut parent = element.parent.as_deref();
            let mut seen = std::collections::HashSet::from([element.id.as_str()]);
            while let Some(id) = parent {
                ensure!(
                    seen.insert(id) && seen.len() <= 64,
                    "Invalid or too deeply nested UI hierarchy at {}",
                    element.id
                );
                let container = by_id
                    .get(id)
                    .with_context(|| format!("Missing UI parent {id}"))?;
                ensure!(
                    container.kind.container(),
                    "UI parent {id} must be a Row or Column"
                );
                parent = container.parent.as_deref();
            }
        }
        Ok(())
    }
}

impl GameUiLayout {
    pub fn load(root: &Path) -> Result<Self> {
        load(root)
    }
}

/// Check the settings files consumed by game-facing project systems.
pub fn validate_project_data(root: &Path) -> Result<()> {
    InputActions::load(root)?;
    LocalizationTables::load(root)?;
    GameLanguage::load(root)?;
    let groups = AddressablesGroups::load(root)?;
    for (group, entries) in &groups.0 {
        for address in entries.keys() {
            groups
                .path(root, group, address)
                .with_context(|| format!("Address {group}/{address}"))?;
        }
    }
    GameUiLayout::load(root)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn saved_input_maps_drop_the_retired_projection_action() -> Result<()> {
        let root = tempfile::tempdir()?;
        let mut maps = InputMaps::default();
        maps.maps
            .get_mut(&maps.active)
            .unwrap()
            .0
            .insert("TogglePerspective".into(), vec![KeyCode::F2]);
        maps.gamepads.insert(
            maps.active.clone(),
            BTreeMap::from([("TogglePerspective".into(), vec![GamepadControl::A])]),
        );
        save(root.path(), &maps)?;
        let loaded = InputMaps::load(root.path())?;
        assert!(loaded.active_actions().0.contains_key("MoveLeft"));
        assert!(!loaded.active_actions().0.contains_key("TogglePerspective"));
        assert!(!loaded.gamepads[&loaded.active].contains_key("TogglePerspective"));
        Ok(())
    }

    #[test]
    fn saved_bindings_translations_and_addresses_feed_runtime_apis() -> Result<()> {
        let root = tempfile::tempdir()?;
        let path = root.path().join("level.dat");
        std::fs::write(&path, "level")?;
        save(
            root.path(),
            &InputActions(BTreeMap::from([("MoveRight".into(), vec![KeyCode::KeyL])])),
        )?;
        let bindings = InputActions::load(root.path())?;
        let mut input = Input::default();
        input.key(KeyCode::KeyL, crate::input::ButtonState::Pressed);
        assert_eq!(bindings.axis("MoveLeft", "MoveRight", &input), 1.0);
        assert!(bindings.pressed("MoveRight", &input));

        let tables = LocalizationTables(BTreeMap::from([(
            "en".into(),
            BTreeMap::from([("title".into(), "Play".into())]),
        )]));
        save(root.path(), &tables)?;
        assert_eq!(
            LocalizationTables::load(root.path())?.text("ru", "title", "en"),
            Some("Play")
        );
        let mut addresses = AddressablesGroups(BTreeMap::from([(
            "game".into(),
            BTreeMap::from([("level".into(), "level.dat".into())]),
        )]));
        save(root.path(), &addresses)?;
        assert_eq!(
            AddressablesGroups::load(root.path())?.path(root.path(), "game", "level")?,
            path.canonicalize()?
        );
        addresses
            .0
            .get_mut("game")
            .unwrap()
            .insert("level".into(), "../level.dat".into());
        assert!(save(root.path(), &addresses).is_err());
        validate_project_data(root.path())?;
        Ok(())
    }
}
