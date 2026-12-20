use super::updates::BodyUpdate2D;
use super::*;
use anyhow::Context;
use std::collections::BTreeMap;
mod scene_pose;
mod schedule;
pub use schedule::{SimulationType2D, TransformTweenMode2D, BodyTweenMode2D, TransformTween2D, SceneWriteContext2D, TransformWriteCallback2D};
pub use scene_pose::SceneTransformWriteMode2D;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct TransformSubscription2D {
    world: u64,
    slot: u64,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TransformChange2D {
    pub entity: Entity,
    pub previous: Transform,
    pub current: Transform,
}

struct Watch {
    entity: Entity,
    last: Transform,
    callback: Box<dyn Fn(TransformChange2D) + Send + Sync>,
}

type BatchWriter = Box<dyn Fn(TransformWriteContext2D, &[BodyUpdate2D]) + Send + Sync>;
#[derive(Default)]
pub(super) struct TransformObservers2D {
    pub(super) writers: BTreeMap<Entity, Box<dyn Fn(TransformWriteEvent2D) + Send + Sync>>,
    batch_writer: Option<BatchWriter>,
    schedule: schedule::Schedule,
    plane: plane::ScenePhysicsPlane2D,
    scene_mode: SceneTransformWriteMode2D,
    next: u64,
    watches: BTreeMap<u64, Watch>,
}

impl TransformObservers2D {
    fn check(&mut self, scene: &World) -> usize {
        let mut changed = 0;
        self.watches.retain(|_, watch| {
            let Ok(transform) = scene.get::<&Transform>(watch.entity) else {
                return false;
            };
            let current = *transform;
            if current != watch.last {
                let previous = std::mem::replace(&mut watch.last, current);
                (watch.callback)(TransformChange2D {
                    entity: watch.entity,
                    previous,
                    current,
                });
                changed += 1;
            }
            true
        });
        changed
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum TransformWriteMode2D {
    Simulation,
    Interpolate(f32),
    Extrapolate(f32),
}
impl TransformWriteMode2D {
    /// Resolve a simulation write against the target's scene pose at the start of the tween.
    pub fn scene_pose(self, update: BodyUpdate2D, plane: plane::ScenePhysicsPlane2D,
        from: (glam::Vec3, glam::Quat), fast_2d: bool) -> Result<(glam::Vec3, glam::Quat)> {
        match self {
            Self::Simulation => plane.tween_pose(update.current, from, fast_2d),
            Self::Interpolate(t) => {
                let (position, rotation) = plane.tween_pose(update.current, from, fast_2d)?;
                let t = t.clamp(0., 1.);
                // TransformWriteTween switches to normalized linear interpolation for close orientations.
                let orientation = if from.1.dot(rotation).abs() >= 0.95 {
                    from.1.lerp(rotation, t)
                } else {
                    from.1.slerp(rotation, t)
                };
                Ok((from.0.lerp(position, t), orientation))
            }
            Self::Extrapolate(seconds) => plane.extrapolate_scene(update.current, from,
                update.linear_velocity, update.angular_velocity, seconds),
        }
    }

    pub fn pose(self, update: BodyUpdate2D) -> PhysicsPose2D {
        match self {
            Self::Simulation => update.current,
            Self::Interpolate(t) => update.interpolated(t),
            Self::Extrapolate(seconds) => update.extrapolated(seconds),
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TransformWriteContext2D {
    pub world_id: u64,
    pub mode: TransformWriteMode2D,
    pub plane: plane::ScenePhysicsPlane2D,
}
#[derive(Clone, Copy, Debug)]
pub struct TransformWriteEvent2D {
    pub body: PhysicsBodyHandle,
    pub pose: PhysicsPose2D,
    pub update: BodyUpdate2D,
    pub mode: TransformWriteMode2D,
    pub plane: plane::ScenePhysicsPlane2D,
}

impl TransformWriteEvent2D {
    pub fn scene_pose(self, from: &Transform, fast_2d: bool) -> Result<(glam::Vec3, glam::Quat)> {
        self.mode.scene_pose(self.update, self.plane, (from.position, from.rotation), fast_2d)
    }
}

impl PhysicsWorld2D {
    pub fn set_transform_write_plane(&mut self, plane: plane::ScenePhysicsPlane2D) {
        self.transform_observers.plane = plane;
    }
    pub fn set_transform_writer(
        &mut self,
        body: PhysicsBodyHandle,
        writer: impl Fn(TransformWriteEvent2D) + Send + Sync + 'static,
    ) -> Result<()> {
        let entity = self.entity(body)?;
        self.transform_observers
            .writers
            .insert(entity, Box::new(writer));
        Ok(())
    }
    pub fn clear_transform_writer(&mut self, body: PhysicsBodyHandle) -> Result<()> {
        let entity = self.entity(body)?;
        self.transform_observers.writers.remove(&entity);
        Ok(())
    }
    /// Receive the last simulated batch, including previous and current poses and velocities.
    pub fn set_transform_batch_writer(
        &mut self,
        writer: impl Fn(TransformWriteContext2D, &[BodyUpdate2D]) + Send + Sync + 'static,
    ) {
        self.transform_observers.batch_writer = Some(Box::new(writer));
    }
    pub fn clear_transform_batch_writer(&mut self) {
        self.transform_observers.batch_writer = None;
    }
    pub(super) fn dispatch_transform_writes(&self, mode: TransformWriteMode2D) {
        if let Some(writer) = &self.transform_observers.batch_writer {
            writer(
                TransformWriteContext2D {
                    world_id: self.id,
                    mode,
                    plane: self.transform_observers.plane,
                },
                self.body_updates(),
            );
        }
        for update in self.body_updates() {
            if let Some(writer) = self.transform_observers.writers.get(&update.body.entity) {
                let pose = mode.pose(*update);
                writer(TransformWriteEvent2D {
                    body: update.body,
                    update: *update,
                    pose,
                    mode,
                    plane: self.transform_observers.plane,
                });
            }
        }
    }
    /// Writes interpolated poses to subscribed scene targets without advancing the simulation.
    pub fn write_interpolated_transforms(&self, fraction: f32) -> Result<()> {
        ensure!(fraction.is_finite(), "Invalid interpolation fraction");
        self.dispatch_transform_writes(TransformWriteMode2D::Interpolate(fraction.clamp(0., 1.)));
        Ok(())
    }
    pub fn write_extrapolated_transforms(&self, seconds: f32) -> Result<()> {
        ensure!(
            seconds.is_finite() && seconds >= 0.,
            "Invalid extrapolation time"
        );
        self.dispatch_transform_writes(TransformWriteMode2D::Extrapolate(seconds));
        Ok(())
    }
    /// Write a 2D pose into the chosen pair of scene axes, preserving object depth.
    pub fn set_planar_scene_pose(
        &mut self,
        body: PhysicsBodyHandle,
        pose: PhysicsPose2D,
        axes: plane::PhysicsAxes2D,
        preserve_tilt: bool,
        notify: bool,
    ) -> Result<()> {
        let mut transform = *self.world.get::<&Transform>(self.entity(body)?)?;
        axes.write_scene_pose(&mut transform, pose, preserve_tilt)?;
        self.set_scene_transform(body, transform.position, Some(transform.rotation), notify)
    }
    /// Teleport in scene coordinates, optionally registering the change for observers.
    /// A position-only write preserves the previous rotation and scale.
    pub fn set_scene_transform(
        &mut self,
        body: PhysicsBodyHandle,
        position: glam::Vec3,
        rotation: Option<glam::Quat>,
        notify: bool,
    ) -> Result<()> {
        let entity = self.entity(body)?;
        ensure!(position.is_finite(), "Invalid scene position");
        ensure!(
            rotation.is_none_or(|q| q.is_normalized()),
            "Invalid scene rotation"
        );
        let mut transform = self.world.get::<&mut Transform>(entity)?;
        transform.position = position;
        if let Some(q) = rotation {
            transform.rotation = q;
        }
        self.world.get::<&mut BodySleep2D>(entity)?.wake();
        if !notify {
            for watch in self
                .transform_observers
                .watches
                .values_mut()
                .filter(|w| w.entity == entity)
            {
                watch.last = *transform;
            }
        }
        Ok(())
    }
    /// Watches a simulated body's transform, including teleports outside of a simulation step.
    pub fn register_transform_change(
        &mut self,
        body: PhysicsBodyHandle,
        callback: impl Fn(TransformChange2D) + Send + Sync + 'static,
    ) -> Result<TransformSubscription2D> {
        let entity = self.entity(body)?;
        let last = *self.world.get::<&Transform>(entity)?;
        let slot = self.transform_observers.next;
        self.transform_observers.next = slot
            .checked_add(1)
            .context("Transform subscriptions exhausted")?;
        self.transform_observers.watches.insert(
            slot,
            Watch {
                entity,
                last,
                callback: Box::new(callback),
            },
        );
        Ok(TransformSubscription2D {
            world: self.id,
            slot,
        })
    }
    pub fn unregister_transform_change(&mut self, token: TransformSubscription2D) -> bool {
        token.world == self.id
            && self
                .transform_observers
                .watches
                .remove(&token.slot)
                .is_some()
    }
    pub fn check_transform_changes(&mut self) -> usize {
        self.transform_observers.check(&self.world)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::{Arc, Mutex};
    #[test]
    fn scene_tweens_match_native_planes_and_use_the_scene_start_pose() -> Result<()> {
        use glam::{Quat, Vec3};
        use plane::{CustomPhysicsPlane2D, ScenePhysicsPlane2D};
        let mut world = PhysicsWorld2D::new();
        let body = world.create_body(Default::default(), Default::default())?;
        let update = BodyUpdate2D {
            body, previous: Default::default(),
            current: PhysicsPose2D { position: Vec2::new(10.,20.), radians: 1.7 },
            linear_velocity: Vec2::new(3.,5.), angular_velocity: 2., fell_asleep: false,
        };
        let from = (Vec3::new(2.,3.,7.), Quat::from_euler(glam::EulerRot::YXZ,
            20f32.to_radians(), 10f32.to_radians(), 30f32.to_radians()));
        let custom = ScenePhysicsPlane2D::Custom(CustomPhysicsPlane2D::new(
            Vec3::new(4.,5.,6.), Vec3::Z * 90., 2.)?);
        for (plane,mode,fast,position,rotation) in [
            (ScenePhysicsPlane2D::XY, TransformWriteMode2D::Interpolate(0.25), true,
                Vec3::new(4.,7.25,7.), [0.09864,0.11192,0.38490,0.91082]),
            (ScenePhysicsPlane2D::XZ, TransformWriteMode2D::Simulation, false,
                Vec3::new(10.,3.,20.), [-0.13264,-0.72312,0.23659,0.63524]),
            (ScenePhysicsPlane2D::ZY, TransformWriteMode2D::Extrapolate(0.25), true,
                Vec3::new(2.,4.25,7.75), [0.35913,0.08117,0.26770,0.89038]),
            (custom, TransformWriteMode2D::Interpolate(0.25), false,
                Vec3::new(-7.5,8.5,6.75), [0.11217,0.12728,0.55614,0.81359]),
            (custom, TransformWriteMode2D::Extrapolate(0.25), true,
                Vec3::new(-38.5,26.5,6.), [0.,0.,0.95639,-0.29210]),
        ] {
            let (p,q) = mode.scene_pose(update, plane, from, fast)?;
            assert!(p.abs_diff_eq(position, 1e-4), "{plane:?} {mode:?} {p:?}");
            let expected = Quat::from_array(rotation);
            assert!(q.abs_diff_eq(expected, 1e-4) || q.abs_diff_eq(-expected, 1e-4), "{plane:?} {mode:?} {q:?}");
        }
        let close = BodyUpdate2D { current: PhysicsPose2D { radians: 0.6, ..update.current }, ..update };
        let (_, close_rotation) = TransformWriteMode2D::Interpolate(0.25)
            .scene_pose(close, ScenePhysicsPlane2D::XY, (Vec3::ZERO, Quat::IDENTITY), true)?;
        assert!(close_rotation.abs_diff_eq(Quat::IDENTITY.lerp(Quat::from_rotation_z(0.6), 0.25), 1e-6));
        Ok(())
    }

    #[test]
    fn filter_and_pre_solve_veto_response_and_tween_preserves_pose() -> Result<()> {
        let mut world = PhysicsWorld2D::new();
        let body = Rigidbody2D {
            gravity_scale: 0.,
            ..Default::default()
        };
        let a = world.create_body(body, Default::default())?;
        let b = world.create_body(
            body,
            PhysicsPose2D {
                position: Vec2::X * 0.75,
                radians: 0.,
            },
        )?;
        for h in [a, b] {
            world.create_shape(h, geometry::PhysicsGeometry2D::circle(Vec2::ZERO, 0.5)?, 1.)?;
        }
        let calls = Arc::new(std::sync::atomic::AtomicUsize::new(0));
        let log = calls.clone();
        world.set_contact_filter_callback(a, move |event| {
            assert_eq!(event.other, b.entity);
            log.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            false
        })?;
        world.step(0.01);
        assert!(calls.load(std::sync::atomic::Ordering::Relaxed) > 0);
        assert_eq!(world.pose(a)?.position, Vec2::ZERO);
        world.clear_body_contact_callbacks(a)?;
        let log = calls.clone();
        calls.store(0, std::sync::atomic::Ordering::Relaxed);
        world.set_pre_solve_callback(b, move |event| {
            assert_eq!(event.receiver, b.entity);
            log.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            false
        })?;
        world.step(0.01);
        assert!(calls.load(std::sync::atomic::Ordering::Relaxed) > 0);
        assert_eq!(world.pose(a)?.position, Vec2::ZERO);
        world.clear_body_contact_callbacks(b)?;
        world.step(0.01);
        assert_ne!(world.pose(a)?.position, Vec2::ZERO);
        world.destroy_body(b)?;
        let start = world.pose(a)?.position;
        let writes = Arc::new(Mutex::new(Vec::new()));
        let log = writes.clone();
        world.set_transform_writer(a, move |e| log.lock().unwrap().push(e))?;
        world.set_velocity(a, Vec2::X, 0.)?;
        world.step(0.1);
        let end = world.pose(a)?.position;
        let batches = Arc::new(Mutex::new(Vec::new()));
        let log = batches.clone();
        world.set_transform_batch_writer(move |mode, updates| {
            log.lock()
                .unwrap()
                .extend(updates.iter().map(|u| mode.mode.pose(*u)))
        });
        world.write_interpolated_transforms(0.25)?;
        world.write_extrapolated_transforms(0.25)?;
        let events = writes.lock().unwrap();
        assert_eq!(events.len(), 3);
        assert_eq!(events[0].pose.position, end);
        assert_eq!(events[0].mode, TransformWriteMode2D::Simulation);
        assert_eq!(events[1].mode, TransformWriteMode2D::Interpolate(0.25));
        assert_eq!(events[1].pose.position, start.lerp(end, 0.25));
        assert_eq!(events[2].pose.position, end + Vec2::X * 0.25);
        assert_eq!(
            batches.lock().unwrap().as_slice(),
            [events[1].pose, events[2].pose]
        );
        assert_eq!(world.pose(a)?.position, end);
        Ok(())
    }
    #[test]
    fn watches_teleports_and_prunes_destroyed_bodies() -> Result<()> {
        let mut world = PhysicsWorld2D::new();
        let body = world.create_body(Default::default(), Default::default())?;
        let seen = Arc::new(Mutex::new(Vec::new()));
        let log = seen.clone();
        let sub = world.register_transform_change(body, move |e| log.lock().unwrap().push(e))?;
        let rot = glam::Quat::from_rotation_z(0.5);
        world.set_scene_transform(body, glam::Vec3::Z, Some(rot), false)?;
        assert_eq!(world.check_transform_changes(), 0);
        world.set_scene_transform(body, glam::Vec3::Y, None, true)?;
        assert_eq!(world.check_transform_changes(), 1);
        let first = seen.lock().unwrap().remove(0);
        assert_eq!(first.previous.position, glam::Vec3::Z);
        assert_eq!(first.current.rotation, rot);
        world.set_pose(body, PhysicsPose2D::at(Vec2::X))?;
        assert_eq!(world.check_transform_changes(), 1);
        assert_eq!(world.check_transform_changes(), 0);
        assert_eq!(seen.lock().unwrap()[0].current.position.truncate(), Vec2::X);
        assert!(!PhysicsWorld2D::new().unregister_transform_change(sub));
        world.destroy_body(body)?;
        assert_eq!(world.check_transform_changes(), 0);
        assert!(!world.unregister_transform_change(sub));
        Ok(())
    }
}
