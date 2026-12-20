mod factories;
use super::*;
use allocator_api2::{alloc::Allocator, vec::Vec as AllocVec};
use transform_events::SceneTransformWriteMode2D;

#[derive(Clone, Copy, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct BodyConstraints2D {
    pub position_x: bool,
    pub position_y: bool,
    pub rotation: bool,
}
impl BodyConstraints2D {
    pub(crate) fn free_axes(self) -> Vec2 {
        Vec2::new(
            if self.position_x { 0. } else { 1. },
            if self.position_y { 0. } else { 1. },
        )
    }
}
/// Damping coefficients in inverse seconds. Angular velocities are in radians per second.
#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct BodyIntegration2D {
    pub linear_damping: f32,
    pub angular_damping: f32,
    pub fast_rotation_allowed: bool,
    pub fast_collisions_allowed: bool,
    pub contact_recycling_allowed: bool,
    pub world_drawing: bool,
    pub constraints: BodyConstraints2D,
}
impl Default for BodyIntegration2D {
    fn default() -> Self {
        Self {
            linear_damping: 0.,
            angular_damping: 0.,
            fast_rotation_allowed: false,
            fast_collisions_allowed: false,
            contact_recycling_allowed: true,
            world_drawing: true,
            constraints: Default::default(),
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct PhysicsBodyDefinition2D {
    pub body: Rigidbody2D,
    pub pose: PhysicsPose2D,
    pub angular_velocity: f32,
    pub sleep_threshold: f32,
    pub collision_threshold: f32,
    pub enabled: bool,
    pub awake: bool,
    pub sleeping_allowed: bool,
    pub transform_write_mode: SceneTransformWriteMode2D,
    pub material: Option<PhysicsMaterial2D>,
    pub integration: BodyIntegration2D,
}

impl Default for PhysicsBodyDefinition2D {
    fn default() -> Self {
        Self {
            body: Rigidbody2D {
                body_type: BodyType2D::Static,
                ..Default::default()
            },
            pose: Default::default(),
            angular_velocity: 0.,
            sleep_threshold: 0.05,
            collision_threshold: 0.5,
            enabled: true,
            awake: true,
            sleeping_allowed: true,
            transform_write_mode: SceneTransformWriteMode2D::Off,
            material: None,
            integration: Default::default(),
        }
    }
}

impl PhysicsBodyDefinition2D {
    /// Selects the saved project definition or the engine's factory values.
    pub fn from_project(root: &std::path::Path, use_settings: bool) -> Result<Self> {
        if use_settings {
            Ok(
                crate::physics::defaults::PhysicsDefaults2D::from_project(root, true)?
                    .body_definition(),
            )
        } else {
            Ok(Self::default())
        }
    }

    pub(crate) fn validate(&self) -> Result<()> {
        self.body.validate()?;
        ensure!(
            self.integration.linear_damping.is_finite()
                && self.integration.linear_damping >= 0.
                && self.integration.angular_damping.is_finite()
                && self.integration.angular_damping >= 0.,
            "Invalid body damping"
        );
        ensure!(
            self.pose.position.is_finite() && self.pose.radians.is_finite(),
            "Invalid body pose"
        );
        ensure!(
            self.angular_velocity.is_finite(),
            "Invalid angular velocity"
        );
        ensure!(
            self.sleep_threshold.is_finite() && self.sleep_threshold >= 0.,
            "Invalid sleep threshold"
        );
        ensure!(
            (0. ..=1.).contains(&self.collision_threshold),
            "Invalid collision threshold"
        );
        if let Some(material) = self.material {
            material.validate()?;
        }
        Ok(())
    }
}

impl PhysicsWorld2D {
    pub fn collision_threshold(&self, body: PhysicsBodyHandle) -> Result<f32> {
        Ok(self
            .world
            .get::<&contacts::CollisionThreshold>(self.entity(body)?)
            .map_or(0.5, |value| value.0))
    }
    pub fn set_collision_threshold(&mut self, body: PhysicsBodyHandle, value: f32) -> Result<()> {
        ensure!((0. ..=1.).contains(&value), "Invalid collision threshold");
        self.world
            .insert_one(self.entity(body)?, contacts::CollisionThreshold(value))?;
        Ok(())
    }
    pub fn body_awake(&self, body: PhysicsBodyHandle) -> Result<bool> {
        let entity = self.entity(body)?;
        Ok(self.body_enabled(body)?
            && self.world.get::<&Rigidbody2D>(entity)?.body_type != BodyType2D::Static
            && !self.world.get::<&BodySleep2D>(entity)?.is_sleeping())
    }
    pub fn create_default_body(&mut self) -> Result<PhysicsBodyHandle> {
        self.create_defined_body(self.default_body)
    }

    pub fn set_body_awake(&mut self, body: PhysicsBodyHandle, awake: bool) -> Result<()> {
        let entity = self.entity(body)?;
        let kind = self.world.get::<&Rigidbody2D>(entity)?.body_type;
        if !self.body_enabled(body)? || kind == BodyType2D::Static {
            return Ok(());
        }
        if awake || !self.options.sleeping_allowed {
            self.world.get::<&mut BodySleep2D>(entity)?.wake();
        } else {
            self.set_velocity(body, Vec2::ZERO, 0.)?;
            self.clear_forces(body)?;
            let mut state = self.world.get::<&mut BodySleep2D>(entity)?;
            state.quiet = 0.5;
            state.forced = true;
        }
        Ok(())
    }
    pub fn set_body_sleeping_allowed(
        &mut self,
        body: PhysicsBodyHandle,
        allowed: bool,
    ) -> Result<()> {
        let entity = self.entity(body)?;
        self.world
            .get::<&mut BodySleep2D>(entity)?
            .auto_sleep_disabled = !allowed;
        if !allowed {
            self.set_body_awake(body, true)?;
        }
        Ok(())
    }
    pub fn create_defined_body(
        &mut self,
        def: PhysicsBodyDefinition2D,
    ) -> Result<PhysicsBodyHandle> {
        def.validate()?;
        let mut rb = def.body;
        let awake = def.awake || !def.sleeping_allowed || !self.options.sleeping_allowed;
        if !def.enabled || !awake || rb.body_type == BodyType2D::Static {
            rb.initial_velocity = Vec2::ZERO;
        }
        let body = self.create_body(rb, def.pose)?;
        self.world.insert_one(body.entity, def.integration)?;
        self.set_mass_frame(body, 0., Vec2::ZERO, 0.)?;
        self.world
            .get::<&mut CollisionSettings2D>(body.entity)?
            .lock_rotation = def.integration.constraints.rotation;
        self.set_collision_threshold(body, def.collision_threshold)?;
        self.set_sleep_threshold(body, def.sleep_threshold)?;
        self.set_body_sleeping_allowed(body, def.sleeping_allowed)?;
        self.set_body_transform_write_mode(body, def.transform_write_mode)?;
        if let Some(material) = def.material {
            self.set_surface_material(body, material)?;
        }
        if !def.enabled {
            self.set_body_enabled(body, false)?;
        } else if !awake {
            self.set_body_awake(body, false)?;
        } else if rb.body_type != BodyType2D::Static {
            self.set_velocity(body, rb.initial_velocity, def.angular_velocity)?;
        }
        Ok(body)
    }
    pub fn create_defined_bodies_in<A: Allocator>(
        &mut self,
        definitions: &[PhysicsBodyDefinition2D],
        allocator: A,
    ) -> Result<AllocVec<PhysicsBodyHandle, A>> {
        for def in definitions {
            def.validate()?;
        }
        let mut result = AllocVec::new_in(allocator);
        result
            .try_reserve_exact(definitions.len())
            .map_err(|_| anyhow::anyhow!("Cannot allocate body handles"))?;
        for &def in definitions {
            result.push(self.create_defined_body(def)?);
        }
        Ok(result)
    }
    pub fn create_repeated_bodies_in<A: Allocator>(
        &mut self,
        definition: PhysicsBodyDefinition2D,
        count: i32,
        allocator: A,
    ) -> Result<AllocVec<PhysicsBodyHandle, A>> {
        let mut result = AllocVec::new_in(allocator);
        if count <= 0 {
            return Ok(result);
        }
        definition.validate()?;
        result
            .try_reserve_exact(count as usize)
            .map_err(|_| anyhow::anyhow!("Cannot allocate body handles"))?;
        for _ in 0..count {
            result.push(self.create_defined_body(definition)?);
        }
        Ok(result)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn fast_circle_hits_only_the_front_of_a_stationary_chain_segment() -> Result<()> {
        use crate::physics::chain_segment::ChainSegment2D;
        for side in [-1., 1.] {
            for omega in [0., 450_f32.to_radians()] {
                for y in [-0.8, -0.5, -0.3, 0., 0.3, 0.5, 0.8, 1., 1.3] {
                    let mut world = PhysicsWorld2D::new();
                    world.set_gravity(Vec2::ZERO)?;
                    let body = world.create_defined_body(PhysicsBodyDefinition2D {
                        body: Rigidbody2D {
                            body_type: BodyType2D::Dynamic,
                            ..Default::default()
                        },
                        ..Default::default()
                    })?;
                    world.set_circle(body, Vec2::ZERO, 0.15)?;
                    world.set_velocity(body, Vec2::X * 60., omega)?;
                    let obstacle = world.create_default_body()?;
                    world.set_pose(obstacle, PhysicsPose2D::at(Vec2::new(4., y)))?;
                    let v = Vec2::Y * side;
                    let edge = ChainSegment2D::new(-2. * v, -v, v, 2. * v)?;
                    world.create_chain_segment(obstacle, edge, None)?;
                    world.step(0.1);
                    let hit = side < 0. && y <= 1.;
                    let x = if hit { 3.855 } else { 6. };
                    let angle = if omega == 0. {
                        0.
                    } else if hit {
                        0.4311095
                    } else {
                        0.66577363
                    };
                    let actual = world.pose(body)?;
                    assert!(
                        (actual.position.x - x).abs() < 1e-4
                            && (actual.radians - angle).abs() < 1e-4,
                        "{side} {omega} {y} {actual:?}"
                    );
                }
            }
        }
        Ok(())
    }

    #[test]
    fn rotating_impacts_follow_center_of_mass_and_stop_at_contact() -> Result<()> {
        use crate::physics::geometry::PhysicsGeometry2D as G;
        let mut failures = Vec::new();
        let data = include_str!("testdata/unity_rotating_impacts.txt");
        // Obstacle and mover types, speed, degrees/s, target position, then
        // position, angle (radians), horizontal speed and degrees/s after 0.1s.
        assert_eq!(data.lines().count(), 1458);
        for row in data.lines() {
            let (target, fields) = row.split_once(' ').unwrap();
            let f: Vec<f32> = fields
                .split_ascii_whitespace()
                .map(|s| s.parse().unwrap())
                .collect();
            let mut world = PhysicsWorld2D::new();
            world.set_gravity(Vec2::ZERO)?;
            let body = world.create_defined_body(PhysicsBodyDefinition2D {
                body: Rigidbody2D {
                    body_type: BodyType2D::Dynamic,
                    ..Default::default()
                },
                ..Default::default()
            })?;
            let u = Vec2::X * 1.5;
            let shapes = match f[0] as u32 {
                0 => vec![G::circle(u, 0.15)?, G::circle(-u, 0.15)?],
                1 => vec![G::capsule(-u, u, 0.15)?],
                2 => vec![G::rectangle(Vec2::new(1.65, 0.15))?],
                3 => vec![G::circle(u, 0.15)?],
                4 => vec![G::segment(-u, u)?],
                5 => {
                    let edge =
                        crate::physics::chain_segment::ChainSegment2D::new(-2. * u, -u, u, 2. * u)?;
                    world.create_chain_segment(body, edge, None)?;
                    vec![]
                }
                _ => unreachable!(),
            };
            for shape in shapes {
                world.create_default_shape(body, shape)?;
            }
            let obstacle = world.create_default_body()?;
            world.set_pose(obstacle, PhysicsPose2D::at(Vec2::new(f[3], f[4])))?;
            let shape = match target {
                "0" => G::circle(Vec2::ZERO, 0.12)?,
                "1" => G::rectangle(Vec2::splat(0.12))?,
                "2" => G::capsule(-Vec2::Y * 0.07, Vec2::Y * 0.07, 0.05)?,
                "3" => G::segment(-Vec2::Y * 0.12, Vec2::Y * 0.12)?,
                _ => unreachable!(),
            };
            world.create_default_shape(obstacle, shape)?;
            world.set_velocity(body, Vec2::X * f[1], f[2].to_radians())?;
            world.step(0.1);
            let pose = world.pose(body)?;
            let (v, w) = world.velocity(body)?;
            if !pose.position.abs_diff_eq(Vec2::new(f[5], f[6]), 0.002)
                || (pose.radians - f[7]).abs() > 0.002
                || (v.x - f[8]).abs() > 1e-4
                || (w - f[9].to_radians()).abs() > 1e-4
            {
                let contacts=world.shape_contacts(world.shapes(body)?[0])?;
                let details:Vec<_>=contacts.iter().map(|c|(c.manifold.normal,c.details.active_points().iter().map(|p|(p.point,p.separation)).collect::<Vec<_>>())).collect();
                failures.push(format!("{row} -> {pose:?} {v:?} {w} {details:?}"));
            }
        }
        assert!(
            failures.is_empty(),
            "{} failures\n{}",
            failures.len(),
            failures.join("\n")
        );
        Ok(())
    }

    #[test]
    fn fast_sweeps_respect_rounded_corners_and_polygon_separation() -> Result<()> {
        for source_box in [false, true] {
            for target_box in [false, true] {
                let expected = match (source_box, target_box) {
                    (true, true) => [2.995; 4],
                    (false, false) => [3.005, 3.246651, 3.620981, 8.],
                    _ => [3.005, 3.028247, 3.237394, 8.],
                };
                for (offset, x) in [0., 0.65, 0.92, 0.999].into_iter().zip(expected) {
                    let mut world = PhysicsWorld2D::new();
                    world.set_gravity(Vec2::ZERO)?;
                    let a = world.create_defined_body(PhysicsBodyDefinition2D {
                        body: Rigidbody2D {
                            body_type: BodyType2D::Dynamic,
                            initial_velocity: Vec2::X * 80.,
                            ..Default::default()
                        },
                        ..Default::default()
                    })?;
                    let b = world.create_default_body()?;
                    world.set_pose(
                        b,
                        PhysicsPose2D {
                            position: Vec2::new(4., offset),
                            radians: 0.,
                        },
                    )?;
                    for (body, is_box) in [(a, source_box), (b, target_box)] {
                        if is_box {
                            world.set_box(body, Vec2::splat(0.5))?;
                        } else {
                            world.set_circle(body, Vec2::ZERO, 0.5)?;
                        }
                    }
                    world.step(0.1);
                    let actual = world.pose(a)?.position.x;
                    assert!(
                        (actual - x).abs() < 0.0015,
                        "{source_box} {target_box} {offset}: {actual} vs {x}"
                    );
                }
            }
        }
        Ok(())
    }

    #[test]
    fn fast_collision_pairs_match_native_circle_sweeps() -> Result<()> {
        for target_kind in [
            BodyType2D::Dynamic,
            BodyType2D::Kinematic,
            BodyType2D::Static,
        ] {
            for source_flag in [false, true] {
                for target_flag in [false, true] {
                    let mut world = PhysicsWorld2D::new();
                    world.set_gravity(Vec2::ZERO)?;
                    let mut create = |kind, x, speed, fast| -> Result<_> {
                        let body = world.create_defined_body(PhysicsBodyDefinition2D {
                            body: Rigidbody2D {
                                body_type: kind,
                                initial_velocity: Vec2::X * speed,
                                ..Default::default()
                            },
                            pose: PhysicsPose2D {
                                position: Vec2::X * x,
                                radians: 0.,
                            },
                            integration: BodyIntegration2D {
                                fast_collisions_allowed: fast,
                                ..Default::default()
                            },
                            ..Default::default()
                        })?;
                        world.set_circle(body, Vec2::ZERO, 0.5)?;
                        Ok(body)
                    };
                    let a = create(BodyType2D::Dynamic, 0., 80., source_flag)?;
                    let b = create(target_kind, 4., 0., target_flag)?;
                    world.step(0.1);
                    let hit = !target_flag && (source_flag || target_kind == BodyType2D::Static);
                    let expected = if hit { 3.005 } else { 8. };
                    assert!(
                        (world.pose(a)?.position.x - expected).abs() < 0.0001,
                        "{source_flag} {target_flag} {target_kind:?}: {:?}",
                        world.pose(a)?
                    );
                    assert_eq!(world.pose(b)?.position.x, 4.);
                    assert_eq!(world.velocity(a)?.0.x, 80.);
                    world.step(0.1);
                    let speeds = if !hit {
                        (80., 0.)
                    } else if target_kind == BodyType2D::Dynamic {
                        (40., 40.)
                    } else {
                        (0., 0.)
                    };
                    assert_eq!((world.velocity(a)?.0.x, world.velocity(b)?.0.x), speeds);

                    if source_flag && !target_flag && target_kind != BodyType2D::Static {
                        for target_speed in [-10., 10., 20.] {
                            world.set_pose(a, PhysicsPose2D::default())?;
                            world.set_pose(
                                b,
                                PhysicsPose2D {
                                    position: Vec2::X * 4.,
                                    radians: 0.,
                                },
                            )?;
                            world.set_velocity(a, Vec2::X * 80., 0.)?;
                            world.set_velocity(b, Vec2::X * target_speed, 0.)?;
                            world.step(0.1);
                            let expected = 3.005 + 0.1 * target_speed;
                            assert!((world.pose(a)?.position.x - expected).abs() < 0.0001);
                        }
                    }
                }
            }
        }
        Ok(())
    }

    #[test]
    fn body_constraints_project_each_axis_during_integration() -> Result<()> {
        for kind in [BodyType2D::Dynamic, BodyType2D::Kinematic] {
            for mask in 0..8 {
                let mut world = PhysicsWorld2D::new();
                world.set_gravity(-Vec2::Y * 10.)?;
                let locks = BodyConstraints2D {
                    position_x: mask & 1 != 0,
                    position_y: mask & 2 != 0,
                    rotation: mask & 4 != 0,
                };
                let w = 25_f32.to_radians();
                let v = Vec2::new(3., 5.);
                let b = world.create_defined_body(PhysicsBodyDefinition2D {
                    body: Rigidbody2D {
                        body_type: kind,
                        initial_velocity: v,
                        ..Default::default()
                    },
                    angular_velocity: w,
                    integration: BodyIntegration2D {
                        constraints: locks,
                        ..Default::default()
                    },
                    ..Default::default()
                })?;
                world.set_circle(b, Vec2::ZERO, 1.)?;
                assert_eq!(world.velocity(b)?, (v, w));
                world.step(0.1);
                let expected = (v - if kind == BodyType2D::Dynamic {
                    Vec2::Y
                } else {
                    Vec2::ZERO
                }) * locks.free_axes();
                assert!(world.pose(b)?.position.abs_diff_eq(0.1 * expected, 1e-5));
                assert_eq!(
                    world.velocity(b)?,
                    (expected, if locks.rotation { 0. } else { w })
                );
            }
        }
        Ok(())
    }

    #[test]
    fn damping_and_rotation_match_one_native_solver_substep() -> Result<()> {
        for kind in [BodyType2D::Dynamic, BodyType2D::Kinematic] {
            for (damp, x, vx, omega, angle) in [
                (0., 1., 10., 100., 0.172793),
                (2., 0.833333, 8.333333, 83.333340, 0.144431),
                (10., 0.5, 5., 50., 0.087046),
            ] {
                let mut world = PhysicsWorld2D::new();
                world.set_gravity(-Vec2::Y * 10.)?;
                let b = world.create_defined_body(PhysicsBodyDefinition2D {
                    body: Rigidbody2D {
                        body_type: kind,
                        initial_velocity: Vec2::X * 10.,
                        ..Default::default()
                    },
                    angular_velocity: 100_f32.to_radians(),
                    integration: BodyIntegration2D {
                        linear_damping: damp,
                        angular_damping: damp,
                        ..Default::default()
                    },
                    ..Default::default()
                })?;
                world.set_circle(b, Vec2::ZERO, 1.)?;
                world.step(0.1);
                let (linear, angular) = world.velocity(b)?;
                let y = if kind == BodyType2D::Dynamic { -1. } else { 0. };
                assert!(linear.abs_diff_eq(Vec2::new(vx, y), 1e-5));
                assert!(
                    world
                        .pose(b)?
                        .position
                        .abs_diff_eq(Vec2::new(x, 0.1 * y), 1e-5)
                );
                assert!((angular.to_degrees() - omega).abs() < 2e-5);
                assert!((world.pose(b)?.radians - angle).abs() < 1e-5);
            }
        }
        for (fast, expected_speed, angle) in [(true, 900., 1.003884), (false, 450., 0.665774)] {
            let mut world = PhysicsWorld2D::new();
            let b = world.create_defined_body(PhysicsBodyDefinition2D {
                body: Rigidbody2D::default(),
                angular_velocity: 900_f32.to_radians(),
                integration: BodyIntegration2D {
                    fast_rotation_allowed: fast,
                    ..Default::default()
                },
                ..Default::default()
            })?;
            world.step(0.1);
            assert!((world.velocity(b)?.1.to_degrees() - expected_speed).abs() < 0.001);
            assert!((world.pose(b)?.radians - angle).abs() < 1e-5);
        }
        Ok(())
    }

    #[test]
    fn sleep_permission_controls_resting_bodies_and_explicit_sleep_still_works() -> Result<()> {
        for allowed in [true, false] {
            let mut world = PhysicsWorld2D::new();
            world.set_gravity(Vec2::ZERO)?;
            let b = world.create_defined_body(PhysicsBodyDefinition2D {
                body: Rigidbody2D::default(),
                awake: false,
                sleeping_allowed: allowed,
                ..Default::default()
            })?;
            assert_eq!(world.body_awake(b)?, !allowed);
            world.set_body_awake(b, false)?;
            assert!(!world.body_awake(b)?);
            world.set_body_awake(b, true)?;
            for _ in 0..80 {
                world.step(0.02);
            }
            assert_eq!(world.body_awake(b)?, !allowed);
        }
        Ok(())
    }
    #[test]
    fn factories_apply_native_initial_states_and_use_the_callers_allocator() -> Result<()> {
        let mut world = PhysicsWorld2D::new();
        let base = world.create_default_body()?;
        assert_eq!(
            world.world.get::<&Rigidbody2D>(base.entity)?.body_type,
            BodyType2D::Static
        );
        assert!(world.body_enabled(base)?);
        assert!(!world.body_awake(base)?);
        assert_eq!(
            world.body_transform_write_mode(base)?,
            SceneTransformWriteMode2D::Off
        );
        let mut defs = Vec::new();
        for body_type in [
            BodyType2D::Static,
            BodyType2D::Dynamic,
            BodyType2D::Kinematic,
        ] {
            for awake in [false, true] {
                for enabled in [false, true] {
                    defs.push(PhysicsBodyDefinition2D {
                        body: Rigidbody2D {
                            body_type,
                            initial_velocity: Vec2::X * 3.,
                            ..Default::default()
                        },
                        pose: PhysicsPose2D::at(Vec2::Y * defs.len() as f32),
                        angular_velocity: 25_f32.to_radians(),
                        awake,
                        enabled,
                        transform_write_mode: SceneTransformWriteMode2D::Slow3D,
                        ..Default::default()
                    });
                }
            }
        }
        let label = crate::memory::MemoryLabel::new("body definitions");
        let bodies = world.create_defined_bodies_in(&defs, &label)?;
        assert_eq!(bodies.len(), 12);
        for (&b, d) in bodies.iter().zip(&defs) {
            let moving = d.awake && d.enabled && d.body.body_type != BodyType2D::Static;
            assert_eq!(world.body_awake(b)?, moving);
            assert_eq!(world.body_enabled(b)?, d.enabled);
            assert_eq!(world.pose(b)?, d.pose);
            assert_eq!(
                world.velocity(b)?,
                if moving {
                    (Vec2::X * 3., d.angular_velocity)
                } else {
                    (Vec2::ZERO, 0.)
                }
            );
            assert_eq!(
                world.body_transform_write_mode(b)?,
                SceneTransformWriteMode2D::Slow3D
            );
        }
        drop(bodies);
        for count in [-1, 0, 1, 3] {
            assert_eq!(
                world
                    .create_repeated_bodies_in(defs[0], count, &label)?
                    .len(),
                count.max(0) as usize
            );
        }
        assert_eq!(label.reserved_bytes(), 0);
        let before = world.bodies();
        let invalid = PhysicsBodyDefinition2D {
            collision_threshold: 2.,
            ..defs[0]
        };
        assert!(
            world
                .create_defined_bodies_in(&[defs[0], invalid], &label)
                .is_err()
        );
        assert_eq!(before, world.bodies());
        Ok(())
    }

    #[test]
    fn collision_threshold_sets_fast_motion_distance_including_the_minimum_slop() -> Result<()> {
        let mut world = PhysicsWorld2D::new();
        world.set_gravity(Vec2::ZERO)?;
        for (r, speed, threshold, tight) in [
            (1., 3., 0., true),
            (1., 3., 0.25, true),
            (1., 3., 0.5, false),
            (1., 3., 1., false),
            (0.001, 0.026, 0., false),
            (0.001, 0.051, 1., true),
        ] {
            let body = world.create_body(Default::default(), Default::default())?;
            world.set_collision_threshold(body, threshold)?;
            assert!(world.set_collision_threshold(body, 2.).is_err());
            assert_eq!(world.collision_threshold(body)?, threshold);
            world.create_shape(
                body,
                geometry::PhysicsGeometry2D::circle(Vec2::ZERO, r)?,
                1.,
            )?;
            world.set_velocity(body, Vec2::X * speed, 0.)?;
            world.step(0.1);
            let margin = if tight { 0. } else { 0.02 };
            assert!((world.body_aabb(body)?.max.y - r - margin).abs() < 1e-5);
            world.destroy_body(body)?;
        }
        Ok(())
    }
}
