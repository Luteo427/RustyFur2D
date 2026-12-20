use super::*;
use glam::{Quat, Vec3};
use std::sync::{Arc, Weak};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum SceneTransformWriteMode2D {
    #[default]
    Off,
    Fast2D,
    Slow3D,
    Custom,
}

struct TransformIdentity(Arc<()>);
struct TransformObject {
    entity: Entity,
    identity: Weak<()>,
}

impl PhysicsWorld2D {
    pub fn set_scene_transform_write_mode(&mut self, mode: SceneTransformWriteMode2D) {
        self.options.transform_write_mode=mode;
        self.transform_observers.scene_mode = mode;
    }

    pub fn set_body_transform_write_mode(&mut self, body: PhysicsBodyHandle, mode: SceneTransformWriteMode2D) -> Result<()> {
        self.world.insert_one(self.entity(body)?, mode)?;
        Ok(())
    }

    pub fn body_transform_write_mode(&self, body: PhysicsBodyHandle) -> Result<SceneTransformWriteMode2D> {
        Ok(self.world.get::<&SceneTransformWriteMode2D>(self.entity(body)?)
            .map_or(self.transform_observers.scene_mode, |mode| *mode))
    }

    /// Set the scene object written by write_pose. Entity numbers are local to
    /// each ECS world, so the binding also checks the object's identity.
    pub fn set_transform_object(
        &mut self,
        body: PhysicsBodyHandle,
        scene: &mut World,
        target: Option<Entity>,
    ) -> Result<()> {
        let entity = self.entity(body)?;
        let Some(target) = target else {
            let _ = self.world.remove_one::<TransformObject>(entity);
            return Ok(());
        };
        ensure!(
            scene.entity(target)?.has::<Transform>(),
            "Target has no transform"
        );
        if !scene.entity(target)?.has::<TransformIdentity>() {
            scene.insert_one(target, TransformIdentity(Arc::new(())))?;
        }
        let identity = Arc::downgrade(&scene.get::<&TransformIdentity>(target)?.0);
        self.world.insert_one(
            entity,
            TransformObject {
                entity: target,
                identity,
            },
        )?;
        Ok(())
    }

    pub fn read_pose(
        &self,
        body: PhysicsBodyHandle,
        reference: &Transform,
    ) -> Result<(Vec3, Quat)> {
        let pose = self.pose(body)?;
        let from = (reference.position, reference.rotation);
        match self.body_transform_write_mode(body)? {
            SceneTransformWriteMode2D::Off | SceneTransformWriteMode2D::Custom => Ok(from),
            mode => self.transform_observers.plane.tween_pose(
                pose,
                from,
                mode == SceneTransformWriteMode2D::Fast2D,
            ),
        }
    }

    pub(super) fn bound_target(&self, body: PhysicsBodyHandle, scene: &World) -> Option<Entity> {
        let binding = self.world.get::<&TransformObject>(self.entity(body).ok()?).ok()?;
        let target = binding.entity;
        let tag = scene.get::<&TransformIdentity>(target).ok()?;
        Weak::ptr_eq(&binding.identity, &Arc::downgrade(&tag.0)).then_some(target)
    }

    pub fn write_pose(&self, body: PhysicsBodyHandle, scene: &mut World) -> Result<bool> {
        let entity = self.entity(body)?;
        let Ok(binding) = self.world.get::<&TransformObject>(entity) else {
            return Ok(false);
        };
        let target = binding.entity;
        if !scene
            .get::<&TransformIdentity>(target)
            .is_ok_and(|tag| Weak::ptr_eq(&binding.identity, &Arc::downgrade(&tag.0)))
        {
            return Ok(false);
        }
        let Ok(reference) = scene.get::<&Transform>(target).map(|t| *t) else {
            return Ok(false);
        };
        let (position, rotation) = self.transform_observers.plane.tween_pose(
            self.pose(body)?,
            (reference.position, reference.rotation),
            self.body_transform_write_mode(body)? == SceneTransformWriteMode2D::Fast2D,
        )?;
        let delta = rotation * reference.rotation.conjugate();
        for child in crate::hierarchy::descendants_with::<Transform>(scene, target, true) {
            let mut transform = scene.get::<&mut Transform>(child)?;
            if child == target {
                transform.position = position;
                transform.rotation = rotation;
            } else {
                transform.position = position + delta * (transform.position - reference.position);
                transform.rotation = (delta * transform.rotation).normalize();
            }
        }
        Ok(true)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use plane::{CustomPhysicsPlane2D, ScenePhysicsPlane2D as Plane};

    #[test]
    fn reads_and_explicit_writes_follow_native_modes_and_scene_planes() -> Result<()> {
        use SceneTransformWriteMode2D::*;
        let mut physics = PhysicsWorld2D::new();
        let body = physics.create_body(
            Default::default(),
            PhysicsPose2D {
                position: Vec2::new(3., 4.),
                radians: 0.5,
            },
        )?;
        let mut scene = World::new();
        let reference = Transform {
            position: Vec3::new(6., 7., 8.),
            rotation: Quat::from_euler(
                glam::EulerRot::YXZ,
                20f32.to_radians(),
                10f32.to_radians(),
                30f32.to_radians(),
            ),
            scale: Vec3::new(2., 3., 1.),
        };
        let target = scene.spawn((reference,));
        let child = scene.spawn((
            Transform::at(reference.position + Vec3::X),
            crate::components::SceneParent(target),
        ));
        let mut foreign_scene = World::new();
        let foreign = foreign_scene.spawn((reference,));
        assert_eq!(foreign, target);
        assert!(!physics.write_pose(body, &mut scene)?);
        physics.set_transform_object(body, &mut scene, Some(target))?;
        assert!(!physics.write_pose(body, &mut foreign_scene)?);
        let custom = Plane::Custom(CustomPhysicsPlane2D::new(
            Vec3::new(4., 5., 6.),
            Vec3::new(20., 50., 70.),
            2.,
        )?);
        for (plane, pos, fast, slow) in [
            (
                Plane::XY,
                Vec3::new(3., 4., 8.),
                [0., 0., 0.247404, 0.968912],
                [0.127153, 0.145340, 0.242747, 0.950675],
            ),
            (
                Plane::XZ,
                Vec3::new(3., 7., 4.),
                [0., -0.247404, 0., 0.968912],
                [0.024118, -0.238130, 0.270156, 0.932592],
            ),
            (
                Plane::ZY,
                Vec3::new(6., 4., 3.),
                [-0.247404, 0., 0., 0.968912],
                [-0.237527, 0.223873, 0.167733, 0.930230],
            ),
            (
                custom,
                Vec3::new(2.680990, 12.869280, 12.027820),
                [0.418224, 0.151913, 0.629075, 0.637397],
                [0.418224, 0.151913, 0.629075, 0.637397],
            ),
        ] {
            physics.set_transform_write_plane(plane);
            for mode in [Fast2D, Slow3D, Off, Custom] {
                physics.set_scene_transform_write_mode(mode);
                *scene.get::<&mut Transform>(target)? = reference;
                scene.get::<&mut Transform>(child)?.position = reference.position + Vec3::X;
                let expected = Quat::from_array(if mode == Fast2D { fast } else { slow });
                let (p, q) = physics.read_pose(body, &reference)?;
                if matches!(mode, Off | Custom) {
                    assert_eq!((p, q), (reference.position, reference.rotation));
                } else {
                    assert!(
                        p.abs_diff_eq(pos, 1e-5) && q.abs_diff_eq(expected, 1e-5),
                        "{plane:?} {mode:?}: {p} {q}"
                    );
                }
                assert!(physics.write_pose(body, &mut scene)?);
                let t = *scene.get::<&Transform>(target)?;
                assert!(
                    t.position.abs_diff_eq(pos, 1e-5) && t.rotation.abs_diff_eq(expected, 1e-5)
                );
                assert_eq!(t.scale, reference.scale);
                assert!(scene.get::<&Transform>(child)?.position.abs_diff_eq(
                    pos + expected * reference.rotation.conjugate() * Vec3::X,
                    2e-5
                ));
            }
        }
        scene.despawn(target)?;
        assert!(!physics.write_pose(body, &mut scene)?);
        Ok(())
    }
}
