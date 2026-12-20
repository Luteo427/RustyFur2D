use super::*;
use crate::physics::world::joints::PhysicsJointDefinition2D as D;

fn sample(i: usize, a: Option<PhysicsBodyHandle>, b: Option<PhysicsBodyHandle>) -> D {
    let common = JointSettings2D {
        body_a: a,
        body_b: b,
        ..Default::default()
    };
    match i {
        0 => D::Hinge(PhysicsHingeJointDefinition2D {
            common,
            enable_motor: true,
            motor_speed: 90.,
            max_motor_torque: 1e5,
            ..Default::default()
        }),
        1 => D::Hinge(PhysicsHingeJointDefinition2D {
            common,
            enable_unpinned: true,
            enable_motor: true,
            motor_speed: 90.,
            max_motor_torque: 1e5,
            ..Default::default()
        }),
        2 => D::Wheel(PhysicsWheelJointDefinition2D {
            common,
            enable_motor: true,
            motor_speed: 90.,
            max_motor_torque: 1e5,
            ..Default::default()
        }),
        3 => D::Slider(PhysicsSliderJointDefinition2D {
            common,
            enable_motor: true,
            motor_speed: 2.,
            max_motor_force: 1e5,
            ..Default::default()
        }),
        4 => D::Distance(PhysicsDistanceJointDefinition2D {
            common,
            enable_motor: true,
            motor_speed: 2.,
            max_motor_force: 1e5,
            ..Default::default()
        }),
        5 => D::Relative(PhysicsRelativeJointDefinition2D {
            common,
            angular_velocity: 90.,
            linear_velocity: 2. * Vec2::X,
            max_torque: 1e5,
            max_force: 1e5,
            ..Default::default()
        }),
        6 => D::Fixed(PhysicsFixedJointDefinition2D {
            common,
            ..Default::default()
        }),
        _ => D::Ignore(PhysicsIgnoreJointDefinition2D {
            body_a: a,
            body_b: b,
            world_drawing: true,
        }),
    }
}
#[test]
fn typed_creation_validates_both_endpoints_and_keeps_settings() -> Result<()> {
    let mut w = PhysicsWorld2D::new();
    let a = w.create_default_body()?;
    let b = w.create_default_body()?;
    let c = w.create_body(Default::default(), Default::default())?;
    let other = PhysicsWorld2D::new().create_default_body()?;
    for i in [0, 2, 3, 4, 5, 6, 7] {
        for (one, two, valid) in [
            (a, Some(b), true),
            (a, Some(c), true),
            (c, Some(c), false),
            (a, None, false),
            (a, Some(other), false),
        ] {
            let def = sample(i, Some(one), two);
            let result = PhysicsJointHandle::create(&mut w, def);
            assert_eq!(result.is_ok(), valid);
            if let Ok(j) = result {
                assert_eq!(j.definition(&w)?, Some(def));
                let target = two.unwrap();
                assert!(policy::is_collision_ignored(
                    &w.world,
                    one.entity,
                    target.entity
                ));
                w.destroy_joint(j)?;
                assert!(!policy::is_collision_ignored(
                    &w.world,
                    one.entity,
                    target.entity
                ));
                assert!(j.definition(&w).is_err());
            }
            assert!(w.joints().is_empty());
        }
    }
    Ok(())
}
#[test]
fn motor_direction_matches_both_native_body_orders() -> Result<()> {
    for first in [true, false] {
        for i in 0..7 {
            let mut w = PhysicsWorld2D::new();
            w.set_gravity(Vec2::ZERO)?;
            let ground = w.create_default_body()?;
            let mobile = w.create_body(
                Default::default(),
                PhysicsPose2D::at(if i == 4 || i == 6 {
                    Vec2::X
                } else {
                    Vec2::ZERO
                }),
            )?;
            w.create_default_shape(mobile, geometry::PhysicsGeometry2D::circle(Vec2::ZERO, 1.)?)?;
            let (a, b, sign) = if first {
                (ground, mobile, 1.)
            } else {
                (mobile, ground, -1.)
            };
            let def = if i == 6 {
                let D::Distance(mut dist) = sample(4, Some(a), Some(b)) else {
                    unreachable!()
                };
                dist.enable_spring = true;
                dist.spring_frequency = 1.;
                dist.spring_damping = 0.25;
                D::Distance(dist)
            } else {
                sample(i, Some(a), Some(b))
            };
            let handle: PhysicsJointHandle = match def {
                D::Hinge(d) => HingeJoint2D::create_defined(&mut w, d)?.into(),
                D::Wheel(d) => WheelJoint2D::create_defined(&mut w, d)?.into(),
                D::Slider(d) => SliderJoint2D::create_defined(&mut w, d)?.into(),
                D::Distance(d) => DistanceJoint2D::create_defined(&mut w, d)?.into(),
                D::Relative(d) => RelativeJoint2D::create_defined(&mut w, d)?.into(),
                _ => unreachable!(),
            };
            assert_eq!(handle.definition(&w)?, Some(def));
            w.step(0.02);
            let (v, omega) = w.velocity(mobile)?;
            let linear = if i == 6 {
                2.
            } else if i == 3 || i == 5 {
                2. * sign
            } else {
                0.
            };
            let spin = if matches!(i, 0 | 2 | 5) || i == 1 && !first {
                90. * sign
            } else {
                0.
            };
            assert!(v.abs_diff_eq(Vec2::X * linear, 1e-5), "{first} {i} {v}");
            assert!(
                (omega.to_degrees() - spin).abs() < 1e-4,
                "{first} {i} {omega}"
            );
        }
    }
    Ok(())
}

#[test]
fn spring_and_unpinned_drawings_use_the_created_joint_settings() -> Result<()> {
    let mut w = PhysicsWorld2D::new();
    let a = w.create_body(Default::default(), PhysicsPose2D::at(Vec2::new(-1., 1.)))?;
    let b = w.create_body(Default::default(), PhysicsPose2D::at(Vec2::new(3., 2.)))?;
    let common = JointSettings2D {
        body_a: Some(a),
        body_b: Some(b),
        draw_scale: 2.,
        local_anchor_a: PhysicsPose2D {
            position: Vec2::Y,
            radians: std::f32::consts::FRAC_PI_2,
        },
        local_anchor_b: PhysicsPose2D {
            position: Vec2::X,
            radians: -std::f32::consts::FRAC_PI_2,
        },
        ..Default::default()
    };
    let distance = DistanceJoint2D::create_defined(
        &mut w,
        PhysicsDistanceJointDefinition2D {
            common,
            enable_limit: true,
            min_distance_limit: 1.,
            max_distance_limit: 3.,
            enable_spring: true,
            spring_frequency: 1.,
            ..Default::default()
        },
    )?;
    let mut out = draw::elements::DrawElementBuffers2D::default();
    distance.draw(&w, &mut out, Default::default())?;
    assert_eq!((out.points.len(), out.lines.len()), (3, 4));
    assert_eq!(out.points[2].position, [0., 2.]);
    let free = HingeJoint2D::create_defined(
        &mut w,
        PhysicsHingeJointDefinition2D {
            common,
            enable_limit: true,
            lower_angle_limit: -30.,
            upper_angle_limit: 45.,
            enable_unpinned: true,
            ..Default::default()
        },
    )?;
    let mut out = draw::elements::DrawElementBuffers2D::default();
    free.draw(&w, &mut out, Default::default())?;
    assert_eq!((out.circles.len(), out.lines.len()), (1, 6));
    assert!(
        Vec2::from_array(out.lines[2].transform.direction)
            .abs_diff_eq(Vec2::from_angle(60_f32.to_radians()), 1e-5)
    );
    let slider = SliderJoint2D::create_defined(
        &mut w,
        PhysicsSliderJointDefinition2D {
            common,
            enable_spring: true,
            spring_frequency: 2.,
            spring_target_translation: 0.2,
            ..Default::default()
        },
    )?;
    let mut out = draw::elements::DrawElementBuffers2D::default();
    slider.draw(&w, &mut out, Default::default())?;
    assert_eq!(out.points.len(), 3);
    assert!(Vec2::from_array(out.points[0].position).abs_diff_eq(Vec2::new(-1., 2.2), 1e-5));
    Ok(())
}
