use super::*;
use glam::{Quat, Vec3};
use std::sync::{Arc, Weak};

pub type BodyUpdateHandler2D = dyn Fn(&PhysicsWorld2D, BodyUpdate2D) + Send + Sync;

#[derive(Default)]
pub struct BodyCallbackTarget2D {
    pub handler: Option<Arc<BodyUpdateHandler2D>>,
}

struct BodyTarget(Weak<BodyCallbackTarget2D>);

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BodyUpdate2D {
    pub body: PhysicsBodyHandle,
    pub previous: PhysicsPose2D,
    pub current: PhysicsPose2D,
    pub linear_velocity: Vec2,
    pub angular_velocity: f32,
    pub fell_asleep: bool,
}
impl BodyUpdate2D {
    pub fn interpolated(self, fraction: f32) -> PhysicsPose2D {
        let t = fraction.clamp(0.0, 1.0);
        PhysicsPose2D {
            position: self.previous.position.lerp(self.current.position, t),
            radians: self.previous.radians
                + geometry::PhysicsRotation2D::unwind(self.current.radians - self.previous.radians)
                    * t,
        }
    }
    pub fn extrapolated(self, seconds: f32) -> PhysicsPose2D {
        PhysicsPose2D {
            position: self.current.position + self.linear_velocity * seconds,
            radians: self.current.radians + self.angular_velocity * seconds,
        }
    }
    pub fn scene_pose(
        plane: plane::SimulationPlane2D,
        pose: PhysicsPose2D,
        previous: Vec3,
        rotation: Quat,
    ) -> Option<(Vec3, Quat)> {
        Some((
            plane.lift(pose.position, previous),
            plane.rotate_preserving_tilt(rotation, pose.radians)?,
        ))
    }
}
#[derive(Clone, Copy, Default)]
struct BodyUserData(u64);
impl PhysicsWorld2D {
    /// The caller retains the strong reference. A target may have no update handler.
    pub fn set_body_callback_target(
        &mut self,
        body: PhysicsBodyHandle,
        target: Option<&Arc<BodyCallbackTarget2D>>,
    ) -> Result<()> {
        let entity = self.entity(body)?;
        if let Some(target) = target {
            self.world
                .insert_one(entity, BodyTarget(Arc::downgrade(target)))?;
        } else {
            let _ = self.world.remove_one::<BodyTarget>(entity);
        }
        Ok(())
    }

    pub fn body_callback_target(
        &self,
        body: PhysicsBodyHandle,
    ) -> Option<Arc<BodyCallbackTarget2D>> {
        self.world
            .get::<&BodyTarget>(self.entity(body).ok()?)
            .ok()?
            .0
            .upgrade()
    }

    pub fn set_body_user_data(&mut self, body: PhysicsBodyHandle, value: u64) -> Result<()> {
        self.world
            .insert_one(self.entity(body)?, BodyUserData(value))?;
        Ok(())
    }
    pub fn body_updates(&self) -> &[BodyUpdate2D] {
        &self.updates
    }
    pub fn body_update_user_data(&self) -> Vec<u64> {
        self.updates
            .iter()
            .map(|u| {
                self.world
                    .get::<&BodyUserData>(u.body.entity)
                    .map_or(0, |v| v.0)
            })
            .collect()
    }
    pub fn body_update_owner_user_data(&self) -> Vec<u64> {
        self.updates
            .iter()
            .map(|u| {
                self.owner_user_data(OwnedPhysicsObject::Body(u.body))
                    .ok()
                    .flatten()
                    .unwrap_or_default()
            })
            .collect()
    }
    pub fn body_update_callback_targets(&self) -> Vec<PhysicsBodyHandle> {
        self.updates
            .iter()
            .map(|v| v.body)
            .filter(|b| {
                self.body_callback_target(*b).is_some()
                    || self
                        .world
                        .get::<&callbacks::PhysicsListeners2D>(b.entity)
                        .is_ok()
            })
            .collect()
    }
    pub(super) fn snapshot_body_poses(&self) -> Vec<(PhysicsBodyHandle, PhysicsPose2D, bool)> {
        self.bodies()
            .into_iter()
            .filter_map(|b| {
                Some((
                    b,
                    self.pose(b).ok()?,
                    self.world.get::<&BodySleep2D>(b.entity).ok()?.is_sleeping(),
                ))
            })
            .collect()
    }
    pub(super) fn finish_body_updates(
        &mut self,
        previous: Vec<(PhysicsBodyHandle, PhysicsPose2D, bool)>,
    ) {
        self.updates.clear();
        for (body, previous, slept) in previous {
            let Ok(current) = self.pose(body) else {
                continue;
            };
            let sleeping = self
                .world
                .get::<&BodySleep2D>(body.entity)
                .is_ok_and(|s| s.is_sleeping());
            if !self.body_awake(body).unwrap_or(false) && !(sleeping && !slept) {
                continue;
            }
            let Ok((linear_velocity, angular_velocity)) = self.velocity(body) else {
                continue;
            };
            let update = BodyUpdate2D {
                body,
                previous,
                current,
                linear_velocity,
                angular_velocity,
                fell_asleep: sleeping && !slept,
            };
            self.updates.push(update);
        }
    }
    pub fn send_body_update_callbacks(&self) {
        for &event in &self.updates {
            if let Some(target) = self.body_callback_target(event.body) {
                if let Some(handler) = &target.handler {
                    handler(self, event);
                }
            }
            callbacks::notify(
                &self.world,
                event.body.entity,
                callbacks::PhysicsMessage2D::BodyUpdate(event),
            );
        }
    }
    pub fn send_all_callbacks(&mut self) -> Result<()> {
        ensure!(
            std::thread::current().id() == self.callback_thread,
            "Physics callbacks must run on the world's owning thread"
        );
        self.send_body_update_callbacks();
        self.send_trigger_callbacks()?;
        self.send_contact_callbacks()?;
        self.send_joint_threshold_callbacks();
        callbacks::dispatch(&self.world, &self.collisions, &self.triggers);
        Ok(())
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn updates_and_owner_values_remain_aligned_until_sleep() -> Result<()> {
        let mut w = PhysicsWorld2D::new();
        let h = w.create_body(
            Rigidbody2D {
                body_type: crate::components::BodyType2D::Kinematic,
                ..Default::default()
            },
            Default::default(),
        )?;
        w.set_body_user_data(h, 832)?;
        w.set_velocity(h, Vec2::X, 0.)?;
        w.step(0.25);
        assert_eq!(w.body_update_user_data(), [832]);
        assert_eq!(w.body_update_owner_user_data(), [0]);
        let event = w.body_updates()[0];
        assert_eq!(event.body, h);
        assert!(
            event
                .interpolated(0.5)
                .position
                .abs_diff_eq(event.current.position * 0.5, 1e-5)
        );
        assert!(
            event
                .extrapolated(1.)
                .position
                .abs_diff_eq(event.current.position + Vec2::X, 1e-5)
        );
        w.set_velocity(h, Vec2::ZERO, 0.)?;
        w.step(0.25);
        assert_eq!(w.body_updates().len(), 1);
        assert!(!w.body_updates()[0].fell_asleep);
        w.step(0.25);
        assert!(w.body_updates()[0].fell_asleep);
        w.step(0.25);
        assert!(w.body_updates().is_empty());
        Ok(())
    }

    #[test]
    fn body_dispatch_resolves_targets_again_for_manual_delivery() -> Result<()> {
        for auto in [false, true] {
            let mut w = PhysicsWorld2D::new();
            w.auto_body_update_callbacks = auto;
            w.set_gravity(Vec2::ZERO)?;
            w.create_default_body()?;
            let h = w.create_body(
                Rigidbody2D {
                    body_type: crate::components::BodyType2D::Dynamic,
                    ..Default::default()
                },
                Default::default(),
            )?;
            let log = Arc::new(std::sync::Mutex::new(Vec::new()));
            let make = |id: u8| {
                let log = log.clone();
                Arc::new(BodyCallbackTarget2D {
                    handler: Some(Arc::new(move |_, event| {
                        assert_eq!(event.body, h);
                        log.lock().unwrap().push((id, event.fell_asleep));
                    })),
                })
            };
            let a = make(1);
            let b = make(2);
            w.set_body_callback_target(h, Some(&a))?;
            w.step(0.25);
            assert_eq!(w.body_updates().len(), 1);
            assert_eq!(w.body_update_callback_targets(), [h]);
            w.send_body_update_callbacks();
            w.set_body_callback_target(h, Some(&b))?;
            w.send_body_update_callbacks();
            w.step(0.25);
            w.send_body_update_callbacks();
            let mut expected = vec![(1, false), (2, false), (2, true)];
            if auto {
                expected.insert(0, (1, false));
                expected.push((2, true));
            }
            assert_eq!(*log.lock().unwrap(), expected);
            drop(b);
            assert!(w.body_update_callback_targets().is_empty());
            let opaque = Arc::new(BodyCallbackTarget2D::default());
            w.set_body_callback_target(h, Some(&opaque))?;
            assert_eq!(w.body_update_callback_targets(), [h]);
            w.send_body_update_callbacks();
            assert_eq!(*log.lock().unwrap(), expected);
            w.step(0.25);
            assert!(w.body_updates().is_empty());
        }
        Ok(())
    }
}
