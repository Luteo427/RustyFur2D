use crate::{
    animation::{fire_animator_trigger, play_clip},
    audio::play_audio_source,
    components::{Transform, Velocity},
    input::Input,
    project_data::InputActions,
};
use glam::Vec2;
use hecs::{Entity, World};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct VariableTable2D(pub BTreeMap<String, f32>);
pub struct ObjectVariables2D(pub VariableTable2D);
pub struct SharedVariables2D(pub VariableTable2D);

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum ScriptTrigger {
    #[default]
    Start,
    Update,
    Action,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum ScriptAction {
    SetVariable {
        name: String,
        value: f32,
        shared: bool,
    },
    AddVariable {
        name: String,
        value: f32,
        shared: bool,
    },
    Move {
        units_per_second: Vec2,
    },
    Velocity(Vec2),
    PlayClip(String),
    AnimatorTrigger(String),
    PlayAudio,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ScriptRule {
    pub trigger: ScriptTrigger,
    pub input: String,
    pub action: ScriptAction,
}

impl Default for ScriptRule {
    fn default() -> Self {
        Self {
            trigger: ScriptTrigger::Start,
            input: String::new(),
            action: ScriptAction::SetVariable {
                name: "score".into(),
                value: 0.0,
                shared: false,
            },
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct ScriptMachine2D(pub Vec<ScriptRule>);

#[derive(Default)]
pub(crate) struct ScriptStarted(bool);

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct State2D {
    pub name: String,
    pub clip: String,
    pub watch: String,
    pub threshold: f32,
    pub next: String,
    pub shared: bool,
}

impl Default for State2D {
    fn default() -> Self {
        Self {
            name: "Start".into(),
            clip: String::new(),
            watch: String::new(),
            threshold: 1.0,
            next: String::new(),
            shared: false,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct StateMachine2D {
    pub initial: String,
    pub states: Vec<State2D>,
}

impl Default for StateMachine2D {
    fn default() -> Self {
        Self {
            initial: "Start".into(),
            states: vec![State2D::default()],
        }
    }
}

#[derive(Default)]
pub struct StateMachineRuntime {
    current: String,
}

impl StateMachineRuntime {
    pub fn current(&self) -> &str {
        &self.current
    }
}

pub(crate) fn valid_table(table: &VariableTable2D) -> bool {
    table
        .0
        .iter()
        .all(|(name, value)| !name.trim().is_empty() && value.is_finite())
}

pub(crate) fn valid_rules(script: &ScriptMachine2D) -> bool {
    script.0.iter().all(|rule| match &rule.action {
        ScriptAction::SetVariable { name, value, .. }
        | ScriptAction::AddVariable { name, value, .. } => {
            !name.trim().is_empty() && value.is_finite()
        }
        ScriptAction::Move { units_per_second } | ScriptAction::Velocity(units_per_second) => {
            units_per_second.is_finite()
        }
        _ => true,
    })
}

pub(crate) fn valid_states(machine: &StateMachine2D) -> bool {
    let mut names = std::collections::HashSet::new();
    machine.states.iter().all(|state| {
        !state.name.is_empty() && names.insert(&state.name) && state.threshold.is_finite()
    })
}

fn variables(
    world: &World,
    entity: Entity,
    shared: bool,
    global: Option<Entity>,
    name: &str,
) -> Option<f32> {
    if shared {
        world
            .get::<&SharedVariables2D>(global?)
            .ok()?
            .0
             .0
            .get(name)
            .copied()
    } else {
        world
            .get::<&ObjectVariables2D>(entity)
            .ok()?
            .0
             .0
            .get(name)
            .copied()
    }
}

pub fn update_scripts(world: &World, input: &Input, bindings: &InputActions, dt: f32) {
    let global = world
        .query::<&SharedVariables2D>()
        .iter()
        .map(|(entity, _)| entity)
        .min();
    for (entity, (script, started)) in world
        .query::<(&ScriptMachine2D, &mut ScriptStarted)>()
        .iter()
    {
        for rule in script.0.iter().filter(|rule| match rule.trigger {
            ScriptTrigger::Start => !started.0,
            ScriptTrigger::Update => true,
            ScriptTrigger::Action => bindings.pressed(&rule.input, input),
        }) {
            apply(world, entity, global, &rule.action, dt);
        }
        started.0 = true;
    }
    for (entity, (machine, runtime)) in world
        .query::<(&StateMachine2D, &mut StateMachineRuntime)>()
        .iter()
    {
        if runtime.current.is_empty() {
            if let Some(initial) = machine
                .states
                .iter()
                .find(|state| state.name == machine.initial)
                .or_else(|| machine.states.first())
            {
                enter(world, entity, runtime, initial);
            }
        }
        if let Some(state) = machine
            .states
            .iter()
            .find(|state| state.name == runtime.current)
        {
            if !state.watch.is_empty()
                && state.next != state.name
                && variables(world, entity, state.shared, global, &state.watch)
                    .is_some_and(|value| value >= state.threshold)
            {
                if let Some(next) = machine.states.iter().find(|next| next.name == state.next) {
                    enter(world, entity, runtime, next);
                }
            }
        }
    }
}

fn enter(world: &World, entity: Entity, runtime: &mut StateMachineRuntime, state: &State2D) {
    runtime.current.clone_from(&state.name);
    if !state.clip.is_empty() {
        let _ = play_clip(world, entity, &state.clip, true);
    }
}

fn apply(world: &World, entity: Entity, global: Option<Entity>, action: &ScriptAction, dt: f32) {
    match action {
        ScriptAction::SetVariable {
            name,
            value,
            shared,
        }
        | ScriptAction::AddVariable {
            name,
            value,
            shared,
        } => {
            let base = if matches!(action, ScriptAction::AddVariable { .. }) {
                variables(world, entity, *shared, global, name).unwrap_or(0.0)
            } else {
                0.0
            };
            let result = base + value;
            if !result.is_finite() {
                return;
            }
            if *shared {
                if let Some(entity) = global {
                    if let Ok(mut table) = world.get::<&mut SharedVariables2D>(entity) {
                        table.0 .0.insert(name.clone(), result);
                    }
                }
            } else if let Ok(mut table) = world.get::<&mut ObjectVariables2D>(entity) {
                table.0 .0.insert(name.clone(), result);
            }
        }
        ScriptAction::Move { units_per_second } => {
            if let Ok(mut transform) = world.get::<&mut Transform>(entity) {
                transform.position += (*units_per_second * dt).extend(0.0);
            }
        }
        ScriptAction::Velocity(speed) => {
            if let Ok(mut velocity) = world.get::<&mut Velocity>(entity) {
                velocity.0 = *speed;
            }
        }
        ScriptAction::PlayClip(clip) => {
            let _ = play_clip(world, entity, clip, true);
        }
        ScriptAction::AnimatorTrigger(trigger) => {
            let _ = fire_animator_trigger(world, entity, trigger);
        }
        ScriptAction::PlayAudio => {
            let _ = play_audio_source(world, entity);
        }
    }
}
