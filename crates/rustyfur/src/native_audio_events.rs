use crate::{
    audio::{AudioClip2D, AudioPlayback2D, AudioSource2D},
    input::Input,
    object_components::ObjectComponent as C,
    project_data::InputActions,
    scene::Scene,
};
use hecs::{Entity, World};
use serde::{Deserialize, Serialize};
use std::{
    collections::{BTreeMap, BTreeSet, HashMap},
    path::Path,
};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct AudioEvent2D {
    pub name: String,
    pub clip: String,
    pub volume: f32,
    pub looping: bool,
}

impl Default for AudioEvent2D {
    fn default() -> Self {
        Self {
            name: "Event".into(),
            clip: String::new(),
            volume: 1.0,
            looping: false,
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct AudioBank2D(pub Vec<AudioEvent2D>);

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct AudioEventEmitter2D {
    pub event: String,
    pub play_on_awake: bool,
    pub volume_parameter: String,
}

impl Default for AudioEventEmitter2D {
    fn default() -> Self {
        Self {
            event: String::new(),
            play_on_awake: true,
            volume_parameter: String::new(),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct AudioParameter2D {
    pub target: String,
    pub name: String,
    pub action: String,
    pub value: f32,
}

impl Default for AudioParameter2D {
    fn default() -> Self {
        Self {
            target: String::new(),
            name: "Volume".into(),
            action: String::new(),
            value: 1.0,
        }
    }
}

pub(crate) struct GlobalParameter2D(pub AudioParameter2D);
pub(crate) struct LocalParameter2D(pub AudioParameter2D);
pub(crate) struct EmitterGain {
    base: f32,
    parameter: String,
}

pub(crate) fn bind(
    scene: &Scene,
    world: &mut World,
    entities: &[Entity],
    root: &Path,
    errors: &mut BTreeSet<String>,
) {
    let mut events = HashMap::new();
    for (index, object) in scene.objects.iter().enumerate() {
        if !scene.active_in_hierarchy(index) {
            continue;
        }
        for entry in &object.components {
            if let C::StudioBankLoader(bank) = entry {
                for event in &bank.0 {
                    if !event.name.trim().is_empty() && !event.clip.is_empty() {
                        events
                            .entry(event.name.as_str())
                            .and_modify(|event| *event = None)
                            .or_insert(Some(event));
                    }
                }
            }
        }
    }
    for (index, object) in scene.objects.iter().enumerate() {
        if !scene.active_in_hierarchy(index) {
            continue;
        }
        for entry in &object.components {
            let C::StudioEventEmitter(emitter) = entry else {
                continue;
            };
            if emitter.event.is_empty() {
                continue;
            }
            let Some(event) = events.get(emitter.event.as_str()).copied().flatten() else {
                errors.insert(format!(
                    "{}: missing or ambiguous audio event '{}'",
                    object.name, emitter.event
                ));
                continue;
            };
            match AudioClip2D::from_asset_path(root, &root.join(&event.clip)) {
                Ok(clip) => {
                    let mut source = object.audio_source.clone().unwrap_or_default();
                    source.clip = Some(clip);
                    source.volume *= event.volume;
                    source.looped = event.looping;
                    source.play_on_awake = emitter.play_on_awake;
                    let volume = EmitterGain {
                        base: source.volume,
                        parameter: emitter.volume_parameter.clone(),
                    };
                    world
                        .insert(
                            entities[index],
                            (source, volume, AudioPlayback2D::new(emitter.play_on_awake)),
                        )
                        .expect("Event emitter exists");
                }
                Err(error) => {
                    errors.insert(format!("{}: {error:#}", object.name));
                }
            }
        }
    }
}

#[derive(Default)]
pub struct AudioEventParameters {
    global: HashMap<String, f32>,
    local: HashMap<(Entity, String), f32>,
    configured: BTreeMap<Entity, u8>,
}

impl AudioEventParameters {
    pub fn update(&mut self, world: &World, input: &Input, bindings: &InputActions) {
        self.configured.retain(|entity, _| world.contains(*entity));
        self.local.retain(|(entity, _), _| world.contains(*entity));
        let should_apply = |parameter: &AudioParameter2D, first: bool| {
            !parameter.name.is_empty()
                && if parameter.action.is_empty() {
                    first
                } else {
                    bindings.pressed(&parameter.action, input)
                }
        };
        for (entity, entry) in world.query::<&GlobalParameter2D>().iter() {
            let configured = self.configured.entry(entity).or_default();
            if should_apply(&entry.0, *configured & 1 == 0) {
                self.global.insert(entry.0.name.clone(), entry.0.value);
            }
            *configured |= 1;
        }
        for (entity, entry) in world.query::<&LocalParameter2D>().iter() {
            let configured = self.configured.entry(entity).or_default();
            if should_apply(&entry.0, *configured & 2 == 0) {
                let target = if entry.0.target.is_empty() {
                    Some(entity)
                } else {
                    let mut names = world.query::<(&String, &EmitterGain)>();
                    let mut matches = names
                        .iter()
                        .filter(|(_, (name, _))| **name == entry.0.target);
                    matches
                        .next()
                        .map(|(entity, _)| entity)
                        .filter(|_| matches.next().is_none())
                };
                if let Some(target) = target {
                    self.local
                        .insert((target, entry.0.name.clone()), entry.0.value);
                }
            }
            *configured |= 2;
        }
        for (entity, (emitter, source)) in
            world.query::<(&EmitterGain, &mut AudioSource2D)>().iter()
        {
            let gain = self
                .local
                .get(&(entity, emitter.parameter.clone()))
                .or_else(|| self.global.get(&emitter.parameter));
            source.volume = (gain.copied().unwrap_or(1.0) * emitter.base).clamp(0.0, 1.0);
        }
    }
}
