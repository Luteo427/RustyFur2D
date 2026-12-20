use super::*;
use crate::physics::*;
fn number(s: &str) -> f32 {
    s.parse().unwrap()
}
fn body(kind: &str) -> Rigidbody2D {
    let body_type = match kind {
        "Dynamic" => BodyType2D::Dynamic,
        "Kinematic" => BodyType2D::Kinematic,
        "Static" => BodyType2D::Static,
        _ => panic!(),
    };
    Rigidbody2D {
        body_type,
        ..Default::default()
    }
}
fn angle(t: &Transform) -> f32 {
    t.rotation.to_euler(glam::EulerRot::XYZ).2.to_degrees()
}
fn difference(a: f32, b: f32) -> f32 {
    ((a - b + 180.).rem_euclid(360.) - 180.).abs()
}
#[test]
fn native_move_targets() {
    for line in include_str!("move_targets.tsv").lines() {
        let f: Vec<_> = line.split_whitespace().collect();
        let mut world = World::new();
        let vel = Vec2::new(number(f[8]), number(f[9]));
        let angular = number(f[10]).to_radians();
        let e = world.spawn((
            Transform::default(),
            body(f[0]),
            Velocity(vel),
            AngularVelocity2D(angular),
            Collider2D {
                half_extents: Vec2::splat(0.5),
            },
            CollisionSettings2D {
                lock_rotation: f[1] == "True",
                follow_rotation: true,
                ..Default::default()
            },
        ));
        move_body_pose(&mut world, e, Vec2::new(1., 2.), number(f[3])).unwrap();
        assert!(difference(angle(&world.get::<&Transform>(e).unwrap()), number(f[4])) < 0.0001);
        step_bodies(&mut world, number(f[2]));
        let t = world.get::<&Transform>(e).unwrap();
        assert!(difference(angle(&t), number(f[5])) < 0.0001, "{line} {t:?}");
        assert!(t
            .position
            .truncate()
            .abs_diff_eq(Vec2::new(number(f[6]), number(f[7])), 0.00001));
        assert_eq!(world.get::<&Velocity>(e).unwrap().0, vel);
        assert_eq!(world.get::<&AngularVelocity2D>(e).unwrap().0, angular);
    }
}
#[test]
fn offset_center_targets() {
    for line in include_str!("center_targets.tsv").lines() {
        let f: Vec<_> = line.split_whitespace().collect();
        let mut world = World::new();
        let e = world.spawn((
            Transform::default(),
            Rigidbody2D {
                gravity_scale: 0.,
                ..body(f[0])
            },
            Velocity(Vec2::ZERO),
            CircleCollider2D {
                radius: 0.5,
                offset: Vec2::X,
            },
        ));
        set_body_rotation(&mut world, e, number(f[2])).unwrap();
        if f[1] == "True" {
            move_body_pose(&mut world, e, Vec2::new(1., 2.), number(f[3])).unwrap()
        } else {
            move_body_rotation(&mut world, e, number(f[3])).unwrap()
        }
        step_bodies(&mut world, 0.02);
        let t = world.get::<&Transform>(e).unwrap();
        assert!(difference(angle(&t), number(f[4])) < 0.0001);
        assert!(
            t.position
                .truncate()
                .abs_diff_eq(Vec2::new(number(f[5]), number(f[6])), 0.00001),
            "{line} {t:?}"
        );
    }
}
#[test]
fn rotational_impacts() {
    let mut failures = 0;
    for line in include_str!("spin_targets.tsv")
        .lines()
        .chain(include_str!("dynamic_targets.tsv").lines())
    {
        let f: Vec<_> = line.split_whitespace().collect();
        let mut world = World::new();
        let settings = CollisionSettings2D {
            lock_rotation: false,
            follow_rotation: true,
            friction: 0.4,
            ..Default::default()
        };
        let e = world.spawn((
            Transform::default(),
            Rigidbody2D {
                gravity_scale: 0.,
                ..body(f[0])
            },
            Velocity(Vec2::ZERO),
            Collider2D {
                half_extents: Vec2::new(3., 0.06),
            },
            settings,
        ));
        let obstacle = world.spawn((
            Transform::at(Vec2::splat(1.5).extend(0.)),
            CircleCollider2D {
                radius: 0.15,
                offset: Vec2::ZERO,
            },
            settings,
        ));
        if f.len() > 9 {
            world
                .insert(
                    obstacle,
                    (
                        Rigidbody2D {
                            gravity_scale: 0.,
                            ..Default::default()
                        },
                        Velocity(Vec2::ZERO),
                        AngularVelocity2D(0.),
                    ),
                )
                .unwrap();
        }
        let deg = number(f[2]);
        match f[3] {
            "0" => move_body_rotation(&mut world, e, deg),
            "1" => move_body_pose(&mut world, e, Vec2::new(0.1, 0.), deg),
            _ => move_body_rotation_quat(&mut world, e, Quat::from_rotation_z(deg.to_radians())),
        }
        .unwrap();
        crate::physics::step_bodies_with_options(
            &mut world,
            0.02,
            Vec2::ZERO,
            f[1] == "True",
            None,
            &mut [],
            &crate::physics::world::definition::WorldOptions2D::legacy(),
        );
        let t = world.get::<&Transform>(e).unwrap();
        let error = difference(angle(&t), number(f[4]));
        let distance = t
            .position
            .truncate()
            .distance(Vec2::new(number(f[5]), number(f[6])));
        let mut extra = 0f32;
        if f.len() > 9 {
            let other = world.get::<&Transform>(obstacle).unwrap();
            let velocity = world.get::<&Velocity>(obstacle).unwrap().0;
            let angular = world.get::<&AngularVelocity2D>(obstacle).unwrap().0;
            extra = other
                .position
                .truncate()
                .distance(Vec2::new(number(f[9]), number(f[10])))
                .max(velocity.distance(Vec2::new(number(f[11]), number(f[12]))) * 0.02)
                .max((angular - number(f[13]).to_radians()).abs() * 0.02);
        }
        if error > 0.0001 || distance > 0.0001 || extra > 0.0001 {
            println!(
                "SPIN {line} actual {} {:?} error {error} {distance} {extra}",
                angle(&t),
                t.position
            );
            failures += 1;
        }
    }
    assert_eq!(failures, 0);
}
