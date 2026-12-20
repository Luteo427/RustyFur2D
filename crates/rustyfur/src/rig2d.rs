mod blend_shapes;
mod topology;
mod external;
mod attributes;
pub use attributes::*;
pub use external::*;
pub use topology::*;
pub use blend_shapes::gpu::{BlendBufferLayout2D, BlendShapeBuffer2D, SpriteBlendShapeBuffer2D, BlendVertex2D};
use crate::{
    assets::valid_asset_path,
    components::{Sprite, Transform},
    object_components::ObjectComponent as C,
    project_data::ProjectAsset,
};
use anyhow::{Context, Result};
pub use blend_shapes::{edit_blend_shapes, BlendFrame2D, BlendShapes2D, SpriteBlendDelta2D, StoredBlendFrame2D};
use glam::{Affine2, Vec2};
use serde::{Deserialize, Serialize};

pub(crate) const GRID: usize = 4;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Bone {
    pub name: String,
    pub parent: Option<usize>,
    pub rest: Vec2,
    pub translation: Vec2,
    pub rotation: f32,
}

#[derive(Clone, Copy, Serialize, Deserialize)]
pub(crate) struct Weight {
    pub(crate) first: usize,
    pub(crate) second: usize,
    pub(crate) blend: f32,
}

#[derive(Clone, Serialize, Deserialize)]
pub(crate) struct Rig {
    #[serde(default, skip_serializing_if = "BlendShapes2D::is_empty")]
    blend_shapes: BlendShapes2D,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) mesh: Option<SkinMesh2D>,
    #[serde(default, skip_serializing_if="Vec::is_empty")]
    pub(crate) inverse_bind: Vec<Affine2>,
    pub(crate) bones: Vec<Bone>,
    pub(crate) weights: Vec<Weight>,
}

impl Default for Rig {
    fn default() -> Self {
        Self {
            mesh: None,
            inverse_bind: Vec::new(),
            blend_shapes: BlendShapes2D::default(),
            bones: vec![Bone {
                name: "Root".into(),
                parent: None,
                rest: Vec2::splat(0.5),
                translation: Vec2::ZERO,
                rotation: 0.0,
            }],
            weights: vec![
                Weight {
                    first: 0,
                    second: 0,
                    blend: 0.0
                };
                GRID * GRID
            ],
        }
    }
}

impl ProjectAsset for Rig {
    const FILE_NAME: &'static str = "sprite_rig.rfrig";
    fn validate(&self) -> Result<()> {
        anyhow::ensure!(
            (1..=usize::from(u16::MAX)+1).contains(&self.bones.len()) && self.weights.len() == GRID * GRID,
            "Invalid rig size"
        );
        anyhow::ensure!(self.inverse_bind.is_empty() || self.inverse_bind.len() == self.bones.len() && self.inverse_bind.iter().all(|m| m.is_finite()), "Invalid inverse bind matrices");
        if let Some(mesh) = &self.mesh {
            mesh.validate(self.bones.len())?;
        }
        self.blend_shapes.validate_vertex_count(self.vertex_count())?;
        self.blend_shapes.validate()?;
        for (index, bone) in self.bones.iter().enumerate() {
            anyhow::ensure!(
                bone.parent.is_none_or(|parent| parent < index)
                    && bone.rest.is_finite()
                    && bone.translation.is_finite()
                    && bone.rotation.is_finite(),
                "Invalid bone transform"
            );
        }
        for weight in &self.weights {
            anyhow::ensure!(
                weight.first < self.bones.len()
                    && weight.second < self.bones.len()
                    && (0.0..=1.0).contains(&weight.blend),
                "Invalid vertex weight"
            );
        }
        Ok(())
    }
}

impl Rig {
    pub(crate) fn transforms(&self) -> Vec<Affine2> {
        let mut transforms = Vec::with_capacity(self.bones.len());
        for bone in &self.bones {
            let local = Affine2::from_translation(bone.rest + bone.translation)
                * Affine2::from_angle(bone.rotation.to_radians())
                * Affine2::from_translation(-bone.rest);
            let inherited = bone
                .parent
                .map_or(Affine2::IDENTITY, |parent| transforms[parent]);
            transforms.push(inherited * local);
        }
        transforms
    }

    pub(crate) fn blend_depth(&self, index: usize) -> f32 {
        self.mesh.as_ref().and_then(|m|m.depth.get(index)).copied().unwrap_or_default() + self.blend_shapes.attribute_delta(index, |e| e.position).z
    }

    pub(crate) fn vertex(&self, index: usize, transforms: &[Affine2]) -> Vec2 {
        let delta = self.blend_shapes.delta(index);
        if let Some(mesh) = &self.mesh {
            let v = &mesh.vertices[index];
            return v.blend(|bone| transforms[bone].transform_point2(v.position + delta));
        }
        let rest = uv(index) + delta;
        let weight = self.weights[index];
        transforms[weight.first].transform_point2(rest).lerp(
            transforms[weight.second].transform_point2(rest),
            weight.blend,
        )
    }
}

pub(crate) fn uv(index: usize) -> Vec2 {
    Vec2::new((index % GRID) as f32, (index / GRID) as f32) / (GRID - 1) as f32
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct SkinAsset2D {
    pub asset: String,
}

impl Default for SkinAsset2D {
    fn default() -> Self {
        Self {
            asset: "sprite_rig.rfrig".into(),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct IkConfig2D {
    pub target: String,
    pub root: usize,
    pub tip: usize,
    pub iterations: u8,
    pub flip: bool,
}

impl Default for IkConfig2D {
    fn default() -> Self {
        Self {
            target: String::new(),
            root: 0,
            tip: 2,
            iterations: 12,
            flip: false,
        }
    }
}

#[derive(Clone)]
pub(crate) struct SkinnedSprite2D {
    base: Rig,
    pub pose: Rig,
    animated: Option<Rig>,
    rules: Vec<(Algorithm, IkConfig2D)>,
}

impl SkinnedSprite2D {
    pub(crate) fn apply_layer(
        &mut self,
        tracks: &[crate::animation::BoneTrack2D],
        time: f32,
        weight: f32,
        layer: &crate::animation::AnimationLayer2D,
    ) {
        use crate::animation::BoneProperty2D::*;
        if weight == 0.0 {
            return;
        }
        let animation = self.animated.get_or_insert_with(|| self.base.clone());
        for track in tracks {
            let Some(bone) = animation.bones.get_mut(track.bone) else {
                continue;
            };
            if !layer.includes_bone(track.bone) {
                continue;
            }
            let Some(sample) = track.sample(time) else {
                continue;
            };
            let rest = &self.base.bones[track.bone];
            let (channel, base) = match track.property {
                Rotation => (&mut bone.rotation, rest.rotation),
                TranslationX => (&mut bone.translation.x, rest.translation.x),
                TranslationY => (&mut bone.translation.y, rest.translation.y),
            };
            let delta = sample - if layer.additive { base } else { *channel };
            let delta = if track.property == Rotation {
                (delta + 180.0).rem_euclid(360.0) - 180.0
            } else {
                delta
            };
            *channel += delta * weight;
        }
        self.pose.bones.clone_from(&animation.bones);
    }
    pub(crate) fn apply_fading_layer<'a>(
        &mut self,
        source: (&[crate::animation::BoneTrack2D], f32),
        targets: impl Iterator<Item = (&'a [crate::animation::BoneTrack2D], f32, f32)>,
        weight: f32,
        layer: &crate::animation::AnimationLayer2D,
    ) {
        if weight == 0. { return; }
        let base = self.animated.get_or_insert_with(|| self.base.clone()).bones.clone();
        self.apply_layer(source.0, source.1, weight, layer);
        for (tracks, time, fraction) in targets {
            let previous = std::mem::replace(&mut self.animated.as_mut().unwrap().bones, base.clone());
            self.apply_layer(tracks, time, weight, layer);
            let result = &mut self.animated.as_mut().unwrap().bones;
            for (dst, src) in result.iter_mut().zip(previous) {
                dst.translation = src.translation.lerp(dst.translation, fraction);
                let delta = (dst.rotation - src.rotation + 180.).rem_euclid(360.) - 180.;
                dst.rotation = src.rotation + delta * fraction;
            }
            self.pose.bones.clone_from(result);
        }
    }

    /// Mix only properties keyed by this layer. Unkeyed lower-layer channels stay intact.
    pub(crate) fn mix_legacy_layer<'a>(&mut self, clips:impl Iterator<Item=(&'a [crate::animation::BoneTrack2D],f32,f32)>){
        use crate::animation::BoneProperty2D::*;
        let rig=self.animated.get_or_insert_with(||self.base.clone());
        let mut delta=[[0.;3];8];
        let mut weights=[[0f32;3];8];
        for (tracks,time,weight) in clips{
            for track in tracks{
                let Some(b)=rig.bones.get(track.bone)else{continue;};
                let Some(v)=track.sample(time)else{continue;};
                let (channel,d)=match track.property{
                    TranslationX=>(0,v-b.translation.x),
                    TranslationY=>(1,v-b.translation.y),
                    Rotation=>(2,(v-b.rotation+180.).rem_euclid(360.)-180.),
                };
                delta[track.bone][channel]+=d*weight;
                weights[track.bone][channel]+=weight;
            }
        }
        for (i,bone) in rig.bones.iter_mut().enumerate(){
            let d=std::array::from_fn::<_,3,_>(|j|delta[i][j]/weights[i][j].max(1.));
            bone.translation+=Vec2::new(d[0],d[1]);
            bone.rotation+=d[2];
        }
        self.pose.bones.clone_from(&rig.bones);
    }
    pub(crate) fn mix_pose(
        &mut self,
        tracks: &[crate::animation::BoneTrack2D],
        time: f32,
        weight: f32,
    ) {
        let animation = self.animated.get_or_insert_with(|| self.base.clone());
        self.pose.bones.clone_from(&self.base.bones);
        apply_bone_tracks(&mut self.pose.bones, tracks, time);
        for (a, b) in animation.bones.iter_mut().zip(&self.pose.bones) {
            a.translation = a.translation.lerp(b.translation, weight);
            a.rotation += weight * ((b.rotation - a.rotation + 180.0).rem_euclid(360.0) - 180.0);
        }
        self.pose.bones.clone_from(&animation.bones);
    }
    pub(crate) fn animate(
        &mut self,
        tracks: &[crate::animation::BoneTrack2D],
        seconds: f32,
        blend: Option<(&[crate::animation::BoneTrack2D], f32, f32)>,
    ) {
        if tracks.is_empty() && blend.is_none_or(|(tracks, _, _)| tracks.is_empty()) {
            if self.animated.take().is_some() {
                self.pose.clone_from(&self.base);
            }
            return;
        }
        let animation = self.animated.get_or_insert_with(|| self.base.clone());
        animation.bones.clone_from(&self.base.bones);
        apply_bone_tracks(&mut animation.bones, tracks, seconds);
        if let Some((other_tracks, time, weight)) = blend {
            self.pose.bones.clone_from(&self.base.bones);
            apply_bone_tracks(&mut self.pose.bones, other_tracks, time);
            for (a, b) in animation.bones.iter_mut().zip(&self.pose.bones) {
                a.translation = a.translation.lerp(b.translation, weight);
                let delta = (b.rotation - a.rotation + 180.0).rem_euclid(360.0) - 180.0;
                a.rotation += weight * delta;
            }
        }
        self.pose.bones.clone_from(&animation.bones);
    }
}

fn apply_bone_tracks(bones: &mut [Bone], tracks: &[crate::animation::BoneTrack2D], seconds: f32) {
    use crate::animation::BoneProperty2D::*;
    for track in tracks {
        if let (Some(bone), Some(value)) = (bones.get_mut(track.bone), track.sample(seconds)) {
            match track.property {
                Rotation => bone.rotation = value,
                TranslationX => bone.translation.x = value,
                TranslationY => bone.translation.y = value,
            }
        }
    }
}

pub(crate) fn attach_skin(
    world: &mut hecs::World,
    entity: hecs::Entity,
    root: &std::path::Path,
    components: &[C],
) -> Result<()> {
    let Some(asset) = components.iter().find_map(|entry| {
        if let C::SpriteSkin(asset) = entry {
            Some(asset)
        } else {
            None
        }
    }) else {
        return Ok(());
    };
    anyhow::ensure!(
        valid_asset_path(&asset.asset),
        "Invalid sprite rig asset path"
    );
    let root = root.canonicalize()?;
    let path = root
        .join(&asset.asset)
        .canonicalize()
        .with_context(|| format!("Locating sprite rig {}", asset.asset))?;
    anyhow::ensure!(
        path.is_file() && path.starts_with(&root),
        "Sprite rig must be inside Assets"
    );
    let data = std::fs::read_to_string(path)
        .with_context(|| format!("Reading sprite rig {}", asset.asset))?;
    let rig: Rig =
        ron::from_str(&data).with_context(|| format!("Parsing sprite rig {}", asset.asset))?;
    rig.validate()
        .with_context(|| format!("Invalid sprite rig {}", asset.asset))?;
    let enabled = components
        .iter()
        .any(|entry| matches!(entry, C::IKManager2D(config) if config.enabled));
    let rules = if enabled {
        components
            .iter()
            .filter_map(|entry| match entry {
                C::CCDSolver2D(config) => Some((Algorithm::Ccd, config.clone())),
                C::FabrikSolver2D(config) => Some((Algorithm::Fabrik, config.clone())),
                C::LimbSolver2D(config) => Some((Algorithm::Limb, config.clone())),
                _ => None,
            })
            .collect()
    } else {
        Vec::new()
    };
    world.insert_one(
        entity,
        SkinnedSprite2D {
            base: rig.clone(),
            pose: rig,
            animated: None,
            rules,
        },
    )?;
    Ok(())
}

#[derive(Clone, Copy)]
enum Algorithm {
    Ccd,
    Fabrik,
    Limb,
}

pub fn update_ik(world: &mut hecs::World) {
    update_ik_filtered(world, |_| true);
}

pub(crate) fn update_ik_filtered(world: &mut hecs::World, include: impl Fn(hecs::Entity)->bool) {
    if world
        .query::<&SkinnedSprite2D>()
        .iter()
        .all(|(e, skin)| !include(e) || skin.rules.is_empty())
    {
        return;
    }
    let mut targets = std::collections::HashMap::new();
    for (entity, (name, transform, inactive)) in world
        .query::<(
            &String,
            &Transform,
            Option<&crate::motion::InactiveSceneObject>,
        )>()
        .iter()
    {
        if inactive.is_none() && include(entity) {
            targets
                .entry(name.clone())
                .and_modify(|entry| *entry = None)
                .or_insert(Some((entity, transform.position)));
        }
    }
    for (entity, (transform, sprite, skin)) in
        world.query_mut::<(&Transform, &Sprite, &mut SkinnedSprite2D)>()
    {
        if !include(entity) {continue;}
        skin.pose
            .bones
            .clone_from(&skin.animated.as_ref().unwrap_or(&skin.base).bones);
        for (algorithm, config) in &skin.rules {
            let Some((_, target)) = targets
                .get(&config.target)
                .copied()
                .flatten()
                .filter(|(index, _)| *index != entity)
            else {
                continue;
            };
            let point = transform
                .matrix()
                .inverse()
                .transform_point3(target)
                .truncate();
            let uv = Vec2::new(
                point.x / sprite.size.x + sprite.pivot.x,
                1.0 - sprite.pivot.y - point.y / sprite.size.y,
            );
            if uv.is_finite() {
                solve(&mut skin.pose, *algorithm, config, uv);
            }
        }
    }
}

fn solve(rig: &mut Rig, algorithm: Algorithm, config: &IkConfig2D, target: Vec2) {
    let mut chain = Vec::new();
    let mut next = Some(config.tip);
    while let Some(index) = next {
        let Some(bone) = rig.bones.get(index) else {
            return;
        };
        chain.push(index);
        if index == config.root {
            break;
        }
        next = bone.parent;
    }
    if chain.len() < 2 || chain.last() != Some(&config.root) {
        return;
    }
    chain.reverse();
    let joints = |rig: &Rig| {
        let matrices = rig.transforms();
        chain
            .iter()
            .map(|&index| matrices[index].transform_point2(rig.bones[index].rest))
            .collect::<Vec<_>>()
    };
    let turn =
        |from: Vec2, toward: Vec2| from.perp_dot(toward).atan2(from.dot(toward)).to_degrees();
    if matches!(algorithm, Algorithm::Ccd) {
        for _ in 0..config.iterations {
            for index in (0..chain.len() - 1).rev() {
                let points = joints(rig);
                let pivot = points[index];
                let tip = points[chain.len() - 1];
                rig.bones[chain[index]].rotation += turn(tip - pivot, target - pivot);
            }
        }
        return;
    }

    let mut desired = joints(rig);
    let lengths: Vec<_> = desired
        .windows(2)
        .map(|pair| pair[0].distance(pair[1]))
        .collect();
    if lengths.iter().any(|&length| length < 1e-6) {
        return;
    }
    let root = desired[0];
    let end = desired.len() - 1;
    if matches!(algorithm, Algorithm::Limb) {
        if desired.len() != 3 {
            return;
        }
        let delta = target - root;
        let distance = delta.length().clamp(
            (lengths[0] - lengths[1]).abs().max(1e-5),
            lengths[0] + lengths[1],
        );
        let axis = delta.try_normalize().unwrap_or(Vec2::X);
        let cosine = ((lengths[0] * lengths[0] + distance * distance - lengths[1] * lengths[1])
            / (2.0 * lengths[0] * distance))
            .clamp(-1.0, 1.0);
        let perpendicular = Vec2::new(-axis.y, axis.x) * if config.flip { -1.0 } else { 1.0 };
        desired[1] = root
            + lengths[0]
                * (axis * cosine + perpendicular * (1.0 - cosine * cosine).max(0.0).sqrt());
        desired[end] = root + axis * distance;
    } else {
        for _ in 0..config.iterations {
            desired[end] = target;
            for i in (0..end).rev() {
                let direction = (desired[i] - desired[i + 1])
                    .try_normalize()
                    .unwrap_or(Vec2::X);
                desired[i] = desired[i + 1] + direction * lengths[i];
            }
            desired[0] = root;
            for i in 0..end {
                let direction = (desired[i + 1] - desired[i])
                    .try_normalize()
                    .unwrap_or(Vec2::X);
                desired[i + 1] = desired[i] + direction * lengths[i];
            }
        }
    }
    for i in 0..end {
        let points = joints(rig);
        rig.bones[chain[i]].rotation +=
            turn(points[i + 1] - points[i], desired[i + 1] - desired[i]);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::animation::*;
    use crate::components::Animation;
    #[test]
    fn animation_layers_mask_override_and_additive_channels() -> Result<()> {
        let mut animator = Animator2D::from_clip(Animation::new(vec![[0.0; 4]], 1.0)?);
        let mut clip = animator.clips[0].clone();
        clip.name = "Overlay".into();
        clip.bones = [0, 1]
            .map(|bone| BoneTrack2D {
                bone,
                property: BoneProperty2D::TranslationX,
                keys: vec![BoneKey2D {
                    value: 8.0,
                    ..Default::default()
                }],
            })
            .to_vec();
        animator.clips.push(clip);
        animator.layers = vec![
            AnimationLayer2D {
                transitions: vec![],
                sprite_frames: false,
                name: "Pose".into(),
                clip: "Overlay".into(),
                weight: 0.5,
                additive: false,
                state_speeds: Default::default(),
                state_tags: Default::default(),
                extended_bone_mask: Default::default(),
                bone_mask: 1,
            },
            AnimationLayer2D {
                transitions: vec![],
                sprite_frames: false,
                name: "Accent".into(),
                clip: "Overlay".into(),
                weight: 0.25,
                additive: true,
                state_speeds: Default::default(),
                state_tags: Default::default(),
                extended_bone_mask: Default::default(),
                bone_mask: 1,
            },
        ];
        let player = AnimationPlayer2D::new(&animator)?;
        let mut rig = Rig::default();
        rig.bones.push(rig.bones[0].clone());
        let skin = SkinnedSprite2D {
            pose: rig.clone(),
            base: rig,
            animated: None,
            rules: vec![],
        };
        let mut world = hecs::World::new();
        let entity = world.spawn((player, animator, Sprite::solid(Vec2::ONE, [1.0; 4]), skin));
        for _ in 0..3 {
            update_animators(&mut world, 0.1);
            let skin = world.get::<&SkinnedSprite2D>(entity)?;
            assert_eq!(skin.pose.bones[0].translation.x, 6.0);
            assert_eq!(skin.pose.bones[1].translation.x, 0.0);
        }
        Ok(())
    }
    #[test]
    fn world_update_blends_bone_channels_including_missing_child_tracks() -> Result<()> {
        let mut controller = Animator2D::from_clip(Animation::new(vec![[0.0; 4]], 1.0)?);
        controller.parameters.push(AnimatorParameter2D {
            name: "Speed".into(),
            kind: AnimatorParameterKind2D::Float { default: 0.25 },
        });
        let track = |property, value| BoneTrack2D {
            bone: 0,
            property,
            keys: vec![BoneKey2D {
                value,
                ..Default::default()
            }],
        };
        for (name, angle) in [("Left", 170.0), ("Right", -170.0)] {
            let mut clip = controller.clips[0].clone();
            clip.name = name.into();
            clip.bones.push(track(BoneProperty2D::Rotation, angle));
            if name == "Right" {
                clip.bones.push(track(BoneProperty2D::TranslationX, 8.0));
            }
            controller.clips.push(clip);
        }
        controller.clips[0].blend = Some(BlendTree2D {
            plane: None,
            parameter: "Speed".into(),
            points: vec![
                BlendPoint2D {
                    y: 0.0,
                    value: 0.0,
                    clip: "Left".into(),
                },
                BlendPoint2D {
                    y: 0.0,
                    value: 1.0,
                    clip: "Right".into(),
                },
            ],
        });
        let player = AnimationPlayer2D::new(&controller)?;
        let mut world = hecs::World::new();
        let entity = world.spawn((
            controller,
            player,
            Sprite::solid(Vec2::ONE, [1.0; 4]),
            SkinnedSprite2D {
                base: Rig::default(),
                pose: Rig::default(),
                animated: None,
                rules: vec![],
            },
        ));
        update_animators(&mut world, 0.25);
        let skin = world.get::<&SkinnedSprite2D>(entity)?;
        assert_eq!(skin.pose.bones[0].rotation, 175.0);
        assert_eq!(skin.pose.bones[0].translation, Vec2::new(2.0, 0.0));
        Ok(())
    }
}
