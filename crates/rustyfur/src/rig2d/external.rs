use super::*;
use anyhow::ensure;
use hecs::{Entity, World};

#[derive(Clone, Debug, Default)]
pub(crate) struct ExternalSkinBones {
    pub(crate) root: Option<Entity>,
    pub(crate) bones: Option<Vec<Option<Entity>>>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SkinState2D {
    SpriteNotFound,
    SpriteHasNoSkinningInformation,
    SpriteHasNoWeights,
    RootTransformNotFound,
    InvalidTransformArray,
    InvalidTransformArrayLength,
    TransformArrayContainsNull,
    SpriteDrawModeIsNotSimple,
    Ready,
}

pub fn skin_state(world: &World, entity: Entity) -> SkinState2D {
    use SkinState2D::*;
    let Ok(sprite) = world.get::<&Sprite>(entity) else {
        return SpriteNotFound;
    };
    if sprite.nine_slice.is_some() {
        return SpriteDrawModeIsNotSimple;
    }
    let Ok(skin) = world.get::<&SkinnedSprite2D>(entity) else {
        return SpriteHasNoSkinningInformation;
    };
    if let Ok(binding) = world.get::<&ExternalSkinBones>(entity) {
        let exists =
            |bone: Option<Entity>| bone.is_some_and(|e| world.get::<&Transform>(e).is_ok());
        if !exists(binding.root) {
            return RootTransformNotFound;
        }
        let Some(bones) = &binding.bones else {
            return InvalidTransformArray;
        };
        if bones.len() != skin.base.bones.len() {
            return InvalidTransformArrayLength;
        }
        if bones.iter().any(|e| !exists(*e)) {
            return TransformArrayContainsNull;
        }
    }
    if skin.base.vertex_count() == 0 {
        return SpriteHasNoWeights;
    }
    Ready
}

fn update_binding(
    world: &mut World,
    entity: Entity,
    edit: impl FnOnce(&mut ExternalSkinBones),
) -> Result<SkinState2D> {
    let mut binding = world
        .get::<&ExternalSkinBones>(entity)
        .map(|v| (*v).clone())
        .unwrap_or_default();
    edit(&mut binding);
    world.insert_one(entity, binding)?;
    Ok(skin_state(world, entity))
}

pub fn set_root_bone(
    world: &mut World,
    entity: Entity,
    root: Option<Entity>,
) -> Result<SkinState2D> {
    update_binding(world, entity, |b| b.root = root)
}
pub fn set_bone_transforms(
    world: &mut World,
    entity: Entity,
    bones: Option<Vec<Option<Entity>>>,
) -> Result<SkinState2D> {
    update_binding(world, entity, |b| b.bones = bones)
}

fn planar(t: Transform) -> Affine2 {
    Affine2::from_scale_angle_translation(
        t.scale.truncate(),
        t.rotation.to_euler(glam::EulerRot::XYZ).2,
        t.position.truncate(),
    )
}

pub(crate) fn current_skin_matrices(
    world: &World,
    entity: Entity,
    rig: &Rig,
    sprite: Sprite,
) -> Result<Vec<Affine2>> {
    ensure!(
        skin_state(world, entity) == SkinState2D::Ready,
        "Sprite skin is unavailable"
    );
    let Ok(binding) = world.get::<&ExternalSkinBones>(entity) else {
        return Ok(rig.skin_matrices());
    };
    let owner = planar(*world.get::<&Transform>(entity)?);
    let scale = Vec2::new(sprite.size.x, -sprite.size.y);
    let axes = Affine2::from_scale(scale);
    let frame = owner
        * Affine2::from_translation(Vec2::new(
            -sprite.pivot.x * sprite.size.x,
            (1. - sprite.pivot.y) * sprite.size.y,
        ))
        * axes;
    ensure!(
        frame.matrix2.determinant().abs() > f32::EPSILON,
        "Degenerate sprite axes"
    );
    let inv = frame.inverse();
    binding
        .bones
        .as_ref()
        .unwrap()
        .iter()
        .zip(rig.bind_poses())
        .map(|(e, bind)| {
            let bone = planar(*world.get::<&Transform>(e.context("Missing bone")?)?);
            Ok(inv * bone * axes * bind)
        })
        .collect()
}

pub fn has_current_deformed_vertices(world: &World, entity: Entity) -> bool {
    skin_state(world, entity) == SkinState2D::Ready
        && world
            .get::<&crate::motion::InactiveSceneObject>(entity)
            .is_err()
}

pub(super) fn reset_external_bones(world: &mut World, entity: Entity) -> Result<()> {
    let Some(bones) = world
        .get::<&ExternalSkinBones>(entity)
        .ok()
        .map(|b| b.bones.clone())
    else {
        return Ok(());
    };
    ensure!(
        skin_state(world, entity) == SkinState2D::Ready,
        "Sprite skin is unavailable"
    );
    let bones = bones.context("Missing external bone array")?;
    let sprite = *world.get::<&Sprite>(entity)?;
    let scale = Vec2::new(sprite.size.x, -sprite.size.y);
    let skeleton = super::skin_bones(world, entity)?;
    for (i, bone) in skeleton.iter().enumerate() {
        let Some(parent) = bone.parent else {
            continue;
        };
        let child = bones[i].unwrap();
        let delta = (bone.rest - skeleton[parent].rest) * scale;
        let parent_pose = world
            .get::<&crate::components::SceneParent>(child)
            .ok()
            .and_then(|p| world.get::<&Transform>(p.0).ok().map(|t| *t))
            .unwrap_or_default();
        let mut pose = parent_pose;
        pose.position = parent_pose.transform_point_with_depth(delta.extend(0.));
        *world.get::<&mut Transform>(child)? = pose;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use glam::Vec3;
    #[test]
    fn external_bones_move_the_mesh_and_disappearing_transforms_invalidate_it() -> Result<()> {
        let mut world = World::new();
        let rig = Rig::default();
        let entity = world.spawn((
            Transform::default(),
            Sprite::solid(Vec2::splat(2.), [1.; 4]),
            SkinnedSprite2D {
                base: rig.clone(),
                pose: rig,
                animated: None,
                rules: vec![],
            },
        ));
        let bone = world.spawn((Transform::default(),));
        assert_eq!(
            set_root_bone(&mut world, entity, Some(bone))?,
            SkinState2D::InvalidTransformArray
        );
        assert_eq!(
            set_bone_transforms(&mut world, entity, Some(vec![None]))?,
            SkinState2D::TransformArrayContainsNull
        );
        assert_eq!(
            set_bone_transforms(&mut world, entity, Some(vec![Some(bone)]))?,
            SkinState2D::Ready
        );
        let before = deformed_skin_positions(&world, entity)?;
        world.get::<&mut Transform>(bone)?.position.x += 5.;
        assert_eq!(
            deformed_skin_positions(&world, entity)?[0],
            before[0] + 5. * Vec3::X
        );
        assert!(has_current_deformed_vertices(&world, entity));
        world.despawn(bone)?;
        assert_eq!(
            skin_state(&world, entity),
            SkinState2D::RootTransformNotFound
        );
        assert!(deformed_skin_positions(&world, entity).is_err());
        Ok(())
    }
}
