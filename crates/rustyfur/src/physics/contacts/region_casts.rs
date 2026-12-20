use super::*;
use std::cmp::Ordering;

#[derive(Clone, Copy, Debug)]
pub struct RegionCast2D {
    pub region: OverlapRegion2D,
    pub direction: Vec2,
    pub distance: f32,
    pub hit_initial_overlaps: bool,
}
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct RegionCastHit2D {
    pub(super) revision: ColliderRevision,
    pub collider: ColliderKey2D,
    pub rigidbody: Option<Entity>,
    pub point: Vec2,
    pub normal: Vec2,
    pub centroid: Vec2,
    pub distance: f32,
    pub fraction: f32,
}
impl RegionCastHit2D {
    pub fn has_collider(self, world: &World) -> bool {
        self.revision.matches(self.collider, world)
    }

    pub fn compare_hits(first: Option<Self>, second: Option<Self>, world: &World) -> i32 {
        let fraction = |hit: Self| hit.has_collider(world).then_some(hit.fraction);
        compare_hit_fractions(first.and_then(fraction), second.and_then(fraction))
    }
}
impl RegionCast2D {
    pub fn ray(origin: Vec2, direction: Vec2, distance: f32) -> Self {
        Self {
            region: OverlapRegion2D::Point(origin),
            direction,
            distance,
            hit_initial_overlaps: true,
        }
    }
    pub fn line(start: Vec2, end: Vec2) -> Self {
        Self::ray(start, end - start, start.distance(end))
    }
}
impl PhysicsQuery2D {
    fn visit_region_cast(
        &self,
        query: RegionCast2D,
        filter: PhysicsFilter2D,
        mut visit: impl FnMut(RegionCastHit2D),
    ) {
        if !query.direction.is_finite() {
            return;
        }
        let unit = query.direction.normalize_or_zero();
        if !(query.distance >= 0.) {
            return;
        }
        // The size cutoff applies to volume casts only. Rays and static
        // overlap queries have their own treatment of degenerate shapes.
        match query.region {
            OverlapRegion2D::Circle { radius, .. } if radius <= 0.0001 => return,
            OverlapRegion2D::Box { size, .. } | OverlapRegion2D::Capsule { size, .. }
                if size.min_element() <= 0.0001 =>
            {
                return;
            }
            _ => {}
        }
        let Some(shape) = query.region.shape() else {
            return;
        };
        let center = match query.region {
            OverlapRegion2D::Point(p) => p,
            OverlapRegion2D::Circle { center, .. }
            | OverlapRegion2D::Box { center, .. }
            | OverlapRegion2D::Capsule { center, .. } => center,
            OverlapRegion2D::Area { first, second } => first * 0.5 + second * 0.5,
        };
        self.visit_cast_hits(
            filter,
            |_, target| {
                if matches!(query.region, OverlapRegion2D::Point(_)) {
                    if unit == Vec2::ZERO {
                        return (query.hit_initial_overlaps
                            && target.closest_point(center) == center)
                            .then_some((0., Vec2::ZERO, center));
                    }
                    let (d, n) = target.raycast(center, unit, query.distance)?;
                    return (d > 0. || query.hit_initial_overlaps).then_some((
                        d,
                        n,
                        center + d * unit,
                    ));
                }
                target.cast_region(&shape, unit, query.distance, query.hit_initial_overlaps)
            },
            |h| {
                visit(RegionCastHit2D {
                    revision: self
                        .object(h.collider.entity)
                        .unwrap()
                        .revision(h.collider.kind),
                    collider: h.collider,
                    rigidbody: self
                        .object(h.collider.entity)
                        .filter(|o| o.has_body)
                        .map(|o| o.entity),
                    point: h.point,
                    normal: h.normal,
                    centroid: center + unit * h.distance,
                    distance: h.distance,
                    fraction: RayHit2D::cast_fraction(h.distance, query.distance),
                });
            },
        )
    }
    pub fn first_region_cast(
        &self,
        query: RegionCast2D,
        filter: PhysicsFilter2D,
    ) -> Option<RegionCastHit2D> {
        let mut first = None;
        self.visit_region_cast(query, filter, |h| {
            if first
                .as_ref()
                .is_none_or(|old| compare_hits(&h, old).is_lt())
            {
                first = Some(h);
            }
        });
        first
    }
    pub fn region_cast_in<A: allocator_api2::alloc::Allocator>(
        &self,
        query: RegionCast2D,
        filter: PhysicsFilter2D,
        allocator: A,
    ) -> allocator_api2::vec::Vec<RegionCastHit2D, A> {
        let mut hits = allocator_api2::vec::Vec::new_in(allocator);
        self.visit_region_cast(query, filter, |hit| hits.push(hit));
        hits.sort_unstable_by(compare_hits);
        hits
    }
    pub fn collect_region_cast(
        &self,
        query: RegionCast2D,
        filter: PhysicsFilter2D,
        hits: &mut Vec<RegionCastHit2D>,
    ) -> usize {
        hits.clear();
        self.visit_region_cast(query, filter, |h| hits.push(h));
        hits.sort_unstable_by(compare_hits);
        hits.len()
    }
    pub fn region_cast_into(
        &self,
        query: RegionCast2D,
        filter: PhysicsFilter2D,
        hits: &mut [RegionCastHit2D],
    ) -> usize {
        let mut count = 0;
        if hits.is_empty() {
            return count;
        }
        self.visit_region_cast(query, filter, |h| {
            let at = hits[..count].partition_point(|old| !compare_hits(old, &h).is_gt());
            if at < hits.len() {
                let end = count.min(hits.len() - 1);
                hits.copy_within(at..end, at + 1);
                hits[at] = h;
                count = (count + 1).min(hits.len());
            }
        });
        count
    }
}
pub(super) fn compare_hits(a: &RegionCastHit2D, b: &RegionCastHit2D) -> Ordering {
    a.distance
        .total_cmp(&b.distance)
        .then(a.collider.cmp(&b.collider))
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn near_start_respects_initial_hit_policy_and_local_face_order() {
        let mut world = World::new();
        world.spawn((
            Transform::at(Vec2::new(3., 0.).extend(0.)),
            Collider2D {
                half_extents: Vec2::ONE,
            },
        ));
        let q = PhysicsQuery2D::new(&world);
        for (x, degrees, distance, normal) in [
            (1.493, 0., 0.002, Vec2::NEG_X),
            (1.494, 0., 0., Vec2::NEG_X),
            (1.5, 0., 0., Vec2::NEG_X),
            (3., 0., 0., Vec2::Y),
            (3., 90., 0., Vec2::NEG_X),
        ] {
            let center = Vec2::new(x, 0.);
            let mut query = RegionCast2D {
                region: OverlapRegion2D::Box {
                    center,
                    size: Vec2::ONE,
                    degrees,
                },
                ..RegionCast2D::ray(center, Vec2::X, 10.)
            };
            let hit = q.first_region_cast(query, Default::default()).unwrap();
            assert!(
                (hit.distance - distance).abs() < 0.00001 && hit.normal.distance(normal) < 0.00001,
                "{x} {degrees} {hit:?}"
            );
            query.hit_initial_overlaps = false;
            assert_eq!(
                q.first_region_cast(query, Default::default()).is_some(),
                distance > 0.
            );
        }
    }
    #[test]
    fn grazing_casts_match_unity_entry_and_miss_distances() {
        let offsets = [
            -0.02, -0.015, -0.01, -0.005, -0.001, 0., 0.001, 0.005, 0.01, 0.015, 0.02, 0.025,
        ];
        // Distances from Unity 6000.5.11f1, followed by misses at larger offsets.
        let distances: [[&[f32]; 3]; 2] = [
            [
                &[
                    1.495, 1.495, 1.495, 1.495, 1.495, 1.495, 1.49500072, 1.49793386,
                ],
                &[1.37866974, 1.39990807, 1.42608273, 1.48062217],
                &[1.87849391, 1.899525, 1.9251821, 1.979443],
            ],
            [
                &[2.3247292, 2.35301757, 2.39947414, 2.46291924],
                &[2.37673044, 2.45196128],
                &[2.876091, 2.948415],
            ],
        ];
        for (target, rows) in distances.into_iter().enumerate() {
            let mut world = World::new();
            let position = Transform::at(Vec2::new(3., 0.).extend(0.));
            if target == 0 {
                world.spawn((
                    position,
                    Collider2D {
                        half_extents: Vec2::ONE,
                    },
                ));
            } else {
                world.spawn((
                    position,
                    CircleCollider2D {
                        radius: 1.,
                        offset: Vec2::ZERO,
                    },
                ));
            }
            let q = PhysicsQuery2D::new(&world);
            for (i, offset) in offsets.into_iter().enumerate() {
                let center = Vec2::new(0., 1.5 + offset);
                for (region, row) in [
                    OverlapRegion2D::Box {
                        center,
                        size: Vec2::ONE,
                        degrees: 0.,
                    },
                    OverlapRegion2D::Capsule {
                        center,
                        size: Vec2::new(2., 1.),
                        direction: crate::components::CapsuleDirection2D::Horizontal,
                        degrees: 0.,
                    },
                    OverlapRegion2D::Circle {
                        center,
                        radius: 0.5,
                    },
                ]
                .into_iter()
                .zip(rows)
                {
                    let query = RegionCast2D {
                        region,
                        ..RegionCast2D::ray(center, Vec2::X, 10.)
                    };
                    let hits =
                        q.region_cast_in(query, Default::default(), allocator_api2::alloc::Global);
                    assert_eq!(
                        hits.len(),
                        usize::from(i < row.len()),
                        "{target} {region:?}"
                    );
                    if let Some(hit) = hits.first() {
                        assert!(
                            (hit.distance - row[i]).abs() < 0.0001,
                            "{target} {region:?} {hit:?}"
                        );
                    }
                }
            }
        }
    }
    #[test]
    fn oblique_volume_casts_match_unity_thresholds_and_witnesses() {
        use crate::components::CapsuleDirection2D::Vertical;
        // Unity 6000.5.11f1, distance, normal XY and point XY, in query order.
        let expected: [[f32; 5]; 15] = [
            [1.42213023, -1., 0., 1.99750006, -0.0200147927],
            [1.51577055, -1., 0., 1.99750006, -0.0194455776],
            [1.39548874, -1., 0., 1.9975, -0.537290454],
            [1.5007304, -1., 0., 1.99750006, -0.445219219],
            [1.71723187, -1., 0., 1.9975, 0.00459997356],
            [
                1.43238091,
                -0.9998216,
                -0.0188879073,
                2.007677,
                -0.0187462457,
            ],
            [1.5259552, -0.9999246, -0.01227754, 2.0075748, -0.0121854581],
            [
                1.55233157,
                -0.853459537,
                -0.521159,
                2.15290022,
                -0.517275333,
            ],
            [1.59033883, -0.9360543, -0.3518556, 2.07096481, -0.349217236],
            [
                1.72731709,
                -0.9999898,
                0.004514843,
                2.00751019,
                0.00448098173,
            ],
            [1.34709454, -0.9205049, -0.390731156, 1.9228, -0.0279781427],
            [1.3999486, -0.9205049, -0.390731156, 1.84332883, 0.159233809],
            [1.53088021, -0.9205049, -0.390731156, 2.13172817, -0.5201824],
            [1.57880366, -0.9205049, -0.390731156, 2.05573964, -0.3411649],
            [
                1.60818136,
                -0.9205049,
                -0.390731156,
                1.86597371,
                0.105895981,
            ],
        ];
        let mut reference = expected.into_iter();
        let center = Vec2::new(0., -0.2);
        for target in 0..3 {
            let mut world = World::new();
            let mut transform = Transform::at(Vec2::new(3., 0.).extend(0.));
            if target == 2 {
                transform.rotation = glam::Quat::from_rotation_z(23f32.to_radians());
            }
            if target == 1 {
                world.spawn((
                    transform,
                    CircleCollider2D {
                        radius: 1.,
                        offset: Vec2::ZERO,
                    },
                ));
            } else {
                world.spawn((
                    transform,
                    CollisionSettings2D {
                        follow_rotation: true,
                        ..Default::default()
                    },
                    Collider2D {
                        half_extents: Vec2::ONE,
                    },
                ));
            }
            let q = PhysicsQuery2D::new(&world);
            let cast = |region| {
                q.first_region_cast(
                    RegionCast2D {
                        region,
                        ..RegionCast2D::ray(center, Vec2::new(1., 0.12), 10.)
                    },
                    Default::default(),
                )
            };
            let pair = |size| {
                [
                    OverlapRegion2D::Box {
                        center,
                        size,
                        degrees: 32.,
                    },
                    OverlapRegion2D::Capsule {
                        center,
                        size,
                        direction: Vertical,
                        degrees: 32.,
                    },
                ]
            };
            let circle = |radius| OverlapRegion2D::Circle { center, radius };
            for value in [0., 0.0001, 0.00010001] {
                for region in pair(Vec2::new(value, 1.))
                    .into_iter()
                    .chain(pair(Vec2::new(1., value)))
                    .chain([circle(value)])
                {
                    assert_eq!(cast(region).is_some(), value > 0.0001, "{region:?}");
                }
            }
            for region in pair(Vec2::new(1., 0.6))
                .into_iter()
                .chain(pair(Vec2::new(0.5, 1.5)))
                .chain([circle(0.3)])
            {
                let hit = cast(region).unwrap();
                let values = [
                    hit.distance,
                    hit.normal.x,
                    hit.normal.y,
                    hit.point.x,
                    hit.point.y,
                ];
                let native = reference.next().unwrap();
                assert!(
                    values
                        .iter()
                        .zip(native)
                        .all(|(&x, y)| (x - y).abs() < 0.0001),
                    "{target} {region:?}: {values:?} vs {native:?}"
                );
            }
        }
    }
    #[test]
    fn polygon_skin_and_sweep_witnesses_match_native_box_and_circle_targets() {
        for circle in [false, true] {
            let mut world = World::new();
            let wall = world.spawn((Transform::at(Vec2::new(3., 0.).extend(0.)),));
            if circle {
                world
                    .insert_one(
                        wall,
                        CircleCollider2D {
                            radius: 1.,
                            offset: Vec2::ZERO,
                        },
                    )
                    .unwrap();
            } else {
                world
                    .insert_one(
                        wall,
                        Collider2D {
                            half_extents: Vec2::ONE,
                        },
                    )
                    .unwrap();
            }
            let q = PhysicsQuery2D::new(&world);
            let start = Vec2::ZERO;
            for (region, offset) in [
                (
                    OverlapRegion2D::Circle {
                        center: start,
                        radius: 0.5,
                    },
                    0.005,
                ),
                (
                    OverlapRegion2D::Box {
                        center: start,
                        size: Vec2::ONE,
                        degrees: 0.,
                    },
                    -0.005,
                ),
            ] {
                let query = RegionCast2D {
                    region,
                    ..RegionCast2D::ray(start, Vec2::X, 10.)
                };
                let hit = q.first_region_cast(query, Default::default()).unwrap();
                assert!(
                    (hit.distance - (1.5 + offset + if circle { 0.01 } else { 0. })).abs() < 1e-5
                );
                assert!((hit.point.x - if circle { 2.0075 } else { 1.9975 }).abs() < 1e-5);
            }
            let point = Vec2::X * 3.;
            let hit = q
                .first_region_cast(RegionCast2D::line(point, point), Default::default())
                .unwrap();
            assert_eq!(
                (hit.distance, hit.normal, hit.point),
                (0., Vec2::ZERO, point)
            );
        }
    }
    #[test]
    fn finite_and_infinite_ray_report_measured_fraction_and_centroid() {
        let mut world = World::new();
        let circle = CircleCollider2D {
            radius: 1.,
            offset: Vec2::ZERO,
        };
        let e = world.spawn((
            Transform::at(Vec2::new(3., 0.).extend(0.)),
            circle,
            Rigidbody2D::default(),
        ));
        world.spawn((Transform::at(Vec2::new(6., 0.).extend(0.)), circle));
        world.spawn((
            Transform::default(),
            circle,
            crate::motion::InactiveSceneObject,
        ));
        let q = PhysicsQuery2D::new(&world);
        for (limit, fraction) in [(10., 0.2), (100., 0.02), (f32::INFINITY, 2.)] {
            let ray = RegionCast2D::ray(Vec2::ZERO, Vec2::X, limit);
            let hit = q.first_region_cast(ray, Default::default()).unwrap();
            let allocated =
                q.region_cast_in(ray, Default::default(), allocator_api2::alloc::Global);
            assert_eq!(allocated.len(), 2);
            assert_eq!(allocated[0], hit);
            let area = OverlapRegion2D::Area {
                first: Vec2::new(1., -1.),
                second: Vec2::new(7., 1.),
            };
            assert_eq!(
                q.region_in(area, Default::default(), allocator_api2::alloc::Global)
                    .as_slice(),
                q.region_hits(area, Default::default()).as_slice()
            );
            assert_eq!(hit.rigidbody, Some(e));
            assert_eq!(hit.fraction, fraction);
            assert_eq!(hit.point, 2. * Vec2::X);
            assert_eq!(hit.centroid, hit.point);
            let mut list = Vec::new();
            assert_eq!(q.collect_region_cast(ray, Default::default(), &mut list), 2);
            assert_eq!(list[1].rigidbody, None);
            let mut short = [list[1]];
            assert_eq!(q.region_cast_into(ray, Default::default(), &mut short), 1);
            assert_eq!(short[0], hit);
        }
    }
}
