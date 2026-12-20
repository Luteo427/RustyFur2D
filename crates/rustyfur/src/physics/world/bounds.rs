use super::*;
use geometry::PhysicsBounds2D;

pub(super) struct FastBounds {
    next_shape: u64,
    changed_components: u8,
}

pub(super) struct DisabledBody {
    initialized_before: u64,
    uninitialized_components: u8,
}

impl PhysicsWorld2D {
    pub fn body_enabled(&self, body: PhysicsBodyHandle) -> Result<bool> {
        Ok(!self.world.entity(self.entity(body)?)?.has::<DisabledBody>())
    }

    pub fn set_body_enabled(&mut self, body: PhysicsBodyHandle, enabled: bool) -> Result<()> {
        let entity = self.entity(body)?;
        if self.body_enabled(body)? != enabled {
            self.contact_cache.forget(entity);
            if enabled {
                self.world.remove_one::<DisabledBody>(entity)?;
                self.fast_bounds.remove(&entity);
                self.world.get::<&mut BodySleep2D>(entity)?.wake();
            } else {
                self.invalidate_fixture_ids(body);
                self.set_velocity(body, Vec2::ZERO, 0.)?;
                self.clear_forces(body)?;
                sleep_body(&mut self.world, entity)?;
                self.world.insert_one(
                    entity,
                    DisabledBody {
                        initialized_before: self.next_shape,
                        uninitialized_components: 0,
                    },
                )?;
            }
        }
        Ok(())
    }

    pub(super) fn reset_pose_bounds(&mut self, entity: Entity) {
        self.contact_cache.forget(entity);
        self.fast_bounds.remove(&entity);
        if let Ok(mut disabled) = self.world.get::<&mut DisabledBody>(entity) {
            disabled.initialized_before = self.next_shape;
            disabled.uninitialized_components = 0;
        }
    }

    pub(super) fn refresh_body_bounds(&mut self, dt: f32) {
        self.fast_bounds
            .retain(|e, _| self.world.get::<&DisabledBody>(*e).is_ok());
        if !self.continuous_allowed {
            return;
        }
        PhysicsQuery2D::visit_fast_bodies(&self.world, dt, |body| {
            if self.world.get::<&DisabledBody>(body).is_ok() {
                return;
            }
            self.fast_bounds.insert(
                body,
                FastBounds {
                    next_shape: self.next_shape,
                    changed_components: 0,
                },
            );
        });
    }

    pub(super) fn invalidate_bounds_component(&mut self, entity: Entity, kind: ColliderKind2D) {
        self.contact_cache.forget(entity);
        if let Ok(mut state) = self.world.get::<&mut DisabledBody>(entity) {
            state.uninitialized_components |= 1 << (kind as u8);
        }
        if let Some(state) = self.fast_bounds.get_mut(&entity) {
            state.changed_components |= 1 << (kind as u8);
        }
    }

    /// Bounds of all shape proxies. Each newly attached shape starts with its
    /// own speculative margin, even when its siblings just finished a fast step.
    pub fn body_aabb(&self, body: PhysicsBodyHandle) -> Result<PhysicsBounds2D> {
        let entity = self.entity(body)?;
        let fast = self.fast_bounds.get(&entity);
        let disabled = self.world.get::<&DisabledBody>(entity).ok();
        let compound = self.world.get::<&CompoundCollider2D>(entity).ok();
        let count_since = |slot| {
            compound
                .as_ref()
                .map_or(0, |c| c.fixtures.range(slot..).count())
        };
        let new_shapes = fast.map_or(0, |s| count_since(s.next_shape));
        let uninitialized = disabled
            .as_ref()
            .map_or(0, |s| count_since(s.initialized_before));
        let query = PhysicsQuery2D::scoped(&self.world, move |_, e| e == entity);
        if let Some(bounds) = query.body_proxy_bounds(entity, |kind, index, length| {
            let bit = 1 << kind as u8;
            if disabled
                .as_ref()
                .is_some_and(|s| s.uninitialized_components & bit != 0)
                || (kind == ColliderKind2D::Compound && index >= length - uninitialized)
            {
                return None;
            }
            let tight = fast.is_some_and(|s| {
                s.changed_components & bit == 0
                    && (kind != ColliderKind2D::Compound || index < length - new_shapes)
            });
            Some(if tight { 0. } else { 0.02 })
        }) {
            return Ok(bounds);
        }
        let origin = self.pose(body)?.position;
        Ok(PhysicsBounds2D::new(origin, origin))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use geometry::PhysicsGeometry2D;
    #[test]
    fn disabled_bodies_keep_existing_proxies_and_initialize_new_ones_on_pose_assignment(
    ) -> Result<()> {
        let mut world = PhysicsWorld2D::new();
        world.set_gravity(Vec2::ZERO)?;
        let initial = PhysicsPose2D::at(Vec2::new(5., 6.));
        let body = world.create_body(Default::default(), initial)?;
        world.set_body_enabled(body, false)?;
        assert_eq!(
            world.body_aabb(body)?,
            PhysicsBounds2D::new(initial.position, initial.position)
        );
        world.create_shape(body, PhysicsGeometry2D::circle(Vec2::ZERO, 1.)?, 1.)?;
        assert_eq!(
            world.body_aabb(body)?,
            PhysicsBounds2D::new(Vec2::ZERO, Vec2::ZERO)
        );
        world.set_velocity(body, Vec2::X * 10., 0.)?;
        world.step(0.1);
        assert_eq!(world.pose(body)?, initial);
        assert!(world
            .query()
            .overlap_point(initial.position, Default::default())
            .is_empty());
        world.set_body_enabled(body, true)?;
        assert_eq!(world.velocity(body)?, (Vec2::ZERO, 0.));
        world.step(0.1);
        assert_eq!(world.pose(body)?, initial);
        world.set_velocity(body, Vec2::X * 10., 0.)?;
        world.step(0.1);
        let pose = world.pose(body)?;
        assert!(pose.position.abs_diff_eq(Vec2::splat(6.), 1e-5));
        world.set_body_enabled(body, false)?;
        world.create_shape(body, PhysicsGeometry2D::circle(Vec2::Y * 3., 1.)?, 1.)?;
        let cached = world.body_aabb(body)?;
        assert!(cached.min.abs_diff_eq(Vec2::ZERO, 1e-5));
        assert!(cached.max.abs_diff_eq(Vec2::splat(7.), 1e-5));
        world.step(0.1);
        assert_eq!(cached, world.body_aabb(body)?);
        world.set_pose(body, pose)?;
        assert!(world
            .body_aabb(body)?
            .max
            .abs_diff_eq(Vec2::new(7.02, 10.02), 1e-5));
        world.set_body_enabled(body, true)?;
        assert_eq!(
            world
                .query()
                .overlap_point(pose.position, Default::default()),
            [body.entity]
        );
        Ok(())
    }

    #[test]
    fn disabling_continuous_collision_retains_discrete_contacts_and_margin() -> Result<()> {
        for (continuous, speed) in [(true, 80.), (false, 80.), (false, 38.)] {
            let mut world = PhysicsWorld2D::new();
            world.set_gravity(Vec2::ZERO)?;
            world.set_continuous_allowed(continuous);
            let wall = world.create_body(
                Rigidbody2D {
                    body_type: BodyType2D::Static,
                    ..Default::default()
                },
                PhysicsPose2D::at(Vec2::X * 4.),
            )?;
            let body = world.create_body(Default::default(), Default::default())?;
            for h in [wall, body] {
                world.create_shape(h, PhysicsGeometry2D::circle(Vec2::ZERO, 0.5)?, 1.)?;
            }
            world.set_velocity(body, Vec2::X * speed, 0.)?;
            world.step(0.1);
            let x = world.pose(body)?.position.x;
            if continuous || speed == 38. {
                assert!(x <= 3.01, "collision at {x}");
            } else {
                assert!((x - 8.).abs() < 1e-5);
            }
            assert!((world.body_aabb(body)?.max.y - 0.52).abs() < 1e-5);
        }
        Ok(())
    }

    #[test]
    fn narrow_shapes_use_a_minimum_travel_threshold() -> Result<()> {
        let mut world = PhysicsWorld2D::new();
        world.set_gravity(Vec2::ZERO)?;
        for (shape, half_height, threshold_speed) in [
            (PhysicsGeometry2D::segment(-Vec2::X, Vec2::X)?, 0., 0.05),
            (PhysicsGeometry2D::circle(Vec2::ZERO, 0.001)?, 0.001, 0.05),
            (
                PhysicsGeometry2D::capsule(-Vec2::X, Vec2::X, 0.25)?,
                0.25,
                1.25,
            ),
            (
                PhysicsGeometry2D::rectangle(Vec2::new(1., 0.25))?,
                0.25,
                1.25,
            ),
        ] {
            let body = world.create_body(Default::default(), Default::default())?;
            world.create_shape(body, shape, 1.)?;
            for (factor, margin) in [(0.99, 0.02), (1., 0.02), (1.01, 0.)] {
                world.set_velocity(body, Vec2::X * (threshold_speed * factor), 0.)?;
                world.step(0.1);
                assert!((world.body_aabb(body)?.max.y - half_height - margin).abs() < 1e-5);
            }
            world.destroy_body(body)?;
        }
        Ok(())
    }

    #[test]
    fn fast_bounds_follow_native_threshold_and_fixture_lifecycle() -> Result<()> {
        let mut world = PhysicsWorld2D::new();
        world.set_gravity(Vec2::ZERO)?;
        for radius in [0.1, 0.5, 1., 2.] {
            for factor in [4.99, 5., 5.01, 10.] {
                let body = world.create_body(Default::default(), Default::default())?;
                world.create_shape(body, PhysicsGeometry2D::circle(Vec2::ZERO, radius)?, 1.)?;
                world.set_velocity(body, Vec2::X * (factor * radius), 0.)?;
                world.step(0.1);
                let bounds = world.body_aabb(body)?;
                let margin = if factor > 5. { 0. } else { 0.02 };
                assert!(
                    (bounds.max.y - radius - margin).abs() < 1e-5,
                    "{radius} {factor} {bounds:?}"
                );
                world.destroy_body(body)?;
            }
        }
        let body = world.create_body(Default::default(), Default::default())?;
        world.create_shape(body, PhysicsGeometry2D::circle(Vec2::ZERO, 1.)?, 1.)?;
        for degrees in [90_f32, 285., 290., 600.] {
            world.set_velocity(body, Vec2::ZERO, degrees.to_radians())?;
            world.step(0.1);
            let margin = if degrees < 290. { 0.02 } else { 0. };
            assert!((world.body_aabb(body)?.max.y - 1. - margin).abs() < 1e-5);
        }
        world.set_pose(body, Default::default())?;
        world.set_velocity(body, Vec2::X * 8., 0.)?;
        world.step(0.1);
        let added = world.create_shape(body, PhysicsGeometry2D::circle(Vec2::Y * 3., 0.25)?, 1.)?;
        let bounds = world.body_aabb(body)?;
        assert!(bounds.min.abs_diff_eq(Vec2::new(-0.2, -1.), 1e-5));
        assert!(bounds.max.abs_diff_eq(Vec2::new(1.8, 3.27), 1e-5));
        world.set_velocity(body, Vec2::ZERO, 0.)?;
        assert_eq!(bounds, world.body_aabb(body)?);
        world.step(0.1);
        assert!(world
            .body_aabb(body)?
            .min
            .abs_diff_eq(Vec2::new(-0.22, -1.02), 1e-5));
        world.set_velocity(body, Vec2::X * 8., 0.)?;
        world.step(0.1);
        assert!((world.body_aabb(body)?.max.y - 3.25).abs() < 1e-5);
        world.set_pose(body, PhysicsPose2D::at(Vec2::new(1.6, 1.)))?;
        assert!((world.body_aabb(body)?.max.y - 4.27).abs() < 1e-5);
        world.destroy_shape(added)?;
        assert!((world.body_aabb(body)?.max.y - 2.02).abs() < 1e-5);
        Ok(())
    }
}
