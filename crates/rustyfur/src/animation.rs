use crate::components::{Animation, Sprite};
use anyhow::{ensure, Context, Result};
use hecs::{Entity, World};
use serde::{Deserialize, Serialize};
use std::collections::HashSet;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Playback2D {
    #[default]
    Loop,
    Once,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct AnimationEventParameters2D {
    pub integer: i32,
    pub float: f32,
    pub object_reference: Option<String>,
    pub require_receiver: bool,
}
impl Default for AnimationEventParameters2D {
    fn default() -> Self {
        Self { integer: 0, float: 0., object_reference: None, require_receiver: true }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct AnimationEvent2D {
    #[serde(default, skip_serializing_if="Option::is_none")]
    pub seconds: Option<f32>,
    #[serde(default)]
    pub parameters: AnimationEventParameters2D,
    /// Zero-based frame index within the source clip.
    pub frame: usize,
    pub name: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub payload: String,
}

impl AnimationEvent2D {
    pub fn time(&self, frame_seconds: f32) -> f64 {
        self.seconds.map_or(self.frame as f64 * f64::from(frame_seconds), f64::from)
    }
    fn valid(&self, frames: usize) -> bool {
        self.seconds.map_or(self.frame < frames && !self.name.trim().is_empty(), f32::is_finite)
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct AnimationEventOccurrence2D {
    pub clip: String,
    pub event: AnimationEvent2D,
}

mod events;
pub use events::AnimationEventReceivers2D;

const EVENT_CAPACITY: usize = 256;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct AnimationClip2D {
    /// ClearCurves removes sprite UV sampling while preserving the clip clock for events.
    #[serde(default)]
    pub sprite_curve_cleared: bool,
    #[serde(default,skip_serializing_if="Vec::is_empty")]
    pub properties: Vec<ClipPropertyCurve2D>,
    pub name: String,
    pub animation: Animation,
    #[serde(default)]
    pub playback: Playback2D,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub on_complete: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub events: Vec<AnimationEvent2D>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub bones: Vec<BoneTrack2D>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub blend: Option<BlendTree2D>,
}

pub mod legacy;
mod property;
pub use property::{AnimationBindings2D, ClipProperty2D, ClipPropertyCurve2D};
mod curve;
pub(crate) use curve::sample_curve;
pub use curve::{AnimationCurve2D, CurveInterpolation2D, CurveKey2D, CurveWrap2D};
pub type BoneKey2D = CurveKey2D;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum BoneProperty2D {
    Rotation,
    TranslationX,
    TranslationY,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct BoneTrack2D {
    pub bone: usize,
    pub property: BoneProperty2D,
    pub keys: Vec<BoneKey2D>,
}

impl BoneTrack2D {
    pub(crate) fn sample(&self, seconds: f32) -> Option<f32> {
        sample_curve(&self.keys, seconds)
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct BlendPoint2D {
    #[serde(default)]
    pub y: f32,
    pub value: f32,
    pub clip: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct BlendTree2D {
    #[serde(default)]
    pub plane: Option<BlendPlane2D>,
    pub parameter: String,
    pub points: Vec<BlendPoint2D>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct BlendPlane2D {
    pub parameter_y: String,
    pub triangles: Vec<[usize; 3]>,
}

impl BlendTree2D {
    fn position(&self, i: usize) -> glam::DVec2 {
        let p = &self.points[i];
        glam::DVec2::new(p.value.into(), p.y.into())
    }

    fn sample_plane(
        &self,
        plane: &BlendPlane2D,
        position: glam::DVec2,
    ) -> Option<([usize; 3], [f32; 3])> {
        let mut closest = None;
        let mut distance = f64::INFINITY;
        for &indices in &plane.triangles {
            let [a, b, c] = indices.map(|i| self.position(i));
            let ab = b - a;
            let ac = c - a;
            let p = position - a;
            let determinant = ab.perp_dot(ac);
            let v = p.perp_dot(ac) / determinant;
            let w = ab.perp_dot(p) / determinant;
            let u = 1.0 - v - w;
            if u >= 0.0 && v >= 0.0 && w >= 0.0 {
                return Some((indices, [u as f32, v as f32, w as f32]));
            }
            let vertices = [a, b, c];
            for (i, j) in [(0, 1), (1, 2), (2, 0)] {
                let edge = vertices[j] - vertices[i];
                let t =
                    ((position - vertices[i]).dot(edge) / edge.length_squared()).clamp(0.0, 1.0);
                let d = position.distance_squared(vertices[i] + edge * t);
                if d < distance {
                    distance = d;
                    let mut weights = [0.0; 3];
                    weights[i] = (1.0 - t) as f32;
                    weights[j] = t as f32;
                    closest = Some((indices, weights));
                }
            }
        }
        closest
    }
}

pub(crate) struct SpriteBlend {
    pub first: [f32; 4],
    pub second: [f32; 4],
    pub weight: f32,
    pub third: [f32; 4],
    pub third_weight: f32,
}

impl AnimationClip2D {
    pub fn duration(&self) -> f64 {
        if self.animation.legacy_frame_ticks.is_some() {
            return self.events.iter().map(|event| event.time(self.animation.frame_seconds))
                .reduce(f64::max).unwrap_or(1.0);
        }
        let frame = f64::from(self.animation.frame_seconds);
        let sprite_length = (!self.sprite_curve_cleared).then_some(self.animation.frames.len() as f64 * frame);
        let tail = if self.sprite_curve_cleared { 0. } else { frame };
        let keys = self.bones.iter().filter_map(|track| track.keys.last())
            .chain(self.properties.iter().filter_map(|p| p.curve.keys().last()))
            .map(|key| f64::from(key.seconds) + tail);
        let events = self.events.iter().map(|event| event.time(self.animation.frame_seconds));
        sprite_length.into_iter().chain(keys).chain(events).reduce(f64::max).unwrap_or(1.)
    }
    fn playback_duration(&self) -> f64 {
        self.duration().max(0.)
    }
    fn sample_time(&self, seconds: f64) -> f64 {
        let length = self.playback_duration();
        match self.playback {
            Playback2D::Loop if length > 0. => seconds.rem_euclid(length),
            _ => seconds.clamp(0., length),
        }
    }
    fn phase(&self, seconds: f64) -> f64 {
        let length = self.duration();
        if length > 0. { seconds / length } else { 0. }
    }
    pub(crate) fn remove_frame(&mut self, index: usize) {
        if self.animation.frames.len() <= 1 {
            return;
        }
        self.animation.frames.remove(index);
        if let Some(ticks) = &mut self.animation.legacy_frame_ticks {
            ticks.remove(index);
            if index == 0 {
                ticks[0] = 0;
            }
        }
        self.events.retain_mut(|event| {
            if event.seconds.is_some() {return true;}
            if event.frame == index {
                return false;
            }
            if event.frame > index {
                event.frame -= 1;
            }
            true
        });
    }

    pub(crate) fn swap_frames(&mut self, a: usize, b: usize) {
        self.animation.frames.swap(a, b);
        for event in &mut self.events {
            if event.seconds.is_some() {continue;}
            if event.frame == a {
                event.frame = b;
            } else if event.frame == b {
                event.frame = a;
            }
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub enum AnimatorParameterKind2D {
    Bool { default: bool },
    Trigger,
    Float { default: f32 },
    Integer { default: i32 },
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct AnimatorParameter2D {
    pub name: String,
    pub kind: AnimatorParameterKind2D,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub enum AnimatorTest2D {
    IsTrue,
    IsFalse,
    Triggered,
    Greater(f64),
    Less(f64),
    Equals(f64),
}

impl AnimatorTest2D {
    pub(crate) fn for_parameter(kind: AnimatorParameterKind2D) -> Self {
        match kind {
            AnimatorParameterKind2D::Bool { .. } => Self::IsTrue,
            AnimatorParameterKind2D::Trigger => Self::Triggered,
            AnimatorParameterKind2D::Float { default } => Self::Greater(f64::from(default)),
            AnimatorParameterKind2D::Integer { default } => Self::Greater(f64::from(default)),
        }
    }

    fn accepts(self, kind: AnimatorParameterKind2D) -> bool {
        match (self, kind) {
            (Self::IsTrue | Self::IsFalse, AnimatorParameterKind2D::Bool { .. })
            | (Self::Triggered, AnimatorParameterKind2D::Trigger) => true,
            (
                Self::Greater(value) | Self::Less(value) | Self::Equals(value),
                AnimatorParameterKind2D::Float { .. } | AnimatorParameterKind2D::Integer { .. },
            ) => value.is_finite(),
            _ => false,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct AnimatorCondition2D {
    pub parameter: String,
    pub test: AnimatorTest2D,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct AnimatorTransition2D {
    pub from: String,
    pub to: String,
    pub conditions: Vec<AnimatorCondition2D>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct StateSpeed2D {
    pub speed: f32,
    pub parameter: Option<String>,
}

impl Default for StateSpeed2D {
    fn default() -> Self {
        Self { speed: 1., parameter: None }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct AnimationLayer2D {
    #[serde(default, skip_serializing_if = "std::collections::BTreeMap::is_empty")]
    pub state_speeds: std::collections::BTreeMap<String, StateSpeed2D>,
    #[serde(default, skip_serializing_if = "std::collections::BTreeMap::is_empty")]
    pub state_tags: std::collections::BTreeMap<String, String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub transitions: Vec<AnimatorTransition2D>,
    #[serde(default)]
    pub sprite_frames: bool,
    pub name: String,
    pub clip: String,
    pub weight: f32,
    pub additive: bool,
    pub bone_mask: u8,
    /// Optional overrides for bones above index seven. An old full mask includes every bone.
    #[serde(default, skip_serializing_if="std::collections::BTreeMap::is_empty")]
    pub extended_bone_mask: std::collections::BTreeMap<u16,bool>,
}
impl AnimationLayer2D {
    pub fn includes_bone(&self,index:usize)->bool {
        if index < 8 { self.bone_mask & (1 << index) != 0 }
        else { u16::try_from(index).ok().is_some_and(|i|self.extended_bone_mask.get(&i).copied().unwrap_or(self.bone_mask==u8::MAX)) }
    }
    pub fn set_bone_included(&mut self,index:u16,included:bool) {
        if index < 8 {
            if included {self.bone_mask |= 1 << index;}else{self.bone_mask &= !(1 << index);}
        }else{self.extended_bone_mask.insert(index,included);}
    }
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Animator2D {
    #[serde(default, skip_serializing_if = "std::collections::BTreeMap::is_empty")]
    pub state_speeds: std::collections::BTreeMap<String, StateSpeed2D>,
    #[serde(default, skip_serializing_if = "std::collections::BTreeMap::is_empty")]
    pub state_tags: std::collections::BTreeMap<String, String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub layers: Vec<AnimationLayer2D>,
    pub clips: Vec<AnimationClip2D>,
    pub start_clip: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub parameters: Vec<AnimatorParameter2D>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub transitions: Vec<AnimatorTransition2D>,
}

impl Animator2D {
    pub const EXTENSION: &'static str = "rfanim";

    pub fn load_asset(path: &std::path::Path) -> Result<Self> {
        let data =
            std::fs::read_to_string(path).with_context(|| format!("Reading {}", path.display()))?;
        let controller: Self =
            ron::from_str(&data).with_context(|| format!("Parsing {}", path.display()))?;
        controller
            .validate()
            .with_context(|| format!("Validating {}", path.display()))?;
        Ok(controller)
    }
    pub fn from_clip(animation: Animation) -> Self {
        let name = "Default".to_owned();
        Self {
            clips: vec![AnimationClip2D {
                sprite_curve_cleared: false,
                properties: vec![],
                name: name.clone(),
                animation,
                playback: Playback2D::Loop,
                on_complete: None,
                events: vec![],
                bones: vec![],
                blend: None,
            }],
            layers: vec![],
            state_speeds: Default::default(),
            state_tags: Default::default(),
            start_clip: name,
            parameters: vec![],
            transitions: vec![],
        }
    }

    pub fn validate(&self) -> Result<()> {
        ensure!(!self.clips.is_empty(), "Animator needs at least one clip");
        let mut names = HashSet::new();
        for clip in &self.clips {
            ensure!(
                !clip.name.is_empty()
                    && clip.name.trim() == clip.name
                    && names.insert(clip.name.as_str()),
                "Animator clip names must be nonempty and unique"
            );
            clip.animation
                .validate_clip()
                .with_context(|| format!("Clip {}", clip.name))?;
            clip.validate_property_curves()?;
            for event in &clip.events {
                ensure!(
                    event.valid(clip.animation.frames.len()),
                    "Clip {} has an event with an invalid frame or empty name",
                    clip.name
                );
            }
            for track in &clip.bones {
                ensure!(
                    u16::try_from(track.bone).is_ok()
                        && track.keys.iter().all(|key| key.seconds.is_finite()
                            && key.seconds >= 0.0
                            && key.valid_clip_values(clip.animation.legacy_frame_ticks.is_some()))
                        && track
                            .keys
                            .windows(2)
                            .all(|pair| pair[0].seconds <= pair[1].seconds),
                    "Invalid bone animation track in {}",
                    clip.name
                );
            }
        }
        ensure!(
            names.contains(self.start_clip.as_str()),
            "The Animator start clip does not exist"
        );
        for clip in &self.clips {
            if let Some(next) = &clip.on_complete {
                ensure!(
                    names.contains(next.as_str()),
                    "Clip {} links to a missing clip",
                    clip.name
                );
            }
        }
        let mut layer_names = HashSet::new();
        for layer in &self.layers {
            ensure!(
                !layer.name.trim().is_empty()
                    && layer_names.insert(&layer.name)
                    && names.contains(layer.clip.as_str())
                    && (0.0..=1.0).contains(&layer.weight),
                "Invalid animation layer {}",
                layer.name
            );
        }
        let mut parameters = HashSet::new();
        for parameter in &self.parameters {
            if let AnimatorParameterKind2D::Float { default } = parameter.kind {
                ensure!(
                    default.is_finite(),
                    "Invalid default for {}",
                    parameter.name
                );
            }
            ensure!(
                !parameter.name.is_empty()
                    && parameter.name.trim() == parameter.name
                    && parameters.insert(parameter.name.as_str()),
                "Animator parameter names must be nonempty and unique"
            );
        }
        for speeds in std::iter::once(&self.state_speeds).chain(self.layers.iter().map(|l| &l.state_speeds)) {
            for (name, config) in speeds {
                ensure!(names.contains(name.as_str()) && config.speed.is_finite(), "Invalid state speed for {name}");
                if let Some(parameter) = &config.parameter {
                    ensure!(self.parameter_index(parameter).is_some_and(|i|
                        matches!(self.parameters[i].kind, AnimatorParameterKind2D::Float { .. })
                    ), "Unknown float speed parameter {parameter}");
                }
            }
        }
        for clip in &self.clips {
            if let Some(tree) = &clip.blend {
                ensure!(
                    self.parameter_index(&tree.parameter)
                        .is_some_and(|index| matches!(
                            self.parameters[index].kind,
                            AnimatorParameterKind2D::Float { .. }
                                | AnimatorParameterKind2D::Integer { .. }
                        ))
                        && tree.points.len() >= 2
                        && tree
                            .points
                            .iter()
                            .all(|point| point.value.is_finite()
                                && names.contains(point.clip.as_str()))
                        && tree.plane.as_ref().map_or_else(
                            || tree.points.windows(2).all(|p| p[0].value < p[1].value),
                            |plane| {
                                plane.parameter_y != tree.parameter
                                    && self.parameter_index(&plane.parameter_y).is_some_and(|i| {
                                        matches!(
                                            self.parameters[i].kind,
                                            AnimatorParameterKind2D::Float { .. }
                                                | AnimatorParameterKind2D::Integer { .. }
                                        )
                                    })
                                    && !plane.triangles.is_empty()
                                    && tree.points.iter().all(|p| p.y.is_finite())
                                    && plane.triangles.iter().all(|tri| {
                                        if tri.iter().any(|&i| i >= tree.points.len()) {
                                            return false;
                                        }
                                        let [a, b, c] = tri.map(|i| tree.position(i));
                                        (b - a).perp_dot(c - a).abs() > 1e-12
                                    })
                            }
                        ),
                    "Invalid Blend Tree for {}",
                    clip.name
                );
            }
        }
        for transition in self
            .transitions
            .iter()
            .chain(self.layers.iter().flat_map(|layer| &layer.transitions))
        {
            ensure!(
                transition.from != transition.to
                    && names.contains(transition.from.as_str())
                    && names.contains(transition.to.as_str()),
                "Animator transition must connect two existing clips"
            );
            ensure!(
                !transition.conditions.is_empty(),
                "Animator transition needs at least one condition"
            );
            for condition in &transition.conditions {
                let index = self
                    .parameter_index(&condition.parameter)
                    .with_context(|| {
                        format!("Unknown transition parameter {}", condition.parameter)
                    })?;
                ensure!(
                    condition.test.accepts(self.parameters[index].kind),
                    "Wrong condition for Animator parameter {}",
                    condition.parameter
                );
            }
        }
        Ok(())
    }

    fn speed_maps_mut(&mut self) -> impl Iterator<Item = &mut std::collections::BTreeMap<String, StateSpeed2D>> {
        std::iter::once(&mut self.state_speeds).chain(self.layers.iter_mut().map(|l| &mut l.state_speeds))
    }

    pub fn clip_index(&self, name: &str) -> Option<usize> {
        self.clips.iter().position(|clip| clip.name == name)
    }

    pub(crate) fn rename_clip(&mut self, index: usize, name: &str) -> Result<()> {
        let old = &self.clips[index].name;
        let name = name.trim();
        if old == name {
            return Ok(());
        }
        ensure!(!name.is_empty(), "Enter a clip name");
        ensure!(
            self.clip_index(name).is_none(),
            "A clip with this name already exists"
        );
        let old = std::mem::replace(&mut self.clips[index].name, name.to_owned());
        for speeds in self.speed_maps_mut() {
            if let Some(speed) = speeds.remove(&old) {
                speeds.insert(name.to_owned(), speed);
            }
        }
        for tags in std::iter::once(&mut self.state_tags).chain(self.layers.iter_mut().map(|l| &mut l.state_tags)) {
            if let Some(tag) = tags.remove(&old) {
                tags.insert(name.to_owned(), tag);
            }
        }
        for layer in &mut self.layers {
            if layer.clip == old {
                layer.clip = name.to_owned();
            }
        }
        if self.start_clip == old {
            self.start_clip = name.to_owned();
        }
        for clip in &mut self.clips {
            if clip.on_complete.as_deref() == Some(old.as_str()) {
                clip.on_complete = Some(name.to_owned());
            }
            if let Some(tree) = &mut clip.blend {
                for point in &mut tree.points {
                    if point.clip == old {
                        point.clip = name.to_owned();
                    }
                }
            }
        }
        for transition in self.transition_graphs_mut().flatten() {
            if transition.from == old {
                transition.from = name.to_owned();
            }
            if transition.to == old {
                transition.to = name.to_owned();
            }
        }
        Ok(())
    }

    pub(crate) fn remove_clip(&mut self, index: usize) {
        if self.clips.len() <= 1 {
            return;
        }
        let removed = self.clips.remove(index);
        for speeds in self.speed_maps_mut() {
            speeds.remove(&removed.name);
        }
        self.state_tags.remove(&removed.name);
        for layer in &mut self.layers {
            layer.state_tags.remove(&removed.name);
        }
        self.layers.retain(|layer| layer.clip != removed.name);
        if self.start_clip == removed.name {
            self.start_clip = self.clips[0].name.clone();
        }
        for clip in &mut self.clips {
            if clip.on_complete.as_deref() == Some(removed.name.as_str()) {
                clip.on_complete = None;
            }
            if let Some(tree) = &mut clip.blend {
                if tree.plane.is_some() && tree.points.iter().any(|p| p.clip == removed.name) {
                    clip.blend = None;
                    continue;
                }
                tree.points.retain(|point| point.clip != removed.name);
                if tree.points.len() < 2 {
                    clip.blend = None;
                }
            }
        }
        for graph in self.transition_graphs_mut() {
            graph.retain(|t| t.from != removed.name && t.to != removed.name);
        }
    }

    fn transition_graphs_mut(&mut self) -> impl Iterator<Item = &mut Vec<AnimatorTransition2D>> {
        std::iter::once(&mut self.transitions)
            .chain(self.layers.iter_mut().map(|layer| &mut layer.transitions))
    }

    pub fn parameter_index(&self, name: &str) -> Option<usize> {
        self.parameters
            .iter()
            .position(|parameter| parameter.name == name)
    }

    pub(crate) fn rename_parameter(&mut self, index: usize, name: &str) -> Result<()> {
        let name = name.trim();
        if self.parameters[index].name == name {
            return Ok(());
        }
        ensure!(
            !name.is_empty() && self.parameter_index(name).is_none(),
            "Enter a unique parameter name"
        );
        let old = std::mem::replace(&mut self.parameters[index].name, name.to_owned());
        for speed in self.speed_maps_mut().flat_map(|map| map.values_mut()) {
            if speed.parameter.as_ref() == Some(&old) {
                speed.parameter = Some(name.to_owned());
            }
        }
        for clip in &mut self.clips {
            if let Some(tree) = &mut clip.blend {
                if let Some(plane) = &mut tree.plane {
                    if plane.parameter_y == old {
                        plane.parameter_y = name.to_owned();
                    }
                }
                if tree.parameter == old {
                    tree.parameter = name.to_owned();
                }
            }
        }
        for condition in self
            .transition_graphs_mut()
            .flatten()
            .flat_map(|transition| &mut transition.conditions)
        {
            if condition.parameter == old {
                condition.parameter = name.to_owned();
            }
        }
        Ok(())
    }

    pub(crate) fn remove_parameter(&mut self, index: usize) {
        let name = self.parameters.remove(index).name;
        for speed in self.speed_maps_mut().flat_map(|map| map.values_mut()) {
            if speed.parameter.as_ref() == Some(&name) {
                speed.parameter = None;
            }
        }
        for clip in &mut self.clips {
            if clip.blend.as_ref().is_some_and(|tree| {
                tree.parameter == name || tree.plane.as_ref().is_some_and(|p| p.parameter_y == name)
            }) {
                clip.blend = None;
            }
        }
        for graph in self.transition_graphs_mut() {
            graph.retain(|transition| {
                !transition
                    .conditions
                    .iter()
                    .any(|condition| condition.parameter == name)
            });
        }
    }
}

mod player;
pub use player::{
    PlayingClip2D, StateInfo2D, StateTime2D,
    fire_animator_trigger, play_clip, rebind_animator, set_animator_bool, update_animator, update_animators,
    update_animators_with_events, AnimationPlayer2D,
};
#[cfg(test)]
#[path = "animation/tests.rs"]
mod animation_tests;

mod identifiers;
pub use identifiers::AnimatorValue2D;
