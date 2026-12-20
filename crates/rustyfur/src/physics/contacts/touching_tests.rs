use super::*;

#[test]
fn child_contacts_follow_the_nearest_body_and_exclude_siblings() {
    use crate::components::SceneParent;
    let mut world = World::new();
    let owner = world.spawn((
        Transform::default(),
        Rigidbody2D::default(),
        Velocity(-Vec2::Y * 3.),
    ));
    let shape = Collider2D {
        half_extents: Vec2::splat(0.5),
    };
    let one = world.spawn((Transform::default(), shape, SceneParent(owner)));
    let two = world.spawn((Transform::default(), shape, SceneParent(owner)));
    let floor = world.spawn((Transform::at(Vec2::NEG_Y.extend(0.)), shape));
    let mut tracker = CollisionTracker2D::default();
    tracker.update(&world);
    let list = tracker
        .contact_points(
            TouchingSelection2D::Body(owner),
            None,
            Default::default(),
            Default::default(),
        )
        .collect::<Vec<_>>();
    assert_eq!(list.len(), 4);
    let own = TouchingSelection2D::Body(owner);
    let selection = Some(list[0].other);
    let mut buffer = vec![list[3]; 6];
    for size in 0..=buffer.len() {
        buffer.fill(list[3]);
        let n = tracker.contact_points_into(
            own,
            selection,
            Default::default(),
            Default::default(),
            &mut buffer[..size],
        );
        assert_eq!(n, size.min(4));
        assert_eq!(buffer[..n], list[..n]);
        assert!(buffer[n..].iter().all(|v| *v == list[3]));
    }
    assert_eq!(
        tracker.fill_contact_points(
            own,
            selection,
            Default::default(),
            Default::default(),
            &mut buffer
        ),
        4
    );
    assert_eq!(buffer, list);
    assert_eq!(
        tracker.fill_contact_points(
            own,
            Some(list[0].own),
            Default::default(),
            Default::default(),
            &mut buffer
        ),
        0
    );
    assert!(buffer.is_empty());
    for p in list {
        assert!([one, two].contains(&p.own.entity));
        assert_eq!(p.other.entity, floor);
        assert_eq!(p.normal, Vec2::Y);
        assert_eq!(p.relative_velocity, Vec2::Y * 3.);
        assert!((p.separation + 0.02).abs() < 0.00001);
    }
}

#[test]
fn coincident_fixtures_do_not_duplicate_the_stopping_impulse() {
    for locked in [false, true] {
        for count in 1..=3 {
            let mut world = World::new();
            let contour = PolygonCollider2D {
                points: vec![
                    Vec2::new(-0.5, -0.5),
                    Vec2::new(0.5, -0.5),
                    Vec2::new(0.5, 0.5),
                    Vec2::new(-0.5, 0.5),
                ],
                ..Default::default()
            };
            let owner = world.spawn((
                Transform::default(),
                Rigidbody2D {
                    gravity_scale: 0.,
                    ..Default::default()
                },
                Velocity(-Vec2::Y * 3.),
                CollisionSettings2D {
                    lock_rotation: locked,
                    ..Default::default()
                },
                CompoundCollider2D {
                    polygons: vec![contour; count],
                    ..Default::default()
                },
            ));
            world.spawn((
                Transform::at(Vec2::NEG_Y.extend(0.)),
                Collider2D {
                    half_extents: Vec2::new(15., 0.5),
                },
            ));
            crate::physics::step_bodies(&mut world, 0.02);
            let mut tracker = CollisionTracker2D::default();
            tracker.update(&world);
            let points = tracker
                .contact_points(
                    TouchingSelection2D::Body(owner),
                    None,
                    Default::default(),
                    Default::default(),
                )
                .collect::<Vec<_>>();
            assert_eq!(points.len(), 2 * count);
            let total = points.iter().map(|p| p.normal_impulse).sum::<f32>();
            assert!((total - 3.).abs() < 0.00001, "{points:?}");
            let positive = points
                .iter()
                .filter(|p| p.normal_impulse > 0.)
                .collect::<Vec<_>>();
            assert_eq!(positive.len(), if locked { 1 } else { 2 });
            for p in positive {
                assert!((p.normal_impulse - if locked { 3. } else { 1.5 }).abs() < 0.00001);
                assert!((p.relative_velocity.y - 3.).abs() < 0.00001);
            }
        }
    }
}

#[test]
fn spread_fixtures_share_velocity_and_friction() {
    for locked in [false, true] {
        for count in 2..=2 {
            let mut world = World::new();
            let contour = PolygonCollider2D {
                points: vec![
                    Vec2::new(-0.5, -0.5),
                    Vec2::new(0.5, -0.5),
                    Vec2::new(0.5, 0.5),
                    Vec2::new(-0.5, 0.5),
                ],
                ..Default::default()
            };
            let owner = world.spawn((
                Transform::default(),
                Rigidbody2D {
                    gravity_scale: 0.,
                    ..Default::default()
                },
                Velocity(-Vec2::Y * 3.),
                CollisionSettings2D {
                    lock_rotation: locked,
                    friction: 0.4,
                    ..Default::default()
                },
                CompoundCollider2D {
                    polygons: [-0.75, 0.75]
                        .map(|x| {
                            let mut shape = contour.clone();
                            for v in &mut shape.points {
                                v.x += x;
                            }
                            shape
                        })
                        .to_vec(),
                    ..Default::default()
                },
            ));
            world.spawn((
                Transform::at(Vec2::NEG_Y.extend(0.)),
                CollisionSettings2D {
                    friction: 0.4,
                    ..Default::default()
                },
                Collider2D {
                    half_extents: Vec2::new(15., 0.5),
                },
            ));
            crate::physics::step_bodies(&mut world, 0.02);
            let mut tracker = CollisionTracker2D::default();
            tracker.update(&world);
            let points = tracker
                .contact_points(
                    TouchingSelection2D::Body(owner),
                    None,
                    Default::default(),
                    Default::default(),
                )
                .collect::<Vec<_>>();
            assert_eq!(points.len(), 2 * count);
            let expected = if locked {
                [(0., 0.), (0., 0.), (3., 0.), (0., 0.)]
            } else {
                [
                    (0.499983, 0.033590086),
                    (0., 0.),
                    (2.5000355, -0.03362845),
                    (0., 0.),
                ]
            };
            for (p, (n, t)) in points.iter().zip(expected) {
                assert!(
                    (p.normal_impulse - n).abs() < 0.0001
                        && (p.tangent_impulse - t).abs() < 0.0001
                        && (p.relative_velocity.y - 3.).abs() < 0.0001
                        && (p.separation + 0.02).abs() < 0.0001,
                    "{points:?}"
                );
            }
        }
    }
}
