use super::*;
use anyhow::{ensure, Result};
use glam::Quat;
use hecs::{Entity, World};

#[derive(Clone, Copy, Default)]
pub(super) struct MotionTarget2D {
    position: Option<Vec2>,
    rotation: Option<f32>,
}

pub fn set_body_rotation(world: &mut World, entity: Entity, degrees: f32) -> Result<()> {
    ensure!(degrees.is_finite(), "Invalid body rotation");
    world.get::<&Rigidbody2D>(entity)?;
    world.get::<&mut Transform>(entity)?.rotation = Quat::from_rotation_z(degrees.to_radians());
    Ok(())
}
fn angle_degrees(q: Quat) -> Result<f32> {
    ensure!(
        q.is_finite() && q.length_squared() > f32::EPSILON,
        "Invalid rotation quaternion"
    );
    Ok(q.normalize().to_euler(glam::EulerRot::XYZ).2.to_degrees())
}
pub fn set_body_rotation_quat(world: &mut World, entity: Entity, rotation: Quat) -> Result<()> {
    set_body_rotation(world, entity, angle_degrees(rotation)?)
}
fn queue(
    world: &mut World,
    entity: Entity,
    position: Option<Vec2>,
    rotation: Option<f32>,
) -> Result<()> {
    ensure!(
        position.is_none_or(|v| v.is_finite()) && rotation.is_none_or(|a| a.is_finite()),
        "Invalid target pose"
    );
    let body = *world.get::<&Rigidbody2D>(entity)?;
    let pose = *world.get::<&Transform>(entity)?;
    if body.body_type == BodyType2D::Static {
        let mut t = world.get::<&mut Transform>(entity)?;
        if let Some(p) = position {
            t.position = p.extend(pose.position.z);
        }
        if let Some(a) = rotation {
            t.rotation = Quat::from_rotation_z(a.to_radians());
        }
        return Ok(());
    }
    let old = world
        .get::<&MotionTarget2D>(entity)
        .map(|p| *p)
        .unwrap_or_default();
    world.insert_one(
        entity,
        MotionTarget2D {
            position: position.or(old.position),
            rotation: rotation.or(old.rotation),
        },
    )?;
    if let Ok(mut s) = world.get::<&mut BodySleep2D>(entity) {
        s.wake();
    }
    Ok(())
}
pub fn move_body_position(world: &mut World, entity: Entity, position: Vec2) -> Result<()> {
    queue(world, entity, Some(position), None)
}
pub fn move_body_rotation(world: &mut World, entity: Entity, degrees: f32) -> Result<()> {
    queue(world, entity, None, Some(degrees))
}
pub fn move_body_rotation_quat(world: &mut World, entity: Entity, rotation: Quat) -> Result<()> {
    move_body_rotation(world, entity, angle_degrees(rotation)?)
}
pub fn move_body_pose(
    world: &mut World,
    entity: Entity,
    position: Vec2,
    degrees: f32,
) -> Result<()> {
    queue(world, entity, Some(position), Some(degrees))
}
pub fn move_body_pose_quat(
    world: &mut World,
    entity: Entity,
    position: Vec2,
    rotation: Quat,
) -> Result<()> {
    move_body_pose(world, entity, position, angle_degrees(rotation)?)
}

pub(super) struct MovingBody2D {
    entity: Entity,
    start: Transform,
    velocity: Option<Vec2>,
    angular: Option<f32>,
    rotation: Option<f32>,
}
pub(super) fn begin(world: &mut World, dt: f32) -> Vec<MovingBody2D> {
    let pending: Vec<_> = world
        .query::<(&MotionTarget2D, &Transform, &Rigidbody2D)>()
        .without::<&crate::network::RemoteAuthority2D>()
        .iter()
        .map(|(e, (target, t, b))| (e, *target, *t, *b))
        .collect();
    let mut moving = Vec::with_capacity(pending.len());
    for (entity, target, pose, body) in pending {
        let _ = world.remove_one::<MotionTarget2D>(entity);
        let velocity = target.position.map(|p| {
            let old = world
                .get::<&Velocity>(entity)
                .map_or(body.initial_velocity, |v| v.0);
            let _ = world.insert_one(entity, Velocity((p - pose.position.truncate()) / dt));
            old
        });
        let angular = target.rotation.and_then(|_| {
            world
                .get::<&mut AngularVelocity2D>(entity)
                .ok()
                .map(|mut w| std::mem::take(&mut w.0))
        });
        moving.push(MovingBody2D {
            entity,
            start: pose,
            velocity,
            angular,
            rotation: target.rotation,
        });
    }
    moving
}
pub(super) fn finish(
    world: &mut World,
    moving: Vec<MovingBody2D>,
    continuous: bool,
    dt: f32,
    previous: &std::collections::HashMap<Entity, Transform>,
) {
    for m in moving {
        if let Some(v) = m.velocity {
            if let Ok(mut velocity) = world.get::<&mut Velocity>(m.entity) {
                velocity.0 = v;
            }
        }
        if let Some(w) = m.angular {
            if let Ok(mut angular) = world.get::<&mut AngularVelocity2D>(m.entity) {
                angular.0 = w;
            }
        }
        if let Some(degrees) = m.rotation {
            let dynamic = world
                .get::<&Rigidbody2D>(m.entity)
                .is_ok_and(|body| body.body_type == BodyType2D::Dynamic);
            if dynamic || continuous {
                let frame = if dynamic {
                    forces::mass_frame(world, m.entity).unwrap_or(BodyMassFrame2D {
                        local_center: Vec2::ZERO,
                        inertia_per_mass: 0.,
                    })
                } else {
                    BodyMassFrame2D {
                        local_center: Vec2::ZERO,
                        inertia_per_mass: f32::INFINITY,
                    }
                };
                let end = *world.get::<&Transform>(m.entity).unwrap();
                let mut target = end;
                target.rotation = Quat::from_rotation_z(degrees.to_radians());
                target.position +=
                    (frame.world_center(&end) - frame.world_center(&target)).extend(0.);
                if continuous {
                    contacts::sweep_rotation_target(
                        world,
                        m.entity,
                        m.start,
                        &mut target,
                        frame,
                        dt,
                        previous,
                        m.velocity.is_none(),
                    );
                }
                *world.get::<&mut Transform>(m.entity).unwrap() = target;
            } else {
                let _ = set_body_rotation(world, m.entity, degrees);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn target_applies_once_and_preserves_original_velocities() -> Result<()> {
        for kind in [
            BodyType2D::Dynamic,
            BodyType2D::Kinematic,
            BodyType2D::Static,
        ] {
            let mut world = World::new();
            let e = world.spawn((
                Transform::default(),
                Rigidbody2D {
                    body_type: kind,
                    ..Default::default()
                },
                Velocity(Vec2::new(4., 5.)),
                AngularVelocity2D(0.25),
                CollisionSettings2D {
                    lock_rotation: false,
                    ..Default::default()
                },
            ));
            move_body_position(&mut world, e, Vec2::splat(18.))?;
            move_body_pose_quat(
                &mut world,
                e,
                Vec2::new(1., 2.),
                Quat::from_rotation_z(80f32.to_radians()),
            )?;
            if kind != BodyType2D::Static {
                assert_eq!(world.get::<&Transform>(e)?.position.truncate(), Vec2::ZERO);
            }
            step_bodies(&mut world, 0.1);
            let actual = *world.get::<&Transform>(e)?;
            let y = if kind == BodyType2D::Dynamic {
                1.9019
            } else {
                2.
            };
            assert!(actual
                .position
                .truncate()
                .abs_diff_eq(Vec2::new(1., y), 0.00001));
            assert!(
                (actual.rotation.to_euler(glam::EulerRot::XYZ).2.to_degrees() - 80.).abs() < 0.0001
            );
            assert_eq!(world.get::<&Velocity>(e)?.0, Vec2::new(4., 5.));
            assert_eq!(world.get::<&AngularVelocity2D>(e)?.0, 0.25);
            step_bodies(&mut world, 0.1);
            if kind != BodyType2D::Static {
                assert!((world.get::<&Transform>(e)?.position.x - 1.4).abs() < 0.00001);
            }
        }
        Ok(())
    }
}
