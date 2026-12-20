use super::*;
use crate::physics::contacts::region_casts::compare_hits as hit_order;

#[derive(Clone, Copy, Debug)]
pub struct BodyCast2D {
    pub pose: Option<PhysicsPose2D>,
    pub direction: Vec2,
    pub distance: f32,
    pub hit_initial_overlaps: bool,
    pub queries_hit_triggers: bool,
}
impl BodyCast2D {
    pub fn new(direction: Vec2) -> Self {
        Self {
            pose: None,
            direction,
            distance: f32::INFINITY,
            hit_initial_overlaps: true,
            queries_hit_triggers: true,
        }
    }
}

impl ColliderInspection2D {
    pub(in crate::physics) fn slide_cast(
        &self,
        body: Entity,
        pose: PhysicsPose2D,
        travel: Vec2,
        movement: &crate::physics::slide::SlideMovement2D,
    ) -> Option<ColliderHit2D> {
        let direction = travel.try_normalize()?;
        let mut nearest: Option<ColliderHit2D> = None;
        for key in self.attached_colliders(body, true) {
            if movement
                .selected_collider
                .is_some_and(|wanted| wanted != key)
            {
                continue;
            }
            let source = self.query.object(key.entity)?;
            if !movement.attached_triggers
                && source
                    .settings
                    .collider_is_trigger(key.kind, source.trigger)
            {
                continue;
            }
            let (original, posed) = self
                .query
                .component_at(key, self.component_pose(key, Some(pose)))?;
            let filter = PhysicsFilter2D {
                mask: movement.layer_mask.unwrap_or_else(|| {
                    crate::physics::policy::query_layer_mask(
                        self.query.policy.as_deref(),
                        source.settings.layer,
                    )
                }),
                include_triggers: false,
                ignore: Some(body),
            };
            self.query.visit_cast_hits(
                filter,
                |target, shape| {
                    if self.owners.get(&target.entity) == Some(&body) {
                        return None;
                    }
                    let target_axis = self
                        .owners
                        .get(&target.entity)
                        .map_or(Vec2::X, |owner| Vec2::from_angle(self.poses[owner].radians));
                    posed
                        .as_deref()
                        .unwrap_or(original)
                        .iter()
                        .filter_map(|part| {
                            shape.cast_body_shape(
                                part,
                                direction,
                                travel.length(),
                                true,
                                (Vec2::from_angle(pose.radians), target_axis),
                            )
                        })
                        .filter(|(_, normal, _)| normal.dot(direction) < -1e-6)
                        .min_by(|a, b| a.0.total_cmp(&b.0))
                },
                |hit| {
                    if nearest.is_none_or(|old| old.distance > hit.distance) {
                        nearest = Some(hit);
                    }
                },
            );
        }
        nearest
    }

    fn body_cast_sources(
        &self,
        body: Entity,
        pose: Option<PhysicsPose2D>,
    ) -> Result<impl Iterator<Item = ColliderKey2D> + '_> {
        ensure!(self.poses.contains_key(&body), "Unknown rigid body");
        ensure!(
            pose.is_none_or(|p| p.position.is_finite() && p.radians.is_finite()),
            "Invalid pose"
        );
        Ok(self.attached_colliders(body, true))
    }

    fn visit_body_cast_source(
        &self,
        body: Entity,
        key: ColliderKey2D,
        cast: BodyCast2D,
        filter: Option<PhysicsFilter2D>,
        mut visit: impl FnMut(RegionCastHit2D),
    ) {
        if !cast.direction.is_finite() || !(cast.distance >= 0.) {
            return;
        }
        let Some((original, transformed)) = self
            .query
            .component_at(key, self.component_pose(key, cast.pose))
        else {
            return;
        };
        let source = self
            .query
            .object(key.entity)
            .expect("component belongs to query");
        let mut filter = filter.unwrap_or_else(|| PhysicsFilter2D {
            mask: crate::physics::policy::query_layer_mask(
                self.query.policy.as_deref(),
                source.settings.layer,
            ),
            include_triggers: cast.queries_hit_triggers,
            ignore: None,
        });
        if source.trigger && !filter.include_triggers {
            return;
        }
        filter.include_triggers &= cast.queries_hit_triggers;
        let parts = transformed.as_deref().unwrap_or(original);
        let direction = cast.direction.normalize_or_zero();
        let origin_pose = cast.pose.unwrap_or(self.poses[&body]);
        let origin = origin_pose.position;
        let source_x = Vec2::from_angle(origin_pose.radians);
        self.query.visit_cast_hits(
            filter,
            |target, shape| {
                if self.owners.get(&target.entity) == Some(&body) {
                    return None;
                }
                let target_x = self
                    .owners
                    .get(&target.entity)
                    .map_or(Vec2::X, |owner| Vec2::from_angle(self.poses[owner].radians));
                parts
                    .iter()
                    .filter_map(|part| {
                        shape.cast_body_shape(
                            part,
                            direction,
                            cast.distance,
                            cast.hit_initial_overlaps,
                            (source_x, target_x),
                        )
                    })
                    .filter(|(_, normal, _)| !self.query.ranges.filters_normal(*normal))
                    .min_by(|a, b| a.0.total_cmp(&b.0))
            },
            |hit| {
                visit(RegionCastHit2D {
                    revision: self
                        .query
                        .object(hit.collider.entity)
                        .unwrap()
                        .revision(hit.collider.kind),
                    collider: hit.collider,
                    rigidbody: self.owners.get(&hit.collider.entity).copied(),
                    normal: hit.normal,
                    point: hit.point,
                    distance: hit.distance,
                    centroid: origin + direction * hit.distance,
                    fraction: RayHit2D::cast_fraction(hit.distance, cast.distance),
                })
            },
        );
    }

    /// Each attached collider contributes its own distance-ordered group of hits.
    pub fn body_cast_in<A: allocator_api2::alloc::Allocator>(
        &self,
        body: Entity,
        cast: BodyCast2D,
        filter: Option<PhysicsFilter2D>,
        allocator: A,
    ) -> Result<allocator_api2::vec::Vec<RegionCastHit2D, A>> {
        let mut hits = allocator_api2::vec::Vec::new_in(allocator);
        for key in self.body_cast_sources(body, cast.pose)? {
            let start = hits.len();
            self.visit_body_cast_source(body, key, cast, filter, |hit| hits.push(hit));
            hits[start..].sort_unstable_by(hit_order);
        }
        Ok(hits)
    }

    pub fn body_cast_list(
        &self,
        body: Entity,
        cast: BodyCast2D,
        filter: Option<PhysicsFilter2D>,
        output: &mut Vec<RegionCastHit2D>,
    ) -> Result<usize> {
        let sources = self.body_cast_sources(body, cast.pose)?;
        output.clear();
        for key in sources {
            let start = output.len();
            self.visit_body_cast_source(body, key, cast, filter, |hit| output.push(hit));
            output[start..].sort_unstable_by(hit_order);
        }
        Ok(output.len())
    }

    /// Fixed-size results select the nearest hits across all attached colliders.
    pub fn body_cast_into(
        &self,
        body: Entity,
        cast: BodyCast2D,
        filter: Option<PhysicsFilter2D>,
        output: &mut [RegionCastHit2D],
    ) -> Result<usize> {
        let mut count = 0;
        for key in self.body_cast_sources(body, cast.pose)? {
            self.visit_body_cast_source(body, key, cast, filter, |hit| {
                let i = output[..count].partition_point(|other| !hit_order(other, &hit).is_gt());
                if i < output.len() {
                    let end = count.min(output.len() - 1);
                    output.copy_within(i..end, i + 1);
                    output[i] = hit;
                    count = (count + 1).min(output.len());
                }
            });
        }
        Ok(count)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn coincident_circle_and_box_casts_use_the_native_face_order() -> Result<()> {
        for src_box in [false, true] {
            for tgt_box in [false, true] {
                let mut world = World::new();
                let settings = CollisionSettings2D {
                    follow_rotation: true,
                    ..Default::default()
                };
                let body = world.spawn((Transform::default(), Rigidbody2D::default(), settings));
                let target = world.spawn((Transform::default(), settings));
                for (e, square) in [(body, src_box), (target, tgt_box)] {
                    if square {
                        world.insert_one(
                            e,
                            Collider2D {
                                half_extents: Vec2::splat(0.5),
                            },
                        )?;
                    } else {
                        world.insert_one(
                            e,
                            CircleCollider2D {
                                radius: 0.5,
                                offset: Vec2::ZERO,
                            },
                        )?;
                    }
                }
                for src_angle in [0_f32, 30., 60., 90.] {
                    for tgt_angle in [0_f32, 30., 60., 90., 135., 180.] {
                        world.get::<&mut Transform>(body)?.rotation =
                            glam::Quat::from_rotation_z(src_angle.to_radians());
                        world.get::<&mut Transform>(target)?.rotation =
                            glam::Quat::from_rotation_z(tgt_angle.to_radians());
                        let inspection = ColliderInspection2D::new(&world);
                        let hits = inspection.body_cast_in(
                            body,
                            BodyCast2D::new(Vec2::ZERO),
                            None,
                            allocator_api2::alloc::Global,
                        )?;
                        let normal = if src_box {
                            -Vec2::from_angle(src_angle.to_radians())
                        } else if tgt_box {
                            Vec2::from_angle((tgt_angle % 90.).to_radians())
                        } else {
                            -Vec2::X
                        };
                        assert_eq!(hits.len(), 1);
                        assert!(
                            hits[0].normal.abs_diff_eq(normal, 1e-5),
                            "{src_box} {tgt_box} {src_angle} {tgt_angle}: {:?}",
                            hits[0]
                        );
                    }
                }
            }
        }
        Ok(())
    }

    #[test]
    fn body_cast_default_and_explicit_filters_follow_unity_trigger_and_layer_rules() -> Result<()> {
        let mut world = World::new();
        let shape = || Collider2D {
            half_extents: Vec2::splat(0.5),
        };
        let settings = |layer| CollisionSettings2D {
            layer,
            ..Default::default()
        };
        let source = world.spawn((
            Transform::default(),
            Rigidbody2D::default(),
            shape(),
            settings(8),
        ));
        let target = world.spawn((Transform::at(Vec3::X * 5.), shape(), settings(9)));
        for src_trigger in [false, true] {
            if src_trigger {
                world.insert_one(source, TriggerZone2D)?;
            }
            for tgt_trigger in [false, true] {
                if tgt_trigger {
                    world.insert_one(target, TriggerZone2D)?;
                }
                for layer_ignored in [false, true] {
                    crate::physics::policy::ignore_layer_collision(
                        &mut world,
                        8,
                        9,
                        layer_ignored,
                    )?;
                    for pair_ignored in [false, true] {
                        crate::physics::policy::ignore_collision(
                            &mut world,
                            source,
                            target,
                            pair_ignored,
                        )?;
                        let q = ColliderInspection2D::new(&world);
                        for global in [false, true] {
                            let cast = BodyCast2D {
                                queries_hit_triggers: global,
                                ..BodyCast2D::new(Vec2::X)
                            };
                            for explicit in [None, Some(false), Some(true)] {
                                let filter = explicit.map(|include_triggers| PhysicsFilter2D {
                                    include_triggers,
                                    ..Default::default()
                                });
                                let wanted = (explicit.is_some() || !layer_ignored)
                                    && (!src_trigger || explicit.unwrap_or(global))
                                    && (!tgt_trigger || (global && explicit.unwrap_or(true)));
                                let hits = q.body_cast_in(
                                    source,
                                    cast,
                                    filter,
                                    allocator_api2::alloc::Global,
                                )?;
                                assert_eq!(hits.len(), usize::from(wanted));
                            }
                        }
                    }
                }
                if tgt_trigger {
                    world.remove_one::<TriggerZone2D>(target)?;
                }
            }
        }
        Ok(())
    }

    #[test]
    fn body_cast_resolves_shallow_contacts_and_zero_direction() -> Result<()> {
        let mut world = World::new();
        let body = world.spawn((
            Transform::default(),
            Rigidbody2D::default(),
            CircleCollider2D {
                radius: 0.5,
                offset: Vec2::ZERO,
            },
        ));
        let target = world.spawn((
            Transform::default(),
            Collider2D {
                half_extents: Vec2::splat(0.5),
            },
        ));
        for (x, expected) in [
            (-1., None),
            (-0.75, Some(0.)),
            (0.75, Some(0.)),
            (0.999, Some(0.004)),
            (1., Some(0.005)),
            (1.01, Some(0.015)),
        ] {
            world.get::<&mut Transform>(target)?.position.x = x;
            let query = ColliderInspection2D::new(&world);
            for dir in [Vec2::X, Vec2::ZERO] {
                let expected = expected.filter(|d| *d == 0. || dir != Vec2::ZERO);
                let mut hits = Vec::new();
                query.body_cast_list(body, BodyCast2D::new(dir), Default::default(), &mut hits)?;
                assert_eq!(
                    hits.len(),
                    usize::from(expected.is_some()),
                    "x={x}, dir={dir:?}"
                );
                if let Some(distance) = expected {
                    assert!((hits[0].distance - distance).abs() < 1e-5);
                    assert!(hits[0].normal.abs_diff_eq(-Vec2::X * x.signum(), 1e-5));
                }
            }
        }
        Ok(())
    }

    #[test]
    fn native_compound_body_casts_keep_duplicates_and_select_nearest_for_arrays() -> Result<()> {
        let mut world = World::new();
        let box_shape = || Collider2D {
            half_extents: Vec2::splat(0.5),
        };
        let circle = || CircleCollider2D {
            radius: 0.5,
            offset: Vec2::ZERO,
        };
        let body = world.spawn((Transform::default(), Rigidbody2D::default(), box_shape()));
        world.spawn((Transform::at(Vec3::X), SceneParent(body), circle()));
        let far = world.spawn((Transform::at(Vec3::X * 7.), box_shape()));
        let both = world.spawn((Transform::at(Vec3::X * 4.), box_shape(), circle()));
        let nested = world.spawn((
            Transform::at(Vec3::X * 9.),
            SceneParent(body),
            Rigidbody2D::default(),
            box_shape(),
        ));
        let inspection = ColliderInspection2D::new(&world);
        let filter = Some(PhysicsFilter2D::default());
        for (pose, distances) in [
            (
                None,
                [2.995, 3.005, 5.995, 7.995, 2.005, 2.015, 5.005, 7.005],
            ),
            (
                Some(PhysicsPose2D {
                    position: Vec2::X,
                    radians: std::f32::consts::PI,
                }),
                [1.995, 2.005, 4.995, 6.995, 3.005, 3.015, 6.005, 8.005],
            ),
        ] {
            let cast = BodyCast2D {
                pose,
                distance: 20.,
                ..BodyCast2D::new(Vec2::X)
            };
            let mut list = Vec::new();
            assert_eq!(inspection.body_cast_list(body, cast, filter, &mut list)?, 8);
            for (i, hit) in list.iter().enumerate() {
                assert_eq!(hit.collider.entity, [both, both, far, nested][i % 4]);
                assert!(hit
                    .point
                    .abs_diff_eq(Vec2::X * [3.4975, 3.5075, 6.4975, 8.4975][i % 4], 0.00002));
                assert!(hit.normal.abs_diff_eq(-Vec2::X, 0.00002));
                assert!((hit.fraction - distances[i] / 20.).abs() < 1e-5);
                assert!(hit.centroid.abs_diff_eq(
                    Vec2::X * distances[i] + pose.unwrap_or_default().position,
                    0.00002
                ));
                assert!(
                    (hit.distance - distances[i]).abs() < 0.00002,
                    "hit {i} {hit:?}"
                );
            }
            assert_eq!(
                &inspection.body_cast_in(body, cast, filter, allocator_api2::alloc::Global)?[..],
                &list
            );
            list.sort_by(hit_order);
            for capacity in 0..=9 {
                let mut out = vec![list[7]; capacity];
                let n = inspection.body_cast_into(body, cast, filter, &mut out)?;
                assert_eq!(n, capacity.min(8));
                assert_eq!(&out[..n], &list[..n]);
            }
        }
        Ok(())
    }
}
