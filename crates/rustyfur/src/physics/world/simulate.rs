use super::*;
impl PhysicsWorld2D {
    /// Integrates the configured substeps under a single pair of world events.
    /// Zero time refreshes overlaps without consuming queued loads.
    pub fn simulate(&mut self, dt: f32) -> Result<()> {
        ensure!(dt.is_finite() && dt >= 0., "Invalid simulation duration");
        self.advance(dt, self.options.simulation_sub_steps);
        Ok(())
    }
    /// Runs each borrowed world once. Rust's exclusive borrows prevent duplicates.
    pub fn simulate_batch(worlds: &mut [&mut PhysicsWorld2D], dt: f32) -> Result<()> {
        ensure!(dt.is_finite() && dt >= 0., "Invalid simulation duration");
        for w in worlds {
            w.simulate(dt)?;
        }
        Ok(())
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn last_substep_controls_motor_reactions_and_thresholds() -> Result<()> {
        use super::joints::*;
        let mut matched = [0; 4];
        for (kind, rows) in [
            include_str!("unity_hinge_substeps.txt"),
            include_str!("unity_wheel_substeps.txt"),
            include_str!("unity_slider_substeps.txt"),
            include_str!("unity_distance_substeps.txt"),
        ]
        .into_iter()
        .enumerate()
        {
            for row in rows.lines() {
                let v: Vec<f32> = row.split_whitespace().map(|n| n.parse().unwrap()).collect();
                let mut d = events::PhysicsWorldDefinition2D::default();
                d.gravity = Vec2::ZERO;
                d.options.simulation_sub_steps = v[0] as u32;
                let mut w = PhysicsWorld2D::create_with_definition(d)?;
                let moving = PhysicsBodyDefinition2D {
                    body: Rigidbody2D::default(),
                    ..Default::default()
                };
                let a = if v[1] == 0. {
                    w.create_default_body()?
                } else {
                    w.create_defined_body(moving.clone())?
                };
                let b = w.create_defined_body(moving)?;
                if kind == 3 {
                    w.set_pose(b, PhysicsPose2D::at(Vec2::X))?;
                }
                for body in [a, b] {
                    w.create_default_shape(
                        body,
                        geometry::PhysicsGeometry2D::circle(Vec2::ZERO, 0.5)?,
                    )?;
                }
                let common = JointSettings2D {
                    body_a: Some(a),
                    body_b: Some(b),
                    force_threshold: 0.3,
                    torque_threshold: 0.3,
                    ..Default::default()
                };
                let h = match kind {
                    0 => w.create_defined_joint(PhysicsHingeJointDefinition2D {
                        common,
                        enable_motor: true,
                        max_motor_torque: v[2],
                        motor_speed: v[3],
                        ..Default::default()
                    })?,
                    1 => w.create_defined_joint(PhysicsWheelJointDefinition2D {
                        common,
                        enable_motor: true,
                        max_motor_torque: v[2],
                        motor_speed: v[3],
                        ..Default::default()
                    })?,
                    2 => w.create_defined_joint(PhysicsSliderJointDefinition2D {
                        common,
                        enable_motor: true,
                        max_motor_force: v[2],
                        motor_speed: v[3],
                        ..Default::default()
                    })?,
                    _ => w.create_defined_joint(PhysicsDistanceJointDefinition2D {
                        common,
                        enable_spring: true,
                        spring_frequency: 0.,
                        enable_motor: true,
                        max_motor_force: v[2],
                        motor_speed: v[3],
                        ..Default::default()
                    })?,
                };
                let dt = 1. / 60.;
                w.simulate(dt)?;
                let r = w.joint_reaction(h).unwrap();
                let sub = dt / v[0];
                let got = if kind < 2 {
                    [
                        w.velocity(a)?.1.to_degrees(),
                        w.velocity(b)?.1.to_degrees(),
                        w.pose(a)?.radians,
                        w.pose(b)?.radians,
                        -r.motor_torque(sub).unwrap(),
                        r.get_reaction_torque(sub).unwrap(),
                    ]
                } else {
                    [
                        w.velocity(a)?.0.x,
                        w.velocity(b)?.0.x,
                        w.pose(a)?.position.x,
                        w.pose(b)?.position.x,
                        -r.motor_force(sub).unwrap(),
                        -r.force(sub).unwrap().x,
                    ]
                };
                if got.iter().zip(&v[4..]).all(|(a, b)| (a - b).abs() < 0.0001)
                    && w.joint_threshold_events().len() == usize::from(v[9].abs() > 0.3)
                {
                    matched[kind] += 1;
                } else {
                    println!(
                        "motor mismatch {kind} {row} => {got:?}, events {:?}",
                        w.joint_threshold_events()
                    );
                }
            }
        }
        assert_eq!(matched, [72; 4]);
        Ok(())
    }
    #[test]
    fn mixed_shape_contact_snapshots_and_motion() -> Result<()> {
        use allocator_api2::alloc::Global;
        use geometry::PhysicsGeometry2D as G;
        let mut geometry_matches = [0; 9];
        let mut motion_matches = [0; 9];
        for row in include_str!("unity_mixed_approach.txt").lines() {
            let v: Vec<f32> = row.split_whitespace().map(|n| n.parse().unwrap()).collect();
            let mut d = events::PhysicsWorldDefinition2D::default();
            d.gravity = Vec2::ZERO;
            d.options.simulation_sub_steps = v[0] as u32;
            let mut w = PhysicsWorld2D::create_with_definition(d)?;
            let a = w.create_default_body()?;
            let b = w.create_defined_body(PhysicsBodyDefinition2D {
                pose: PhysicsPose2D::at(Vec2::X * (1. + v[1])),
                body: Rigidbody2D {
                    body_type: BodyType2D::Dynamic,
                    initial_velocity: -Vec2::X,
                    ..Default::default()
                },
                angular_velocity: v[2].to_radians(),
                ..Default::default()
            })?;
            let geom = |kind: f32| match kind as usize {
                0 => G::circle(Vec2::ZERO, 0.5),
                1 => G::rectangle(Vec2::splat(0.5)),
                _ => G::capsule(Vec2::NEG_Y * 0.5, Vec2::Y * 0.5, 0.5),
            };
            w.create_default_shape(a, geom(v[3])?)?;
            let shape = w.create_default_shape(b, geom(v[4])?)?;
            w.simulate(1. / 60.)?;
            let body = w.body_contacts_in(b, Global)?;
            assert_eq!(
                body.as_slice(),
                w.shape_contacts_in(shape, Global)?.as_slice()
            );
            assert_eq!(body.len(), 1);
            let m = body[0].details;
            let mut got = vec![
                w.pose(b)?.position.x,
                w.velocity(b)?.0.x,
                w.velocity(b)?.1.to_degrees(),
                m.normal.x,
                m.normal.y,
            ];
            for p in m.active_points() {
                got.extend([
                    p.point.x,
                    p.point.y,
                    p.separation,
                    p.normal_impulse,
                    p.total_normal_impulse,
                    p.normal_velocity,
                    p.id as f32,
                ]);
            }
            let slot = (v[3] * 3. + v[4]) as usize;
            let mut geometry = got.len() == v.len() - 5;
            let mut motion = geometry;
            for (i, (a, b)) in got.iter().zip(&v[5..]).enumerate() {
                if i == 3 || i == 4 || (i >= 5 && matches!((i - 5) % 7, 0 | 1 | 2 | 5 | 6)) {
                    geometry &= (a - b).abs() < 0.0001;
                } else {
                    motion &= (a - b).abs() < if i == 2 { 0.003 } else { 0.0002 };
                }
            }
            geometry_matches[slot] += usize::from(geometry);
            motion_matches[slot] += usize::from(motion);
            if !geometry || !motion {
                println!("mixed mismatch {row} => {got:?}");
            }
        }
        println!("mixed matches {geometry_matches:?} {motion_matches:?}");
        assert_eq!(geometry_matches, [12; 9]);
        assert_eq!(motion_matches, [12; 9]);
        Ok(())
    }
    #[test]
    fn retained_compound_contacts_follow_body_and_shape_across_frames() -> Result<()> {
        use allocator_api2::alloc::Global;
        let mut matched = [0; 4];
        let mut rows = include_str!("unity_compound_frames.txt").lines();
        for _ in 0..36 {
            let mut d = events::PhysicsWorldDefinition2D::default();
            let samples: [Vec<f32>; 4] = std::array::from_fn(|_| {
                rows.next()
                    .unwrap()
                    .split_whitespace()
                    .map(|n| n.parse().unwrap())
                    .collect()
            });
            let v = &samples[0];
            d.gravity = Vec2::ZERO;
            d.options.simulation_sub_steps = v[1] as u32;
            let mut w = PhysicsWorld2D::create_with_definition(d)?;
            let a = w.create_default_body()?;
            let b = w.create_defined_body(PhysicsBodyDefinition2D {
                pose: PhysicsPose2D::at(Vec2::X * (1. + v[2])),
                body: Rigidbody2D {
                    body_type: BodyType2D::Dynamic,
                    initial_velocity: -Vec2::X,
                    ..Default::default()
                },
                angular_velocity: v[3].to_radians(),
                ..Default::default()
            })?;
            let mut shapes = Vec::new();
            for y in [-1., 1.] {
                let circle = geometry::PhysicsGeometry2D::circle(Vec2::Y * y, 0.5)?;
                w.create_default_shape(a, circle.clone())?;
                shapes.push(w.create_default_shape(b, circle)?);
            }
            for (frame, v) in samples.iter().enumerate() {
                w.simulate(1. / 60.)?;
                let body = w.body_contacts_in(b, Global)?;
                assert_eq!(body.len(), 2);
                let mut got = vec![
                    w.pose(b)?.position.x,
                    w.velocity(b)?.0.x,
                    w.velocity(b)?.1.to_degrees(),
                ];
                for (c, &s) in body.iter().zip(shapes.iter().rev()) {
                    assert_eq!(w.shape_contacts_in(s, Global)?.as_slice(), &[*c]);
                    let p = c.details.active_points()[0];
                    got.extend([
                        p.point.x,
                        p.point.y,
                        p.separation,
                        p.persisted as u8 as f32,
                        p.normal_impulse,
                        p.total_normal_impulse,
                        p.normal_velocity,
                    ]);
                }
                if got
                    .iter()
                    .zip(&v[4..])
                    .enumerate()
                    .all(|(i, (a, b))| (a - b).abs() < if i == 2 { 0.003 } else { 0.0002 })
                {
                    matched[frame] += 1;
                } else {
                    println!("history mismatch {v:?} => {got:?}");
                }
            }
        }
        println!("history matches {matched:?}");
        assert_eq!(matched, [36; 4]);
        Ok(())
    }
    #[test]
    fn compound_contacts_keep_initial_angular_approach_and_individual_impulses() -> Result<()> {
        use allocator_api2::alloc::Global;
        let mut matched = [0; 4];
        for row in include_str!("unity_compound_approach.txt").lines() {
            let v: Vec<f32> = row.split_whitespace().map(|n| n.parse().unwrap()).collect();
            let mut d = events::PhysicsWorldDefinition2D::default();
            d.gravity = Vec2::ZERO;
            d.options.simulation_sub_steps = v[0] as u32;
            let mut w = PhysicsWorld2D::create_with_definition(d)?;
            let a = w.create_default_body()?;
            let b = w.create_defined_body(PhysicsBodyDefinition2D {
                pose: PhysicsPose2D::at(Vec2::X * (1. + v[1])),
                body: Rigidbody2D {
                    body_type: BodyType2D::Dynamic,
                    initial_velocity: -Vec2::X,
                    ..Default::default()
                },
                angular_velocity: v[2].to_radians(),
                ..Default::default()
            })?;
            let mut shapes = Vec::new();
            for y in [-1., 1.] {
                let circle = geometry::PhysicsGeometry2D::circle(Vec2::Y * y, 0.5)?;
                w.create_default_shape(a, circle.clone())?;
                shapes.push(w.create_default_shape(b, circle)?);
            }
            w.simulate(1. / 60.)?;
            let body = w.body_contacts_in(b, Global)?;
            assert_eq!(body.len(), 2);
            let mut got = vec![
                w.pose(b)?.position.x,
                w.velocity(b)?.0.x,
                w.velocity(b)?.1.to_degrees(),
            ];
            for (c, s) in body.iter().zip(shapes.into_iter().rev()) {
                assert_eq!(w.shape_contacts_in(s, Global)?.as_slice(), &[*c]);
                let p = c.details.active_points()[0];
                got.extend([
                    p.point.y,
                    p.normal_impulse,
                    p.total_normal_impulse,
                    p.normal_velocity,
                ]);
            }
            for i in [3, 6, 7, 10] {
                assert!((got[i] - v[3 + i]).abs() < 1e-5, "{row}: {got:?}");
            }
            if got
                .iter()
                .zip(&v[3..])
                .enumerate()
                .all(|(i, (a, b))| (a - b).abs() < if i == 2 { 0.002 } else { 0.00015 })
            {
                matched[(v[0] as u32).ilog2() as usize] += 1;
            } else {
                println!("compound mismatch {row} => {got:?}");
            }
        }
        println!("compound matches {matched:?}");
        assert_eq!(matched, [9; 4]);
        Ok(())
    }
    #[test]
    fn approach_reports_last_and_accumulated_impulses() -> Result<()> {
        use allocator_api2::alloc::Global;
        let mut matched = 0;
        for (dynamic, data) in [
            (false, include_str!("unity_approach.txt")),
            (true, include_str!("unity_pair_approach.txt")),
        ] {
            for row in data.lines() {
                let v: Vec<f32> = row.split_whitespace().map(|n| n.parse().unwrap()).collect();
                let mut d = events::PhysicsWorldDefinition2D::default();
                d.gravity = Vec2::ZERO;
                d.options.simulation_sub_steps = v[0] as u32;
                let mut w = PhysicsWorld2D::create_with_definition(d)?;
                let a = if dynamic {
                    w.create_defined_body(PhysicsBodyDefinition2D {
                        body: Rigidbody2D::default(),
                        ..Default::default()
                    })?
                } else {
                    w.create_default_body()?
                };
                let b = w.create_defined_body(PhysicsBodyDefinition2D {
                    pose: PhysicsPose2D::at(Vec2::X * (1. + v[1])),
                    body: Rigidbody2D {
                        body_type: BodyType2D::Dynamic,
                        initial_velocity: Vec2::X * v[2],
                        ..Default::default()
                    },
                    ..Default::default()
                })?;
                let circle = geometry::PhysicsGeometry2D::circle(Vec2::ZERO, 0.5)?;
                w.create_shape(a, circle.clone(), 1.)?;
                let shape = w.create_shape(b, circle, 1.)?;
                if dynamic {
                    w.apply_mass_from_shapes(a)?;
                }
                w.apply_mass_from_shapes(b)?;
                w.simulate(1. / 60.)?;
                let body = w.body_contacts_in(b, Global)?;
                let fixture = w.shape_contacts_in(shape, Global)?;
                assert_eq!(body.as_slice(), fixture.as_slice());
                let p = body[0].details.active_points()[0];
                let got = [
                    w.pose(b)?.position.x,
                    w.velocity(b)?.0.x,
                    p.normal_impulse,
                    p.total_normal_impulse,
                    p.normal_velocity,
                ];
                if got
                    .iter()
                    .zip(&v[3..])
                    .all(|(a, b)| (a - b).abs() < 0.00015)
                {
                    matched += 1;
                } else {
                    println!("approach mismatch {row} => {got:?}");
                }
            }
        }
        assert_eq!(matched, 96);
        Ok(())
    }
    #[test]
    fn native_free_motion_with_force_gravity_damping_and_speed_limit() -> Result<()> {
        let mut count = 0;
        for line in include_str!("unity_substeps.txt").lines() {
            let v: Vec<f32> = line
                .split_whitespace()
                .map(|n| n.parse().unwrap())
                .collect();
            let mut d = events::PhysicsWorldDefinition2D::default();
            d.gravity = Vec2::new(0., -10.);
            d.options.simulation_sub_steps = v[0] as u32;
            d.options.maximum_linear_speed = v[2];
            let mut w = PhysicsWorld2D::create_with_definition(d)?;
            let mut def = PhysicsBodyDefinition2D::default();
            def.body = Rigidbody2D {
                initial_velocity: Vec2::X * 3.,
                ..Default::default()
            };
            def.angular_velocity = 25f32.to_radians();
            def.integration.linear_damping = v[1];
            def.integration.angular_damping = v[1];
            let b = w.create_defined_body(def)?;
            w.create_shape(b, geometry::PhysicsGeometry2D::circle(Vec2::ZERO, 1.)?, 1.)?;
            w.apply_mass_from_shapes(b)?;
            w.apply_force(b, Vec2::X * std::f32::consts::PI, None, ForceMode2D::Force)?;
            w.simulate(v[3])?;
            let p = w.pose(b)?.position;
            let (speed, spin) = w.velocity(b)?;
            for (i, (a, b)) in [p.x, p.y, speed.x, speed.y, spin.to_degrees()]
                .into_iter()
                .zip(&v[4..])
                .enumerate()
            {
                assert!((a - b).abs() < 3e-5, "{line} field {i} got {a}");
            }
            count += 1;
        }
        assert_eq!(count, 48);
        Ok(())
    }
    #[test]
    fn batch_zero_step_preserves_forces_and_updates_contacts() -> Result<()> {
        let mut a = PhysicsWorld2D::create();
        let mut b = PhysicsWorld2D::create();
        let mut def = PhysicsBodyDefinition2D::default();
        def.body = Rigidbody2D::default();
        let body = a.create_defined_body(def)?;
        let fixed = a.create_defined_body(PhysicsBodyDefinition2D::default())?;
        for h in [body, fixed] {
            a.create_shape(h, geometry::PhysicsGeometry2D::circle(Vec2::ZERO, 1.)?, 1.)?;
        }
        a.apply_force(body, Vec2::X, None, ForceMode2D::Force)?;
        PhysicsWorld2D::simulate_batch(&mut [&mut a, &mut b], 0.)?;
        assert_eq!(a.pose(body)?.position, Vec2::ZERO);
        assert_eq!(forces::pending_load(&a.world, body.entity).0, Vec2::X);
        assert!(!a.contact_events().is_empty());
        assert!(b.contact_events().is_empty());
        assert!(PhysicsWorld2D::simulate_batch(&mut [&mut b], -1.).is_err());
        Ok(())
    }
}
