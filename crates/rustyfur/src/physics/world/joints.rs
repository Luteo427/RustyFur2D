mod creation;
pub use creation::*;
mod definitions;
pub use definitions::*;
use super::*;
use crate::motion::JointKind;

macro_rules! typed_joint {
    ($name:ident, $kind:ident) => {
        #[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
        pub struct $name(PhysicsJointHandle);

        impl $name {
            pub fn draw(self, world: &PhysicsWorld2D, output: &mut draw::elements::DrawElementBuffers2D,
                options: SelectionDraw2D) -> Result<()> {
                self.0.draw(world, output, options)
            }
            pub fn create(
                world: &mut PhysicsWorld2D,
                body: PhysicsBodyHandle,
                target: Option<PhysicsBodyHandle>,
                definition: crate::motion::Joint2D,
            ) -> Result<Self> {
                world
                    .create_joint(body, target, JointKind::$kind, definition)
                    .map(Self)
            }

            /// Like Unity's typed entry point, accepts generic joints of every kind.
            pub fn destroy_batch(
                scenes: &mut scenes::PhysicsScenes2D,
                joints: &[PhysicsJointHandle],
            ) -> usize {
                scenes.destroy_joint_batch(joints)
            }

            pub fn from_handle(
                world: &PhysicsWorld2D,
                handle: handles::PhysicsHandle2D,
            ) -> Result<Self> {
                Self::from_joint(world, PhysicsJointHandle::from_handle(world, handle)?)
            }

            pub fn from_joint(world: &PhysicsWorld2D, handle: PhysicsJointHandle) -> Result<Self> {
                ensure!(
                    world.joint(handle)?.0 == JointKind::$kind,
                    "Incorrect joint kind"
                );
                Ok(Self(handle))
            }
        }

        impl From<$name> for PhysicsJointHandle {
            fn from(value: $name) -> Self {
                value.0
            }
        }
    };
}
typed_joint!(DistanceJoint2D, Distance);
typed_joint!(FixedJoint2D, Fixed);
typed_joint!(HingeJoint2D, Hinge);
typed_joint!(IgnoreJoint2D, Ignore);
typed_joint!(RelativeJoint2D, Relative);
typed_joint!(SliderJoint2D, Slider);
typed_joint!(WheelJoint2D, Wheel);

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn joint_batch_spans_worlds_skips_owned_and_accepts_other_kinds() -> Result<()> {
        let mut scenes = scenes::PhysicsScenes2D::default();
        let first = scenes.default_scene();
        let second = scenes.create();
        let w = scenes.get_mut(first).unwrap();
        let a = w.create_body(Default::default(), Default::default())?;
        let one = DistanceJoint2D::create(w, a, None, Default::default())?.into();
        let owned = SliderJoint2D::create(w, a, None, Default::default())?.into();
        let key = w.create_owner_key(None)?;
        w.set_owner(&[OwnedPhysicsObject::Joint(owned)], &key)?;
        let w = scenes.get_mut(second).unwrap();
        let b = w.create_body(Default::default(), Default::default())?;
        let two = FixedJoint2D::create(w, b, None, Default::default())?.into();
        assert_eq!(
            HingeJoint2D::destroy_batch(&mut scenes, &[one, owned, one, two]),
            2
        );
        assert_eq!(scenes.get(first).unwrap().joints(), [owned]);
        assert!(scenes.get(second).unwrap().joints().is_empty());
        Ok(())
    }
    #[test]
    fn hinge_limit_impulses_reach_threshold_targets_without_a_motor() -> Result<()> {
        for (speed, automatic) in [(2., true), (-2., false)] {
            let mut world = PhysicsWorld2D::new();
            world.set_gravity(Vec2::ZERO)?;
            let owner = world.create_body(Default::default(), Default::default())?;
            let joint = world.create_joint(
                owner, None, JointKind::Hinge,
                crate::motion::Joint2D {
                    angle_limits: Some([-5., 5.]),
                    ..Default::default()
                },
            )?;
            let received = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
            let sink = received.clone();
            world.auto_joint_threshold_callbacks = automatic;
            world.set_joint_thresholds_callback(joint, f32::INFINITY, 10., move |_, event| {
                sink.lock().unwrap().push(event);
            })?;
            world.set_velocity(owner, Vec2::ZERO, speed)?;
            world.step(0.1);
            let reaction = world.joint_reaction(joint).unwrap();
            assert_eq!(reaction.angular_motor_impulse, 0.);
            assert!((reaction.angular_impulse + speed).abs() < 1e-5);
            assert_eq!(world.joint_threshold_events().len(), 1);
            let event = world.joint_threshold_events()[0];
            assert_eq!(event.joint, joint);
            assert!((event.torque + speed / 0.1).abs() < 1e-4);
            if !automatic {
                assert!(received.lock().unwrap().is_empty());
                world.send_all_callbacks()?;
            }
            assert_eq!(received.lock().unwrap().as_slice(), &[event]);
            world.step(0.1);
            assert!(world.joint_threshold_events().is_empty());
            assert_eq!(received.lock().unwrap().len(), 1);
        }
        Ok(())
    }

    #[test]
    fn angular_motors_apply_limited_opposite_impulses_to_connected_bodies() -> Result<()> {
        for kind in [JointKind::Hinge, JointKind::Wheel] {
            let mut w = PhysicsWorld2D::new();
            w.set_gravity(Vec2::ZERO)?;
            let a = w.create_body(Default::default(), Default::default())?;
            let b = w.create_body(Default::default(), Default::default())?;
            let h = w.create_joint(
                a,
                Some(b),
                kind,
                crate::motion::Joint2D {
                    motor_speed: 4.,
                    max_motor_torque: Some(2.),
                    ..Default::default()
                },
            )?;
            w.set_joint_thresholds_callback(h, f32::INFINITY, 1., |_, _| {})?;
            w.step(0.1);
            assert!((w.velocity(a)?.1 - 0.2).abs() < 1e-5);
            assert!((w.velocity(b)?.1 + 0.2).abs() < 1e-5);
            assert!((w.joint_reaction(h).unwrap().motor_torque(0.1).unwrap() - 2.).abs() < 1e-5);
            assert_eq!(w.joint_threshold_events()[0].torque, 2.);
        }
        Ok(())
    }
    #[test]
    fn measured_slider_motor_force_uses_the_impulse_applied_to_the_body() -> Result<()> {
        let mut world = PhysicsWorld2D::new();
        world.set_gravity(Vec2::ZERO)?;
        let a = world.create_body(Default::default(), Default::default())?;
        let h = world.create_joint(
            a,
            None,
            JointKind::Slider,
            crate::motion::Joint2D {
                motor_speed: 3.,
                damping: 2.,
                ..Default::default()
            },
        )?;
        let received = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
        let log = received.clone();
        world.auto_joint_threshold_callbacks = false;
        world
            .set_joint_threshold_callback(h, 5., move |_, event| log.lock().unwrap().push(event))?;
        world.step(0.1);
        assert!(received.lock().unwrap().is_empty());
        assert_eq!(
            world.joint_threshold_callback_targets().collect::<Vec<_>>(),
            [h]
        );
        world.send_all_callbacks()?;
        assert_eq!(received.lock().unwrap().len(), 1);
        assert!(received.lock().unwrap()[0].force.distance(Vec2::X * 6.) < 1e-5);
        let sample = world.joint_reaction(h).unwrap();
        assert_eq!(sample.kind, JointKind::Slider);
        assert!(sample.force(0.1).unwrap().distance(Vec2::X * 6.) < 1e-5);
        assert!((sample.motor_force(0.2).unwrap() - 3.).abs() < 1e-5);
        assert!(sample.force(0.).is_none());
        let targets = world.joint_threshold_target_snapshot();
        let allocated = world.joint_threshold_target_snapshot_in(allocator_api2::alloc::Global);
        assert_eq!(allocated.as_slice(), targets.as_ref());
        drop(allocated);
        world.step(0.1);
        assert!(targets[0].dispatch(&world));
        assert_eq!(received.lock().unwrap()[1], targets[0].event);
        assert!(!targets[0].dispatch(&PhysicsWorld2D::new()));
        assert!(world.clear_joint_threshold_callback(h));
        assert!(!targets[0].dispatch(&world));
        drop(targets);
        Ok(())
    }

    #[test]
    fn typed_handles_reject_wrong_kind_and_draw_uses_connected_anchor() -> Result<()> {
        let mut world = PhysicsWorld2D::new();
        let a = world.create_body(Default::default(), Default::default())?;
        let b = world.create_body(Default::default(), PhysicsPose2D::at(Vec2::new(4., 2.)))?;
        let config = crate::motion::Joint2D {
            anchor: Vec2::X,
            ..Default::default()
        };
        let h = world.create_joint(a, Some(b), JointKind::Slider, config)?;
        assert_eq!(
            PhysicsJointHandle::from(SliderJoint2D::from_joint(&world, h)?),
            h
        );
        assert!(WheelJoint2D::from_joint(&world, h).is_err());
        let mut draw = draw::PhysicsDraw2D::default();
        world.draw_joint(h, &mut draw, Default::default())?;
        assert_eq!(draw.lines()[0].points, [Vec2::ZERO, Vec2::new(5., 2.)]);
        world.destroy_body(b)?;
        assert!(SliderJoint2D::from_joint(&world, h).is_err());
        Ok(())
    }
}

impl PhysicsWorld2D {
    pub fn joint_reaction(
        &self,
        joint: PhysicsJointHandle,
    ) -> Option<crate::motion::JointReaction2D> {
        self.entity(joint.body).ok()?;
        self.world
            .get::<&crate::motion::JointReactions2D>(joint.body.entity)
            .ok()?
            .0
            .iter()
            .find(|r| r.managed_slot == Some(joint.slot))
            .copied()
    }

    /// Render the same target-space anchor that the joint solver uses.
    pub fn draw_joint(
        &self,
        handle: PhysicsJointHandle,
        draw: &mut draw::PhysicsDraw2D,
        style: draw::DrawStyle2D,
    ) -> Result<()> {
        let (kind, config) = self.joint(handle)?;
        let start = self.world.get::<&Transform>(self.entity(handle.body)?)?.matrix()
            .transform_point3(config.local_anchor.extend(0.)).truncate();
        let anchor = if config.target.is_empty() {
            config.anchor
        } else {
            let mut query = self.world.query::<(&String, &Transform)>();
            let (_, (_, target)) = query
                .iter()
                .find(|(_, (name, _))| **name == config.target)
                .ok_or_else(|| anyhow::anyhow!("Joint target unavailable"))?;
            target
                .matrix()
                .transform_point3(config.anchor.extend(0.))
                .truncate()
        };
        draw.line(start, anchor, style)?;
        draw.point(anchor, style.width * 2., style)?;
        if matches!(kind, JointKind::Wheel | JointKind::Slider) {
            draw.line(
                anchor,
                anchor + config.axis.normalize() * config.distance.max(style.width * 4.),
                style,
            )?;
        }
        Ok(())
    }
}
