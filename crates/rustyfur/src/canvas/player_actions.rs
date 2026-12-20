use super::UiPlayer2D;
use crate::project_data::{
    InputGuid,
    multi_tap::{InteractionProgress2D, MultiTapState},
};
use crate::{input::Input, project_data::InputMaps};
use std::collections::BTreeMap;

/// A player-local action interaction. Time uses the unscaled input clock.
pub trait PlayerActionInteraction2D: Send + Sync {
    fn sample(&mut self, input: &Input, magnitude: f32, time: f64) -> InteractionProgress2D;
    /// Called when the map is disabled, including a switch back to the same map.
    fn reset(&mut self);
}

struct RegisteredInteraction {
    map: Option<String>,
    handler: Box<dyn PlayerActionInteraction2D>,
}

mod button_controls;
use crate::project_data::{ActionValue2D, BindingSample};
use button_controls::{DrivingControl, PressPhase};
#[derive(Default)]
struct ActionButton {
    processors:Vec<crate::project_data::InputProcessor2D>,
    controls: DrivingControl,
    down: bool,
    previous_value: ActionValue2D,
    value: ActionValue2D,
    awaiting_initial_check: bool,
    pass_through_active: bool,
    performed_frame: Option<u64>,
    pressed_frame: Option<u64>,
    released_frame: Option<u64>,
}

impl ActionButton {
    fn set_processors(&mut self, maps:&InputMaps, map:&str, name:&str, samples:&[BindingSample]){
        use crate::project_data::ActionControlId;
        self.processors.clear();
        if maps.processors.is_empty(){return;}
        let control=self.controls.driver_id().or_else(||samples.first().map(|s|s.key.0));
        if let Some(ActionControlId::Binding(id)|ActionControlId::Resolved(id,_)|ActionControlId::Composite(id))=control {
            if let Some(values)=maps.processors.get(&id){self.processors.extend_from_slice(values);}
        }
        if let Some(values)=maps.action_id(map,name).and_then(|id|maps.processors.get(&id)){
            self.processors.extend_from_slice(values);
        }
    }
    fn processed(&self,value:ActionValue2D)->ActionValue2D{
        self.processors.iter().fold(value,|x,p|p.apply(x))
    }
}
impl ActionButton {
    fn sample(&mut self, magnitude: f32, press: f32, release_ratio: f32, frame: u64) {
        if !self.down && magnitude >= press {
            self.down = true;
            self.pressed_frame = Some(frame);
        } else if self.down && magnitude <= press * release_ratio {
            self.down = false;
            self.released_frame = Some(frame);
        }
    }
}

/// Scalar action cancellation, observed while the old map is being disabled or a control is released.
#[derive(Clone, Copy, Debug)]
pub struct PlayerActionCanceled2D<'a> {
    pub map: &'a str,
    pub action: &'a str,
    pub value: f32,
}

type CancellationHandler =
    std::sync::Arc<dyn Fn(&mut UiPlayer2D, PlayerActionCanceled2D<'_>) + Send + Sync>;

/// Transient action state and subscriptions for one player.
#[derive(Default)]
pub struct PlayerActionState2D {
    current: Option<String>,
    detached: bool,
    canceling: Vec<(String, std::collections::VecDeque<String>)>,
    switched_while_inactive: bool,
    active: BTreeMap<String, Vec<String>>,
    interactions: BTreeMap<InputGuid, RegisteredInteraction>,
    buttons: BTreeMap<String, BTreeMap<String, ActionButton>>,
    pub(crate) shortcuts: BTreeMap<String, crate::project_data::shortcuts::ShortcutState>,
    pub(crate) chords: BTreeMap<String, BTreeMap<InputGuid, crate::project_data::modifiers::ChordState>>,
    chains: BTreeMap<String, BTreeMap<InputGuid, crate::project_data::interaction_chain::InteractionChain>>,
    timed: BTreeMap<String, BTreeMap<InputGuid, crate::project_data::timed::TimedState>>,
    taps: BTreeMap<String, BTreeMap<InputGuid, MultiTapState>>,
    listeners: BTreeMap<u64, CancellationHandler>,
    next_id: u64,
}

impl PlayerActionState2D {
    pub(super) fn clear_inactive_switch(&mut self) {
        self.switched_while_inactive = false;
    }
}

impl Clone for PlayerActionState2D {
    fn clone(&self) -> Self {
        Self::default()
    }
}
impl PartialEq for PlayerActionState2D {
    fn eq(&self, _: &Self) -> bool {
        true
    }
}
impl std::fmt::Debug for PlayerActionState2D {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("PlayerActionState2D")
            .field("map", &self.current)
            .field("active", &self.active)
            .finish_non_exhaustive()
    }
}
impl UiPlayer2D {
    pub(crate) fn receives_action_input(&self) -> bool {
        self.component_enabled && (self.enabled || self.action_state.switched_while_inactive)
    }
    pub(crate) fn accepts_map_input(&self, map: &str) -> bool {
        self.component_enabled
            && (self.receives_action_input()
                || (self.action_state.current.as_deref() != Some(map)
                    && self.is_action_map_enabled(map)))
    }

    pub fn set_component_enabled(&mut self, enabled: bool) {
        if enabled == self.component_enabled {
            return;
        }
        self.component_enabled = enabled;
        if enabled {
            self.activate_input();
        } else {
            self.deactivate_input();
            self.input_map.clear();
            self.action_state.current = None;
            for extra in self.action_state.active.keys().cloned().collect::<Vec<_>>() {
                self.disable_action_map(&extra);
            }
            self.action_state.shortcuts.clear();
            self.action_state.chords.clear();
            self.action_state.timed.clear();
            self.action_state.chains.clear();
            self.action_state.taps.clear();
        }
    }

    /// Install an interaction for an action ID on this player. It takes precedence
    /// over the asset interaction and survives map changes.
    pub fn set_action_interaction(
        &mut self,
        action: InputGuid,
        handler: impl PlayerActionInteraction2D + 'static,
    ) {
        self.action_state.interactions.insert(
            action,
            RegisteredInteraction {
                map: None,
                handler: Box::new(handler),
            },
        );
    }

    pub fn current_action_map<'a>(&'a self, maps: &'a InputMaps) -> Option<&'a str> {
        if !self.component_enabled || self.action_state.detached {
            return None;
        }
        Some(if self.input_map.is_empty() {
            &maps.active
        } else {
            &self.input_map
        })
    }

    /// Called synchronously with the player, originating map and action name.
    pub fn subscribe_action_canceled(
        &mut self,
        handler: impl Fn(&mut UiPlayer2D, PlayerActionCanceled2D<'_>) + Send + Sync + 'static,
    ) -> u64 {
        let id = self.action_state.next_id;
        self.action_state.next_id = id
            .checked_add(1)
            .expect("Exhausted player action subscriptions");
        self.action_state
            .listeners
            .insert(id, std::sync::Arc::new(handler));
        id
    }
    pub fn unsubscribe_action_canceled(&mut self, id: u64) -> bool {
        self.action_state.listeners.remove(&id).is_some()
    }
    pub(super) fn cancel_active_actions(&mut self) {
        if let Some(map) = self.action_state.current.clone() {
            self.disable_action_map(&map);
        }
    }

    fn disable_action_map(&mut self, map: &str) {
        self.action_state.shortcuts.remove(map);
        self.action_state.chords.remove(map);
        self.action_state.timed.remove(map);
        self.action_state.chains.remove(map);
        self.action_state.taps.remove(map);
        if let Some(buttons) = self.action_state.buttons.get_mut(map) {
            for button in buttons.values_mut() {
                button.down = false;
                button.value = button.value.zero();
                button.awaiting_initial_check = true;
                button.pass_through_active = false;
                button.controls = DrivingControl::default();
            }
        }
        for interaction in self.action_state.interactions.values_mut() {
            if interaction.map.as_deref() == Some(map) {
                interaction.handler.reset();
                interaction.map = None;
            }
        }
        if let Some(actions) = self.action_state.active.remove(map) {
            // Other actions stay in progress until their own callbacks are dispatched.
            self.action_state
                .canceling
                .push((map.to_owned(), actions.into()));
            while let Some(action) = self
                .action_state
                .canceling
                .last_mut()
                .and_then(|(_, queue)| queue.pop_front())
            {
                self.notify_canceled(map, &action);
            }
            self.action_state.canceling.pop();
        }
    }

    fn button_state(&self, map: &str, action: &str) -> Option<&ActionButton> {
        self.action_state.buttons.get(map)?.get(action)
    }
    /// Returns the typed neutral value while an already sampled action is waiting or disabled.
    pub fn read_action_value(&self, map: &str, action: &str) -> Option<ActionValue2D> {
        self.button_state(map, action).map(|button| {
            if self.is_action_in_progress(map, action) {
                button.processed(button.value.clone())
            } else {
                button.processed(button.value.zero())
            }
        })
    }

    /// The dynamic read has no value while the action is waiting or disabled.
    pub fn read_action_as_object(&self, map: &str, action: &str) -> Option<ActionValue2D> {
        self.is_action_in_progress(map, action)
            .then(|| self.button_state(map, action).map(|b| b.processed(b.value.clone())))
            .flatten()
    }

    /// Reads the requested value type while active and its neutral value otherwise.
    pub fn read_action_value_as<T>(&self, map: &str, action: &str) -> Result<T, T::Error>
    where
        T: Default + TryFrom<ActionValue2D>,
    {
        match self.read_action_as_object(map, action) {
            Some(value) => T::try_from(value),
            None => Ok(self.read_action_value(map,action).and_then(|v|T::try_from(v).ok()).unwrap_or_default()),
        }
    }
    pub fn is_action_pressed(&self, map: &str, action: &str) -> bool {
        self.button_state(map, action)
            .is_some_and(|state| state.down)
    }
    pub fn was_action_performed_this_frame(&self, map: &str, action: &str, input: &Input) -> bool {
        self.button_state(map, action)
            .is_some_and(|state| state.performed_frame == Some(input.action_frame()))
    }
    pub fn was_action_pressed_this_frame(&self, map: &str, action: &str, input: &Input) -> bool {
        self.button_state(map, action)
            .is_some_and(|state| state.pressed_frame == Some(input.action_frame()))
    }
    pub fn was_action_released_this_frame(&self, map: &str, action: &str, input: &Input) -> bool {
        self.button_state(map, action)
            .is_some_and(|state| state.released_frame == Some(input.action_frame()))
    }

    pub fn is_action_in_progress(&self, map: &str, action: &str) -> bool {
        self.action_state
            .active
            .get(map)
            .is_some_and(|names| names.iter().any(|name| name == action))
            || self
                .action_state
                .canceling
                .iter()
                .any(|(origin, queue)| origin == map && queue.iter().any(|name| name == action))
    }

    pub fn is_action_map_enabled(&self, map: &str) -> bool {
        self.action_state.active.contains_key(map)
    }

    /// Toggle an additional map without replacing the current player map.
    pub fn set_additional_action_map(&mut self, maps: &InputMaps, map: &str, enabled: bool) -> anyhow::Result<()> {
        anyhow::ensure!(self.component_enabled && maps.maps.contains_key(map), "Unavailable action map");
        anyhow::ensure!(self.current_action_map(maps) != Some(map), "Use the player map selector for the current map");
        if enabled {
            self.action_state.active.entry(map.to_owned()).or_default();
        } else {
            self.disable_action_map(map);
        }
        Ok(())
    }

    pub(super) fn select_action_map(&mut self, maps: &InputMaps, target: String) {
        let old = if self.action_state.detached {
            None
        } else if self.input_map.is_empty() {
            Some(maps.active.clone())
        } else {
            Some(self.input_map.clone())
        };
        self.input_map.clear();
        self.action_state.current = None;
        self.action_state.detached = true;
        if let Some(old) = old {
            self.disable_action_map(&old);
        }
        self.action_state.detached = false;
        self.action_state.active.entry(target.clone()).or_default();
        self.action_state.current = Some(target.clone());
        self.input_map = target;
        self.action_state.switched_while_inactive = !self.enabled;
    }

    fn notify_canceled(&mut self, map: &str, action: &str) {
        let handlers: Vec<_> = self.action_state.listeners.values().cloned().collect();
        for handler in handlers {
            handler(
                self,
                PlayerActionCanceled2D {
                    map,
                    action,
                    value: 0.,
                },
            );
        }
    }

    pub(super) fn update_action_state(&mut self, maps: &InputMaps, input: &Input, time: f64) {
        if !self.component_enabled || self.action_state.detached {
            return;
        }
        if self.receives_action_input() {
            let current = if self.input_map.is_empty() {
                maps.active.clone()
            } else {
                self.input_map.clone()
            };
            if self.action_state.current.as_ref() != Some(&current) {
                self.cancel_active_actions();
                self.action_state.current = Some(current.clone());
            }
            self.action_state.active.entry(current).or_default();
        }
        let enabled: Vec<_> = self.action_state.active.keys().cloned().collect();
        if maps.shortcut_mode != crate::project_data::ShortcutMode2D::Independent && enabled.len()>1 {
            // Rank all enabled maps before dispatch. Preview cloned chord histories
            // so that a second map cannot advance a modifier timer twice.
            let mut winners=crate::project_data::shortcuts::ShortcutState::default();
            for map in &enabled {
                let mut chords=self.action_state.chords.get(map).cloned().unwrap_or_default();
                let mut local=self.action_state.shortcuts.get(map).cloned().unwrap_or_default();
                if self.visit_input_actions(maps,map,input,&mut chords,&mut local,|_,_|{}).is_ok() {
                    winners.merge(local);
                }
            }
            for map in &enabled {
                self.action_state.shortcuts.insert(map.clone(),winners.clone());
            }
        }
        for map in enabled {
            if self.is_action_map_enabled(&map) {
                self.update_map_actions(maps, &map, input, time);
            }
        }
    }

    fn update_map_actions(&mut self, maps: &InputMaps, map: &str, input: &Input, time: f64) {
        let mut values = BTreeMap::<String, (ActionValue2D, f32, f32)>::new();
        let mut sources = BTreeMap::<String, Vec<BindingSample>>::new();
        let mut shortcuts = self.action_state.shortcuts.remove(map).unwrap_or_default();
        let mut chords = self.action_state.chords.remove(map).unwrap_or_default();
        if self
            .visit_input_actions(maps, map, input, &mut chords, &mut shortcuts, |name, sample| {
                let value = sample.value.clone();
                let press = sample.press;
                sources.entry(name.to_owned()).or_default().push(sample.clone());
                let magnitude=sample.magnitude();
                if magnitude == 0. {
                    return;
                }
                let sample = values
                    .entry(name.to_owned())
                    .or_insert((value.zero(), press,0.));
                if magnitude > sample.2 {
                    *sample = (value, press,magnitude);
                }
            })
            .is_err()
        {
            return;
        }
        if maps.shortcut_mode != crate::project_data::ShortcutMode2D::Independent {
            self.action_state.shortcuts.insert(map.to_owned(), shortcuts);
        }
        if !chords.is_empty() {
            self.action_state.chords.insert(map.to_owned(), chords);
        }
        let buttons = self.action_state.buttons.entry(map.to_owned()).or_default();
        for name in sources.keys() {
            buttons.entry(name.clone()).or_default();
        }
        let mut active: Vec<_> = values.keys().cloned().collect();
        let mut default_performed = Vec::new();
        for (name, button) in buttons.iter_mut() {
            use crate::project_data::ActionKind2D;
            let behavior = if maps.action_behaviors.is_empty() {
                None
            } else {
                maps.action_id(map, name)
                    .and_then(|id| maps.action_behaviors.iter().find(|b| b.action == id))
            };
            let kind = behavior.map_or(ActionKind2D::Value, |b| b.kind);
            let initial_check =
                kind == ActionKind2D::Value || behavior.is_some_and(|b| b.initial_state_check);
            let (value, press,magnitude) = values.get(name).cloned().unwrap_or_else(|| {
                (
                    sources
                        .get(name)
                        .and_then(|v| v.first())
                        .map_or(button.value.zero(), |s| s.value.zero()),
                    maps.button_thresholds.press_point,0.,
                )
            });
            if button.awaiting_initial_check {
                if !initial_check && value == button.previous_value {
                    active.retain(|a| a != name);
                    continue;
                }
                button.awaiting_initial_check = false;
                if initial_check {
                    button.previous_value = value.zero();
                }
            }
            let changed = value != button.previous_value
                && (value.magnitude() != 0. || button.previous_value.magnitude() != 0.);
            button.previous_value = value.clone();
            button.value = value.clone();
            if let Some(samples) = sources.get(name) {
                if samples.len() > 1
                    || samples
                        .iter()
                        .any(|sample| sample.explicit || sample.control_threshold.is_some())
                    || button.controls.is_tracking()
                {
                    let mut controls = std::mem::take(&mut button.controls);
                    let performed = controls.process(
                        samples,
                        maps.button_thresholds.release_ratio,
                        kind,
                        |sample| {
                            button.sample(
                                sample.magnitude(),
                                sample.press,
                                maps.button_thresholds.release_ratio,
                                input.action_frame(),
                            )
                        },
                    );
                    if performed {
                        default_performed.push(name.clone());
                    }
                    active.retain(|a| a != name);
                    if controls.phase != PressPhase::Waiting {
                        active.push(name.clone());
                    }
                    button.value = controls.driving_value().unwrap_or(value.zero());
                    button.controls = controls;
                    continue;
                }
            }
            button.controls = DrivingControl::default();
            let was_down = button.down;
            button.sample(
                magnitude,
                press,
                maps.button_thresholds.release_ratio,
                input.action_frame(),
            );
            let performed = match kind {
                ActionKind2D::Value => changed && magnitude != 0.,
                ActionKind2D::Button => !was_down && button.down,
                ActionKind2D::PassThrough => {
                    button.pass_through_active |= changed;
                    if magnitude == 0. && button.pass_through_active {
                        active.push(name.clone());
                    }
                    changed
                }
            };
            if performed {
                default_performed.push(name.clone());
            }
        }
        for (name,button) in buttons.iter_mut(){
            button.set_processors(maps,map,name,sources.get(name).map_or(&[],Vec::as_slice));
        }
        let mut performed = Vec::new();
        if let Some(states) = self.action_state.timed.get_mut(map) {
            states.retain(|id, _| maps.interactions.contains_key(id));
        }
        for (&id, &settings) in &maps.interactions {
            let Some(action) = maps.find_action_guid(Some(map), id) else { continue };
            if self.action_state.interactions.contains_key(&id) { continue; }
            let name = action.name;
            default_performed.retain(|item| item != name);
            active.retain(|item| item != name);
            if buttons.get(name).is_some_and(|b| b.awaiting_initial_check) { continue; }
            let state = self.action_state.timed.entry(map.to_owned()).or_default().entry(id).or_default();
            let (running, fired) = state.sample(settings, values.get(name).map_or(0., |v| v.2),
                time, maps.button_thresholds.press_point, maps.button_thresholds.release_ratio);
            if running { active.push(name.to_owned()); }
            if fired { performed.push(name); }
        }
        if let Some(states) = self.action_state.chains.get_mut(map) {
            states.retain(|id, _| maps.interaction_chains.contains_key(id));
        }
        for (&id, settings) in &maps.interaction_chains {
            let Some(action) = maps.find_action_guid(Some(map), id) else { continue };
            if self.action_state.interactions.contains_key(&id) { continue; }
            let name = action.name;
            default_performed.retain(|item| item != name);
            active.retain(|item| item != name);
            if buttons.get(name).is_some_and(|b| b.awaiting_initial_check) { continue; }
            let state = self.action_state.chains.entry(map.to_owned()).or_default().entry(id).or_default();
            let (running, fired) = state.sample(settings, values.get(name).map_or(0., |v| v.2),
                time, maps.button_thresholds.press_point, maps.button_thresholds.release_ratio);
            if running { active.push(name.to_owned()); }
            if fired { performed.push(name); }
        }
        for tap in &maps.multi_taps {
            if self.action_state.interactions.contains_key(&tap.action) {
                continue;
            }
            let Some(action) = maps.find_action_guid(Some(map), tap.action) else {
                continue;
            };
            let state = self
                .action_state
                .taps
                .entry(map.to_owned())
                .or_default()
                .entry(tap.action)
                .or_default();
            default_performed.retain(|name| name != action.name);
            let magnitude = values
                .get(action.name)
                .map_or(0., |value| value.2);
            active.retain(|name| name != action.name);
            match state.sample(tap, magnitude, time) {
                InteractionProgress2D::Started => active.push(action.name.to_owned()),
                InteractionProgress2D::Performed => performed.push(action.name),
                InteractionProgress2D::Waiting => {}
            }
        }
        for (id, interaction) in &mut self.action_state.interactions {
            let Some(action) = maps.find_action_guid(Some(map), *id) else {
                continue;
            };
            if interaction.map.as_deref() != Some(map) {
                interaction.map = Some(map.to_owned());
            }
            active.retain(|name| name != action.name);
            default_performed.retain(|name| name != action.name);
            match interaction.handler.sample(
                input,
                values
                    .get(action.name)
                    .map_or(0., |value| value.2),
                time,
            ) {
                InteractionProgress2D::Started => active.push(action.name.to_owned()),
                InteractionProgress2D::Performed => performed.push(action.name),
                InteractionProgress2D::Waiting => {}
            }
        }
        for action in default_performed
            .iter()
            .map(String::as_str)
            .chain(performed.iter().copied())
        {
            buttons
                .entry(action.to_owned())
                .or_default()
                .performed_frame = Some(input.action_frame());
        }
        // A map disables actions in declaration order, independent of binding or device order.
        if active.len() > 1 {
            active.sort_unstable();
            if !maps.action_order.is_empty() {
                active.sort_by_cached_key(|name| {
                    maps.action_id(map, name)
                        .and_then(|id| maps.action_order.iter().position(|item| *item == id))
                        .unwrap_or(usize::MAX)
                });
            }
        }
        let previous = self
            .action_state
            .active
            .get_mut(map)
            .expect("Enabled action map");
        let canceled: Vec<_> = previous
            .drain(..)
            .filter(|action| !active.contains(action) && !performed.contains(&action.as_str()))
            .collect();
        *previous = active;
        for action in canceled {
            self.notify_canceled(map, &action);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{canvas::apply_player_input_maps, project_data::InputActions};
    use std::sync::{Arc, Mutex};
    use winit::{event::ElementState, keyboard::KeyCode};

    #[test]
    fn shortcut_priority_spans_maps_and_does_not_consume_a_press_on_timeout() -> anyhow::Result<()> {
        use crate::project_data::{ActionInteraction2D,InteractionKind2D::*,ShortcutMode2D,ProjectAsset};
        for (kind,plain) in [(PressOnly,false),(PressAndRelease,false),(Hold(0.25),true),(Tap(0.4),true)] {
            let mut maps=InputMaps::default();
            maps.shortcut_mode=ShortcutMode2D::Priority;
            maps.maps.insert("Overlay".into(),InputActions(BTreeMap::from([("Use".into(),vec![KeyCode::KeyA])])));
            maps.capture_binding_order();
            let id=maps.action_id("Overlay","Use").unwrap();
            maps.action_priorities.insert(id,10);
            maps.interactions.insert(id,ActionInteraction2D{kind,press_point:None});
            maps.validate()?;
            let mut player=UiPlayer2D::default();
            let mut input=Input::default();
            player.set_additional_action_map(&maps,"Overlay",true)?;
            player.update_action_state(&maps,&input,0.);
            input.key(KeyCode::KeyA,ElementState::Pressed);
            player.update_action_state(&maps,&input,1.);
            assert_eq!(player.is_action_pressed("Gameplay","MoveLeft"),plain,"{kind:?}");
            assert!(player.is_action_pressed("Overlay","Use"));
            input.end_frame();
            player.update_action_state(&maps,&input,1.3);
            assert_eq!(player.is_action_pressed("Gameplay","MoveLeft"),plain);
            player.set_additional_action_map(&maps,"Overlay",false)?;
            assert!(!player.is_action_map_enabled("Overlay"));
            input.key(KeyCode::KeyA,ElementState::Released);
            player.update_action_state(&maps,&input,2.);
            input.key(KeyCode::KeyA,ElementState::Pressed);
            player.update_action_state(&maps,&input,3.);
            assert!(player.is_action_pressed("Gameplay","MoveLeft"));
        }
        Ok(())
    }

    #[test]
    fn keyboard_shortcuts_resolve_complexity_and_explicit_priority() -> anyhow::Result<()> {
        use crate::project_data::{ModifierComposite2D, BindingControl2D, ProjectAsset, ShortcutMode2D::*};
        use KeyCode::{KeyA, ShiftLeft};
        use ElementState::{Pressed, Released};
        for (mode, plain_rank, chord_rank, plain, chord) in [
            (Independent, 0, 0, true, true),
            (Complexity, 10, 0, false, true),
            (Priority, 10, 9, true, false),
            (Priority, 3, 5, false, true),
            (Priority, 0, 0, true, true),
        ] {
            let map = "Gameplay";
            let mut maps = InputMaps::default();
            maps.shortcut_mode = mode;
            maps.maps.get_mut(map).unwrap().0.insert("Chord".into(), vec![KeyA, ShiftLeft]);
            maps.capture_binding_order();
            let action = maps.action_id(map, "Chord").unwrap();
            let base = maps.action_id(map, "MoveLeft").unwrap();
            maps.action_priorities.insert(action, chord_rank);
            maps.action_priorities.insert(base, plain_rank);
            let id = |key| maps.binding_layout[0].bindings.iter()
                .find(|b| b.action == action && b.control == BindingControl2D::Key(key)).unwrap().id;
            maps.modifier_composites.push(ModifierComposite2D {
                id: InputGuid([98; 16]), action, modifiers: vec![vec![id(ShiftLeft)]],
                binding: vec![id(KeyA)], ordered_button: true,
            });
            maps.validate()?;
            let mut player = UiPlayer2D::default();
            let mut input = Input::default();
            for (i, (key, state, left, combo)) in [
                (ShiftLeft, Pressed, false, false), (KeyA, Pressed, plain, chord),
                (ShiftLeft, Released, plain, false), (KeyA, Released, false, false),
                (KeyA, Pressed, true, false),
            ].into_iter().enumerate() {
                input.key(key, state);
                player.update_action_state(&maps, &input, i as f64);
                assert_eq!(player.is_action_pressed(map, "MoveLeft"), left, "{mode:?} {i}");
                assert_eq!(player.is_action_pressed(map, "Chord"), combo, "{mode:?} {i}");
                input.end_frame();
            }
        }
        Ok(())
    }

    #[test]
    fn ordered_modifiers_require_a_fresh_button_press() -> anyhow::Result<()> {
        use crate::project_data::{ModifierComposite2D, BindingControl2D, ProjectAsset};
        use KeyCode::{KeyA, ShiftLeft, ControlLeft};
        use ElementState::{Pressed, Released};
        for ordered_button in [false, true] {
            for two in [false, true] {
                let (map, name) = ("Gameplay", "Chord");
                let mut maps = InputMaps::default();
                let mut keys = vec![KeyA, ShiftLeft];
                if two { keys.push(ControlLeft); }
                maps.maps.get_mut(map).unwrap().0.insert(name.into(), keys);
                maps.capture_binding_order();
                let action = maps.action_id(map, name).unwrap();
                let binding = |key| maps.binding_layout[0].bindings.iter()
                    .find(|b| b.action == action && b.control == BindingControl2D::Key(key)).unwrap().id;
                let mut modifiers = vec![vec![binding(ShiftLeft)]];
                if two { modifiers.push(vec![binding(ControlLeft)]); }
                maps.modifier_composites.push(ModifierComposite2D {
                    id: InputGuid([97; 16]), action, modifiers,
                    binding: vec![binding(KeyA)], ordered_button,
                });
                maps.validate()?;
                let maps: InputMaps = ron::from_str(&ron::to_string(&maps)?)?;
                let mut player = UiPlayer2D::default();
                let mut input = Input::default();
                for (i, (key, state, down)) in [
                    (KeyA, Pressed, false),
                    (ShiftLeft, Pressed, !two && !ordered_button),
                    (ControlLeft, Pressed, !ordered_button),
                    (KeyA, Released, false),
                    (KeyA, Pressed, true),
                    (ShiftLeft, Released, false),
                    (ShiftLeft, Pressed, !ordered_button),
                ].into_iter().enumerate() {
                    input.key(key, state);
                    player.update_action_state(&maps, &input, i as f64);
                    assert_eq!(player.is_action_pressed(map, name), down, "{ordered_button} {two} {i}");
                    assert_eq!(player.read_action_value_as::<f32>(map, name)?, f32::from(down));
                    input.end_frame();
                }
            }
        }
        Ok(())
    }

    #[test]
    fn tap_yields_to_hold_without_restarting_the_clock() -> anyhow::Result<()> {
        use crate::project_data::{ActionInteraction2D, InteractionKind2D::*, InteractionStep2D::*, MultiTap2D, ProjectAsset};
        let mut maps = InputMaps::default();
        let (map, action) = ("Gameplay", "MoveLeft");
        let id = maps.action_id(map, action).unwrap();
        let step = |kind| Timed(ActionInteraction2D {kind,press_point:None});
        maps.interaction_chains.insert(id,vec![step(Tap(0.2)),step(Hold(0.5))]);
        maps.validate()?;
        let mut maps: InputMaps = ron::from_str(&ron::to_string(&maps)?)?;
        let mut player = UiPlayer2D::default();
        let mut input = Input::default();
        player.update_action_state(&maps, &input, 0.);
        for (now,down,active,fired) in [
            (0.1,true,true,false),(0.2,false,false,true),
            (1.,true,true,false),(1.3,true,true,false),(1.5,true,true,true),
            (1.6,true,true,false),(1.8,false,false,false),
        ] {
            input.end_frame();
            input.key(KeyCode::KeyA,if down { ElementState::Pressed } else { ElementState::Released });
            player.update_action_state(&maps, &input, now);
            assert_eq!(player.is_action_in_progress(map,action),active,"{now}");
            assert_eq!(player.was_action_performed_this_frame(map,action,&input),fired,"{now}");
        }
        maps.interaction_chains.insert(id,vec![MultiTap(MultiTap2D::new(id)),step(Tap(0.2))]);
        maps.validate()?;
        for (now,down,active,fired) in [(2.,true,true,false),(2.1,false,true,false),(3.,false,false,true),
            (4.,true,true,false),(4.1,false,true,false),(4.2,true,true,false),(4.3,false,false,true)] {
            input.end_frame();
            input.key(KeyCode::KeyA,if down { ElementState::Pressed } else { ElementState::Released });
            player.update_action_state(&maps,&input,now);
            assert_eq!(player.is_action_in_progress(map,action),active,"{now}");
            assert_eq!(player.was_action_performed_this_frame(map,action,&input),fired,"{now}");
        }
        maps.interaction_chains.insert(id, vec![]);
        assert!(maps.validate().is_err());
        Ok(())
    }

    #[test]
    fn hold_timer_resets_on_disable_and_fires_once() -> anyhow::Result<()> {
        use crate::project_data::{ActionInteraction2D, InteractionKind2D, ProjectAsset};
        let mut maps = InputMaps::default();
        let (map, action) = ("Gameplay", "MoveLeft");
        let id = maps.action_id(map, action).unwrap();
        maps.interactions.insert(id, ActionInteraction2D {
            kind: InteractionKind2D::Hold(0.5), press_point: None,
        });
        maps.validate()?;
        let maps: InputMaps = ron::from_str(&ron::to_string(&maps)?)?;
        let mut player = UiPlayer2D::default();
        let mut input = Input::default();
        player.update_action_state(&maps, &input, 0.);
        input.key(KeyCode::KeyA, ElementState::Pressed);
        player.update_action_state(&maps, &input, 0.1);
        assert!(player.is_action_in_progress(map, action));
        assert!(!player.was_action_performed_this_frame(map, action, &input));
        player.cancel_active_actions();
        player.action_state.current = None;
        for (now, fired) in [(1., false), (1.25, false), (1.5, true), (2., false)] {
            input.end_frame();
            player.update_action_state(&maps, &input, now);
            assert!(player.is_action_in_progress(map, action));
            assert_eq!(player.was_action_performed_this_frame(map, action, &input), fired);
        }
        input.key(KeyCode::KeyA, ElementState::Released);
        player.update_action_state(&maps, &input, 2.25);
        assert!(!player.is_action_in_progress(map, action));
        Ok(())
    }

    #[test]
    fn processors_change_reads_without_changing_physical_button_edges()->anyhow::Result<()>{
        use crate::project_data::InputProcessor2D::*;
        let mut maps=InputMaps::default();
        let id=maps.action_id("Gameplay","MoveLeft").unwrap();
        maps.processors.insert(id,vec![Scale(0.1),Invert,Clamp{min:-0.2,max:-0.05}]);
        let maps:InputMaps=ron::from_str(&ron::to_string(&maps)?)?;
        let mut player=UiPlayer2D::default();
        let mut input=Input::default();
        player.update_action_state(&maps,&input,0.);
        assert_eq!(player.read_action_value_as::<f32>("Gameplay","MoveLeft")?,-0.05);
        assert!(player.read_action_as_object("Gameplay","MoveLeft").is_none());
        input.key(KeyCode::KeyA,ElementState::Pressed);
        player.update_action_state(&maps,&input,0.1);
        assert!(player.is_action_pressed("Gameplay","MoveLeft"));
        assert!(player.was_action_pressed_this_frame("Gameplay","MoveLeft",&input));
        assert_eq!(player.read_action_as_object("Gameplay","MoveLeft"),Some(ActionValue2D::Scalar(-0.1)));
        assert_eq!(player.read_action_value_as::<f32>("Gameplay","MoveLeft")?,-0.1);
        input.key(KeyCode::KeyA,ElementState::Released);
        player.update_action_state(&maps,&input,0.2);
        assert_eq!(player.read_action_value_as::<f32>("Gameplay","MoveLeft")?,-0.05);
        assert!(player.was_action_released_this_frame("Gameplay","MoveLeft",&input));
        Ok(())
    }
    #[test]
    fn axis_part_processing_precedes_action_and_does_not_change_raw_thresholds()->anyhow::Result<()>{
        use crate::project_data::{AxisComposite2D,AxisPriority2D,InputProcessor2D,ProjectAsset};
        let mut maps=InputMaps::default();
        maps.capture_binding_order();
        let action=maps.action_id("Gameplay","MoveLeft").unwrap();
        let ids:Vec<_>=maps.binding_layout[0].bindings.iter().filter(|b|b.action==action).map(|b|b.id).collect();
        let id=InputGuid([71;16]);
        maps.axis_composites.push(AxisComposite2D{id,action,negative:vec![ids[0]],positive:vec![ids[1]],min:-2.,max:2.,priority:AxisPriority2D::Neither});
        maps.processors.insert(action,vec![InputProcessor2D::Scale(0.1)]);
        maps.processors.insert(id,vec![InputProcessor2D::Invert]);
        maps.validate()?;
        let mut player=UiPlayer2D::default();
        let mut input=Input::default();
        input.key(KeyCode::KeyA,ElementState::Pressed);
        player.update_action_state(&maps,&input,0.);
        let first=player.read_action_value_as::<f32>("Gameplay","MoveLeft")?;
        assert_eq!(first.abs(),0.2);
        assert!(player.is_action_pressed("Gameplay","MoveLeft"));
        input.key(KeyCode::ArrowLeft,ElementState::Pressed);
        player.update_action_state(&maps,&input,0.1);
        assert!(!player.is_action_in_progress("Gameplay","MoveLeft"));
        input.key(KeyCode::KeyA,ElementState::Released);
        player.update_action_state(&maps,&input,0.2);
        assert_eq!(player.read_action_value_as::<f32>("Gameplay","MoveLeft")?,-first);
        Ok(())
    }
    #[test]
    fn switching_maps_cancels_only_the_players_live_actions() -> anyhow::Result<()> {
        let mut maps = InputMaps::default();
        maps.maps
            .insert("Menu".into(), InputActions(Default::default()));
        let mut input = Input::default();
        let mut world = hecs::World::default();
        let events = Arc::new(Mutex::new(Vec::new()));
        let mut player = UiPlayer2D::default();
        let sink = Arc::clone(&events);
        let subscription = player.subscribe_action_canceled(move |player, event| {
            assert_eq!(event.value, 0.);
            sink.lock().unwrap().push((
                player.player,
                event.map.to_owned(),
                event.action.to_owned(),
                player.input_map.clone(),
            ));
        });
        let first = world.spawn((player,));
        let other = world.spawn((UiPlayer2D::default(),));
        input.key(KeyCode::KeyA, ElementState::Pressed);
        input.key(KeyCode::ArrowLeft, ElementState::Pressed);
        apply_player_input_maps(&mut world, &maps, &input);
        {
            let mut first = world.get::<&mut UiPlayer2D>(first)?;
            assert!(first.switch_current_action_map(&maps, "Missing").is_err());
            assert!(events.lock().unwrap().is_empty());
            first.switch_current_action_map(&maps, "gameplay")?;
            first.switch_current_action_map(&maps, "Gameplay")?;
        }
        apply_player_input_maps(&mut world, &maps, &input);
        world
            .get::<&mut UiPlayer2D>(first)?
            .switch_current_action_map(&maps, "Menu")?;
        let expected = (
            1,
            "Gameplay".to_string(),
            "MoveLeft".to_string(),
            String::new(),
        );
        assert_eq!(*events.lock().unwrap(), vec![expected.clone(), expected]);
        assert!(
            world.get::<&UiPlayer2D>(other)?.action_state.active["Gameplay"]
                .iter()
                .any(|a| a == "MoveLeft")
        );
        assert!(
            world
                .get::<&mut UiPlayer2D>(first)?
                .unsubscribe_action_canceled(subscription)
        );
        Ok(())
    }
    #[test]
    fn cancellation_handler_can_switch_maps_before_the_outer_switch_finishes() -> anyhow::Result<()>
    {
        let mut maps = InputMaps::default();
        maps.maps
            .insert("Menu".into(), InputActions(Default::default()));
        let mut input = Input::default();
        input.key(KeyCode::KeyA, ElementState::Pressed);
        let mut player = UiPlayer2D::default();
        player.update_action_state(&maps, &input, 0.);
        let nested_maps = maps.clone();
        let events = Arc::new(Mutex::new(Vec::new()));
        player.subscribe_action_canceled(move |player, _| {
            assert!(player.input_map.is_empty());
            player
                .switch_current_action_map(&nested_maps, "Menu")
                .unwrap();
        });
        let sink = Arc::clone(&events);
        player.subscribe_action_canceled(move |player, event| {
            sink.lock().unwrap().push(format!(
                "{} {} {}",
                event.action, player.input_map, event.value
            ));
        });
        player.switch_current_action_map(&maps, "Gameplay")?;
        assert_eq!(player.input_map, "Gameplay");
        assert!(player.is_action_map_enabled("Menu"));
        assert_eq!(*events.lock().unwrap(), vec!["MoveLeft Menu 0"]);
        Ok(())
    }
    #[test]
    fn held_actions_cancel_in_authored_order_on_both_switches() -> anyhow::Result<()> {
        let mut maps = InputMaps::default();
        let names = ["Value", "Button", "PassThrough"];
        maps.maps.insert(
            "Gameplay".into(),
            InputActions(
                names
                    .iter()
                    .map(|name| (name.to_string(), vec![KeyCode::KeyA]))
                    .collect(),
            ),
        );
        maps.action_order = names
            .iter()
            .map(|name| maps.action_id("Gameplay", name).unwrap())
            .collect();
        let mut player = UiPlayer2D::default();
        let events = Arc::new(Mutex::new(Vec::new()));
        let sink = Arc::clone(&events);
        player.subscribe_action_canceled(move |player, event| {
            assert!(player.input_map.is_empty());
            let phases = names.map(|name| {
                format!(
                    "{}={}",
                    name,
                    if player.is_action_in_progress("Gameplay", name) {
                        "True"
                    } else {
                        "False"
                    }
                )
            });
            sink.lock()
                .unwrap()
                .push(format!("cancel {} {}", event.action, phases.join(" ")));
        });
        let mut input = Input::default();
        input.key(KeyCode::KeyA, ElementState::Pressed);
        for _ in 0..2 {
            player.update_action_state(&maps, &input, 0.);
            player.switch_current_action_map(&maps, "Gameplay")?;
        }
        let reference = include_str!("../project_data/testdata/unity_player_map_order.txt");
        assert_eq!(
            *events.lock().unwrap(),
            reference
                .lines()
                .filter(|line| line.starts_with("cancel "))
                .collect::<Vec<_>>()
        );
        Ok(())
    }
    #[test]
    fn component_disable_and_input_deactivation_have_distinct_switch_semantics()
    -> anyhow::Result<()> {
        let mut maps = InputMaps::default();
        maps.maps.insert("Menu".into(), InputActions::default());
        let mut player = UiPlayer2D::default();
        let mut input = Input::default();
        input.key(KeyCode::KeyA, ElementState::Pressed);
        player.update_action_state(&maps, &input, 0.);
        player.deactivate_input();
        assert!(!player.enabled && !player.is_action_map_enabled("Gameplay"));
        player.switch_current_action_map(&maps, "Menu")?;
        player.update_action_state(&maps, &input, 0.);
        assert!(!player.enabled && player.is_action_map_enabled("Menu"));
        assert!(
            player.action_state.active["Menu"]
                .iter()
                .any(|name| name == "MoveLeft")
        );
        player.set_component_enabled(false);
        assert!(player.switch_current_action_map(&maps, "Gameplay").is_err());
        assert!(player.input_map.is_empty() && !player.is_action_map_enabled("Menu"));
        Ok(())
    }
    #[test]
    fn switching_between_two_taps_cancels_an_action_with_zero_value() -> anyhow::Result<()> {
        let mut maps = InputMaps::default();
        maps.multi_taps.push(crate::project_data::MultiTap2D::new(
            maps.action_id("Gameplay", "MoveLeft").unwrap(),
        ));
        let mut player = UiPlayer2D::default();
        let events = Arc::new(Mutex::new(Vec::new()));
        let sink = Arc::clone(&events);
        player.subscribe_action_canceled(move |_, e| {
            sink.lock().unwrap().push((e.action.to_owned(), e.value))
        });
        let mut input = Input::default();
        for (t, state) in [(0., ElementState::Pressed), (0.1, ElementState::Released)] {
            input.key(KeyCode::KeyA, state);
            player.update_action_state(&maps, &input, t);
        }
        assert!(player.is_action_in_progress("Gameplay", "MoveLeft"));
        assert!(events.lock().unwrap().is_empty());
        player.switch_current_action_map(&maps, "Gameplay")?;
        assert_eq!(*events.lock().unwrap(), vec![("MoveLeft".into(), 0.)]);
        for (t, state) in [
            (1., ElementState::Pressed),
            (1.1, ElementState::Released),
            (1.2, ElementState::Pressed),
            (1.3, ElementState::Released),
        ] {
            input.key(KeyCode::KeyA, state);
            player.update_action_state(&maps, &input, t);
        }
        assert!(!player.is_action_in_progress("Gameplay", "MoveLeft"));
        assert_eq!(events.lock().unwrap().len(), 1);
        Ok(())
    }
    #[test]
    fn map_switch_resets_custom_interactions_even_without_actuation() -> anyhow::Result<()> {
        struct Delayed {
            resets: Arc<Mutex<usize>>,
        }
        impl PlayerActionInteraction2D for Delayed {
            fn sample(&mut self, _: &Input, _: f32, _: f64) -> InteractionProgress2D {
                InteractionProgress2D::Started
            }
            fn reset(&mut self) {
                *self.resets.lock().unwrap() += 1;
            }
        }
        let maps = InputMaps::default();
        let mut player = UiPlayer2D::default();
        let resets = Arc::new(Mutex::new(0));
        let id = maps.action_id("Gameplay", "MoveLeft").unwrap();
        player.set_action_interaction(
            id,
            Delayed {
                resets: Arc::clone(&resets),
            },
        );
        player.update_action_state(&maps, &Input::default(), 0.);
        assert!(player.is_action_in_progress("Gameplay", "MoveLeft"));
        player.switch_current_action_map(&maps, "Gameplay")?;
        assert!(!player.is_action_in_progress("Gameplay", "MoveLeft"));
        assert_eq!(*resets.lock().unwrap(), 1);
        Ok(())
    }
    #[test]
    fn window_input_can_deliver_a_complete_tap_before_the_first_game_tick() {
        let mut maps = InputMaps::default();
        let action = maps.action_id("Gameplay", "MoveLeft").unwrap();
        maps.multi_taps
            .push(crate::project_data::MultiTap2D::new(action));
        let mut world = hecs::World::default();
        let entity = world.spawn((UiPlayer2D::default(),));
        let mut input = Input::default();
        for state in [ElementState::Pressed, ElementState::Released] {
            input.key(KeyCode::KeyA, state);
            crate::canvas::sample_player_actions(&mut world, &maps, &input);
        }
        assert!(!input.down(KeyCode::KeyA));
        assert!(
            world
                .get::<&UiPlayer2D>(entity)
                .unwrap()
                .is_action_in_progress("Gameplay", "MoveLeft")
        );
    }
    #[test]
    fn typed_control_snapshots_keep_their_payload_after_release() -> anyhow::Result<()> {
        use crate::input::InputDevice2D;
        use crate::project_data::{BindingControl2D,BindingDescriptor2D,ControlScheme2D,MapBindingLayout2D,CustomActionValue2D,TypedAction2D};
        #[derive(Default,Debug,Clone,PartialEq)]
        struct Dial { index:u32, labels:Vec<String> }
        let mut maps=InputMaps::default();
        maps.control_schemes.push(ControlScheme2D{name:"Pad".into(),binding_group:"Pad".into(),requirements:vec![]});
        let action=maps.action_id("Gameplay","MoveLeft").unwrap();
        maps.binding_layout.push(MapBindingLayout2D {
            map:maps.map_id("Gameplay").unwrap(),
            bindings:vec![BindingDescriptor2D{
                action,action_reference:None,press_point:None,control:BindingControl2D::Path,
                occurrence:0,id:InputGuid([78;16]),path:"<Console>/wheel/*".into(),name:String::new(),groups:"Pad".into(),
            }],
        });
        let mut player=UiPlayer2D::default();
        player.switch_named_control_scheme(&maps,"Pad",&[InputDevice2D::External(1)])?;
        let mut input=Input::default();
        let data=Dial{index:73,labels:vec!["selected".repeat(60)]};
        assert!(input.register_external_layout(1,&["Console"],&["wheel/inactive","wheel/selection"]));
        assert!(input.update_external_typed(1,"wheel/selection",CustomActionValue2D::new(data.clone(),1.)?));
        player.update_action_state(&maps,&input,0.);
        let snapshot=player.read_action_as_object("Gameplay","MoveLeft").unwrap();
        assert_eq!(player.read_action_value_as::<TypedAction2D<Dial>>("Gameplay","MoveLeft")?.0,data);
        assert!(player.read_action_value_as::<f32>("Gameplay","MoveLeft").is_err());
        assert!(input.update_external_typed(1,"wheel/selection",CustomActionValue2D::new(Dial::default(),0.)?));
        player.update_action_state(&maps,&input,1.);
        assert!(player.read_action_as_object("Gameplay","MoveLeft").is_none());
        assert_eq!(snapshot.downcast_ref::<Dial>(),Some(&data));
        assert_eq!(player.read_action_value_as::<TypedAction2D<Dial>>("Gameplay","MoveLeft")?.0,Dial::default());
        assert!(input.update_external_typed(1,"wheel/selection",CustomActionValue2D::new(65539i32,1.)?));
        player.update_action_state(&maps,&input,2.);
        assert_eq!(player.read_action_value_as::<i32>("Gameplay","MoveLeft")?,65539);
        Ok(())
    }

    #[test]
    fn analog_button_edges_match_unity_across_changes_and_map_disable() -> anyhow::Result<()> {
        use crate::input::InputDevice2D;
        use crate::project_data::ActionKind2D::*;
        use crate::project_data::{
            BindingControl2D, BindingDescriptor2D, ControlScheme2D, MapBindingLayout2D,
        };
        for (kind, reference) in [
            (
                Button,
                include_str!("../project_data/testdata/unity_player_action_frames.tsv"),
            ),
            (
                Value,
                include_str!("../project_data/testdata/unity_player_value_frames.tsv"),
            ),
            (
                PassThrough,
                include_str!("../project_data/testdata/unity_player_passthrough_frames.tsv"),
            ),
        ] {
            let mut maps = InputMaps::default();
            maps.control_schemes.push(ControlScheme2D {
                name: "Pad".to_owned(),
                binding_group: "Pad".into(),
                requirements: Vec::new(),
            });
            let id = maps.action_id("Gameplay", "MoveLeft").unwrap();
            maps.action_behaviors
                .push(crate::project_data::ActionBehavior2D {
                    action: id,
                    kind,
                    initial_state_check: false,
                });
            maps.binding_layout.push(MapBindingLayout2D {
                map: maps.map_id("Gameplay").unwrap(),
                bindings: vec![BindingDescriptor2D {
                    action: id,
                    action_reference: None,
                    press_point: None,
                    control: BindingControl2D::Path,
                    occurrence: 0,
                    id: InputGuid([99; 16]),
                    path: "<Gamepad>/leftTrigger".into(),
                    name: String::new(),
                    groups: "Pad".into(),
                }],
            });
            let mut player = UiPlayer2D::default();
            player.switch_named_control_scheme(&maps, "Pad", &[InputDevice2D::External(1)])?;
            let mut input = Input::default();
            input.register_external_layout(1, &["Gamepad"], &["leftTrigger"]);

            for line in reference.lines() {
                let cols: Vec<_> = line.split('\t').collect();
                match cols[0] {
                    "disable" => player.deactivate_input(),
                    "enable" => player.activate_input(),
                    "next" => {
                        input.end_frame();
                        player.update_action_state(&maps, &input, 0.);
                    }
                    label => {
                        let magnitude = match label {
                            "press" | "pressAgain" => 1.,
                            "releaseSame" => 0.,
                            numeric => numeric.parse()?,
                        };
                        if label != "pressAgain" && label != "releaseSame" {
                            input.end_frame();
                        }
                        assert!(input.update_external_control(
                            1,
                            "<Gamepad>/leftTrigger",
                            magnitude
                        ));
                        player.update_action_state(&maps, &input, 0.);
                    }
                }
                let actual = [
                    player.is_action_in_progress("Gameplay", "MoveLeft"),
                    player.is_action_pressed("Gameplay", "MoveLeft"),
                    player.was_action_pressed_this_frame("Gameplay", "MoveLeft", &input),
                    player.was_action_released_this_frame("Gameplay", "MoveLeft", &input),
                    player.was_action_performed_this_frame("Gameplay", "MoveLeft", &input),
                ];
                assert_eq!(
                    actual,
                    [cols[2], cols[3], cols[4], cols[5], cols[6]].map(|v| v == "True"),
                    "{kind:?} {line}"
                );
            }
        }
        Ok(())
    }
    #[test]
    fn competing_press_bindings_match_both_unity_declaration_orders() -> anyhow::Result<()> {
        use crate::project_data::ActionKind2D::*;
        use crate::{
            input::InputDevice2D,
            project_data::{
                BindingControl2D, BindingDescriptor2D, ControlScheme2D, MapBindingLayout2D,
            },
        };
        for (kind, reverse, layout_thresholds, interaction, reference) in [
            (
                Button,
                false,
                false,
                true,
                include_str!("../project_data/testdata/unity_player_action_conflict.tsv"),
            ),
            (
                Button,
                true,
                false,
                true,
                include_str!("../project_data/testdata/unity_player_action_conflict_reverse.tsv"),
            ),
            (
                Button,
                false,
                true,
                false,
                include_str!("../project_data/testdata/unity_player_control_press.tsv"),
            ),
            (
                Button,
                false,
                false,
                true,
                include_str!("../project_data/testdata/unity_player_press_series.tsv"),
            ),
            (
                Button,
                false,
                false,
                false,
                include_str!("../project_data/testdata/unity_player_series_button.tsv"),
            ),
            (
                Value,
                false,
                false,
                false,
                include_str!("../project_data/testdata/unity_player_series_value.tsv"),
            ),
            (
                PassThrough,
                false,
                false,
                false,
                include_str!("../project_data/testdata/unity_player_series_passthrough.tsv"),
            ),
        ] {
            let mut maps = InputMaps::default();
            maps.control_schemes.push(ControlScheme2D {
                name: "Pad".into(),
                binding_group: "Pad".into(),
                requirements: vec![],
            });
            let id = maps.action_id("Gameplay", "MoveLeft").unwrap();
            maps.action_behaviors
                .push(crate::project_data::ActionBehavior2D {
                    action: id,
                    kind,
                    initial_state_check: false,
                });
            let mut bindings: Vec<_> = [("leftTrigger", 0.8), ("rightTrigger", 0.3)]
                .into_iter()
                .enumerate()
                .map(|(i, (trigger, threshold))| BindingDescriptor2D {
                    id: InputGuid([i as u8 + 30; 16]),
                    action: id,
                    action_reference: None,
                    control: BindingControl2D::Path,
                    path: format!("<Gamepad>/{trigger}"),
                    name: String::new(),
                    groups: "Pad".into(),
                    occurrence: i,
                    press_point: interaction.then_some(threshold),
                })
                .collect();
            if reverse {
                bindings.reverse();
            }
            maps.binding_layout.push(MapBindingLayout2D {
                map: maps.map_id("Gameplay").unwrap(),
                bindings,
            });
            let mut input = Input::default();
            assert!(
                input.register_external_controls(
                    1,
                    &["Gamepad"],
                    [("leftTrigger", 0.8), ("rightTrigger", 0.3)]
                        .into_iter()
                        .map(|(path, point)| crate::input::InputControlDescription2D {
                            path: path.into(),
                            layout: "Button".into(),
                            press_point: if layout_thresholds {
                                Some(point)
                            } else {
                                interaction.then_some(0.15)
                            },
                            ..Default::default()
                        })
                        .collect()
                )
            );
            let mut player = UiPlayer2D::default();
            player.switch_named_control_scheme(&maps, "Pad", &[InputDevice2D::External(1)])?;
            for line in reference.lines() {
                let cols: Vec<_> = line.split('\t').collect();
                let pair = cols[0].split_once(' ').unwrap().0.split_once(',').unwrap();
                input.end_frame();
                input.update_external_control(1, "<Gamepad>/leftTrigger", pair.0.parse()?);
                input.update_external_control(1, "<Gamepad>/rightTrigger", pair.1.parse()?);
                player.update_action_state(&maps, &input, 0.);
                let actual = [
                    player.is_action_in_progress("Gameplay", "MoveLeft"),
                    player.is_action_pressed("Gameplay", "MoveLeft"),
                    player.was_action_pressed_this_frame("Gameplay", "MoveLeft", &input),
                    player.was_action_released_this_frame("Gameplay", "MoveLeft", &input),
                    player.was_action_performed_this_frame("Gameplay", "MoveLeft", &input),
                ];
                assert_eq!(
                    actual,
                    [cols[2], cols[3], cols[4], cols[5], cols[6]].map(|v| v == "True"),
                    "reverse={reverse} layout_thresholds={layout_thresholds} {kind:?} {line}"
                );
            }
        }
        Ok(())
    }
    #[test]
    fn vector_control_preserves_direction_and_uses_length_for_button_thresholds()
    -> anyhow::Result<()> {
        use crate::{
            input::InputDevice2D,
            project_data::{
                ActionBehavior2D, ActionKind2D::*, BindingControl2D, BindingDescriptor2D,
                ControlScheme2D, MapBindingLayout2D,
            },
        };
        use winit::event::{DeviceId, WindowEvent};
        for (kind, reference) in [
            (
                Button,
                include_str!("../project_data/testdata/unity_player_vector_button.tsv"),
            ),
            (
                Value,
                include_str!("../project_data/testdata/unity_player_vector_value.tsv"),
            ),
            (
                PassThrough,
                include_str!("../project_data/testdata/unity_player_vector_passthrough.tsv"),
            ),
        ] {
            let mut maps = InputMaps::default();
            let action = maps.action_id("Gameplay", "MoveLeft").unwrap();
            maps.action_behaviors.push(ActionBehavior2D {
                action,
                kind,
                initial_state_check: false,
            });
            maps.control_schemes.push(ControlScheme2D {
                name: "Pointer".into(),
                binding_group: "Pointer".into(),
                requirements: vec![],
            });
            maps.binding_layout.push(MapBindingLayout2D {
                map: maps.map_id("Gameplay").unwrap(),
                bindings: vec![BindingDescriptor2D {
                    id: InputGuid([12; 16]),
                    action,
                    action_reference: None,
                    control: BindingControl2D::Path,
                    path: "<Mouse>/position".into(),
                    name: String::new(),
                    groups: "Pointer".into(),
                    occurrence: 0,
                    press_point: None,
                }],
            });
            let mut input = Input::default();
            let mut player = UiPlayer2D::default();
            player.switch_named_control_scheme(&maps, "Pointer", &[InputDevice2D::Mouse])?;
            for line in reference.lines() {
                let cols: Vec<_> = line.split('\t').collect();
                input.end_frame();
                input.pointer_event(
                    &WindowEvent::CursorMoved {
                        device_id: DeviceId::dummy(),
                        position: winit::dpi::PhysicalPosition::new(
                            cols[0].parse()?,
                            cols[1].parse()?,
                        ),
                    },
                    false,
                );
                player.update_action_state(&maps, &input, 0.);
                let value =
                    ActionValue2D::Vector(glam::Vec2::new(cols[6].parse()?, cols[7].parse()?));
                assert_eq!(
                    player.read_action_value("Gameplay", "MoveLeft"),
                    Some(value.clone()),
                    "{kind:?} {line}"
                );
                assert_eq!(
                    player.read_action_as_object("Gameplay", "MoveLeft"),
                    (cols[8] == "Vector2").then_some(value.clone())
                );
                assert_eq!(
                    ActionValue2D::Vector(
                        player.read_action_value_as::<glam::Vec2>("Gameplay", "MoveLeft")?
                    ),
                    value
                );
                let scalar = player.read_action_value_as::<f32>("Gameplay", "MoveLeft");
                if cols[9] == "type-error" {
                    assert!(scalar.is_err());
                } else {
                    assert_eq!(scalar?, cols[9].parse::<f32>()?);
                }
                let actual = [
                    player.is_action_in_progress("Gameplay", "MoveLeft"),
                    player.is_action_pressed("Gameplay", "MoveLeft"),
                    player.was_action_performed_this_frame("Gameplay", "MoveLeft", &input),
                ];
                assert_eq!(
                    actual,
                    [cols[3], cols[4], cols[5]].map(|v| v == "True"),
                    "{kind:?} {line}"
                );
            }
        }
        Ok(())
    }

    #[test]
    fn directional_bindings_drive_player_from_unity_vectors() -> anyhow::Result<()> {
        use crate::components::{Rigidbody2D, Velocity};
        use crate::input::InputDevice2D;
        use crate::project_data::{
            BindingControl2D, BindingDescriptor2D, ControlScheme2D, DirectionComposite2D,
            DirectionMode2D::*, MapBindingLayout2D, ProjectAsset,
        };
        use glam::Vec2;
        let paths = ["leftTrigger", "rightTrigger", "buttonNorth", "buttonSouth"];
        for (mode, reference) in [
            (
                DigitalNormalized,
                include_str!("../project_data/testdata/unity_direction_composite_normalized.tsv"),
            ),
            (
                Digital,
                include_str!("../project_data/testdata/unity_direction_composite_digital.tsv"),
            ),
            (
                Analog,
                include_str!("../project_data/testdata/unity_direction_composite_analog.tsv"),
            ),
        ] {
            let mut maps = InputMaps::default();
            maps.add_map_action("Gameplay", "Move")?;
            let action = maps.action_id("Gameplay", "Move").unwrap();
            maps.control_schemes.push(ControlScheme2D {
                name: "Pad".into(),
                binding_group: "Pad".into(),
                requirements: vec![],
            });
            let ids = [1, 2, 3, 4].map(|n| InputGuid([n; 16]));
            maps.binding_layout.push(MapBindingLayout2D {
                map: maps.map_id("Gameplay").unwrap(),
                bindings: paths
                    .iter()
                    .enumerate()
                    .map(|(i, path)| BindingDescriptor2D {
                        id: ids[i],
                        action,
                        action_reference: None,
                        control: BindingControl2D::Path,
                        path: format!("<Gamepad>/{path}"),
                        name: String::new(),
                        groups: "Pad".into(),
                        occurrence: i,
                        press_point: None,
                    })
                    .collect(),
            });
            maps.direction_composites.push(DirectionComposite2D {
                id: InputGuid([5; 16]),
                action,
                mode,
                left: vec![ids[0]],
                right: vec![ids[1]],
                up: vec![ids[2]],
                down: vec![ids[3]],
            });
            let maps: InputMaps = ron::from_str(&ron::to_string(&maps)?)?;
            maps.validate()?;
            let mut input = Input::default();
            assert!(input.register_external_layout(1, &["Gamepad"], &paths));
            let mut player = UiPlayer2D::default();
            player.switch_named_control_scheme(&maps, "Pad", &[InputDevice2D::External(1)])?;
            let speed = player.speed;
            let mut world = hecs::World::new();
            let entity = world.spawn((player, Rigidbody2D::default(), Velocity(Vec2::ZERO)));
            for (frame, line) in reference.lines().enumerate() {
                let cols: Vec<_> = line.split('\t').collect();
                let flags = cols[2].parse::<u8>()?;
                let values = [
                    cols[0].parse()?,
                    cols[1].parse()?,
                    f32::from(flags & 1 != 0),
                    f32::from(flags & 2 != 0),
                ];
                input.end_frame();
                for (path, value) in paths.into_iter().zip(values) {
                    input.update_external_control(1, &format!("<Gamepad>/{path}"), value);
                }
                crate::canvas::apply_player_input_maps_at(
                    &mut world,
                    &maps,
                    &input,
                    frame as f64 / 60.,
                );
                let player = world.get::<&UiPlayer2D>(entity)?;
                let expected = Vec2::new(cols[3].parse()?, cols[4].parse()?);
                let actual = player.read_action_value_as::<Vec2>("Gameplay", "Move")?;
                assert!(
                    actual.abs_diff_eq(expected, 1e-6),
                    "{mode:?} {line}: {actual:?}"
                );
                assert_eq!(
                    player.is_action_pressed("Gameplay", "Move"),
                    cols[5] == "True",
                    "{mode:?} {line}"
                );
                assert!(
                    world
                        .get::<&Velocity>(entity)?
                        .0
                        .abs_diff_eq(expected.clamp_length_max(1.) * speed, 1e-4),
                    "{mode:?} {line}"
                );
            }
        }
        Ok(())
    }
}
