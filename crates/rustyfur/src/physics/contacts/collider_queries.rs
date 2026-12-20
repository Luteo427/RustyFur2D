use super::*;
use crate::physics::geometry::PhysicsGeometry2D;

#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd, Hash)]
pub enum ColliderKind2D {
    Box,
    Circle,
    Capsule,
    Polygon,
    Edge,
    Compound,
    Tilemap,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd, Hash)]
pub struct ColliderKey2D {
    pub entity: Entity,
    pub kind: ColliderKind2D,
}
impl ColliderKey2D {
    pub fn exists(self, world: &World) -> bool {
        let Ok(owner) = world.entity(self.entity) else {
            return false;
        };
        match self.kind {
            ColliderKind2D::Box => owner.has::<Collider2D>(),
            ColliderKind2D::Circle => owner.has::<CircleCollider2D>(),
            ColliderKind2D::Capsule => owner.has::<CapsuleCollider2D>(),
            ColliderKind2D::Polygon => owner.has::<PolygonCollider2D>(),
            ColliderKind2D::Edge => owner.has::<EdgeCollider2D>(),
            ColliderKind2D::Compound => owner.has::<CompoundCollider2D>(),
            ColliderKind2D::Tilemap => owner.has::<Grid2D>() && owner.has::<Tilemap2D>(),
        }
    }
}

/// Arguments shared by the legacy layer-mask and depth overloads of Collider2D.Raycast.
#[derive(Clone, Copy, Debug)]
pub struct ColliderRayOptions2D {
    pub distance: f32,
    pub layer_mask: u32,
    pub min_depth: f32,
    pub max_depth: f32,
}

impl Default for ColliderRayOptions2D {
    fn default() -> Self {
        Self { distance: f32::INFINITY, layer_mask: u32::MAX,
            min_depth: f32::NEG_INFINITY, max_depth: f32::INFINITY }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ColliderHit2D {
    pub collider: ColliderKey2D,
    pub point: Vec2,
    pub normal: Vec2,
    pub distance: f32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ColliderDistance2D {
    pub point_a: Vec2,
    pub point_b: Vec2,
    /// Contact normal on the second collider, pointing toward the first when separated.
    pub normal: Vec2,
    /// Negative when the shapes penetrate.
    pub distance: f32,
}

fn hit_order(a: &ColliderHit2D, b: &ColliderHit2D) -> std::cmp::Ordering {
    a.distance
        .total_cmp(&b.distance)
        .then(a.collider.cmp(&b.collider))
}

impl Geometry {
    pub(super) fn tagged_pieces(&self) -> impl Iterator<Item = (ColliderKind2D, &ConvexShape)> {
        self.components().flat_map(|(key, pieces)| pieces.iter().map(move |piece| (key.kind, piece)))
    }
    pub(super) fn components(&self) -> impl Iterator<Item = (ColliderKey2D, &[ConvexShape])> {
        use ColliderKind2D::*;
        let mut start = 0;
        [Box, Circle, Capsule, Polygon, Edge, Compound, Tilemap]
            .into_iter()
            .zip(self.component_ends)
            .filter_map(move |(kind, end)| {
                let parts = &self.pieces[start..end];
                start = end;
                (!parts.is_empty()).then_some((
                    ColliderKey2D {
                        entity: self.entity,
                        kind,
                    },
                    parts,
                ))
            })
    }
}

impl PhysicsQuery2D {
    pub(super) fn component_at(
        &self,
        source: ColliderKey2D,
        pose: Option<(Vec2, f32)>,
    ) -> Option<(&[ConvexShape], Option<Vec<ConvexShape>>)> {
        let object = self.object(source.entity)?;
        let (_, pieces) = object.components().find(|(key, _)| *key == source)?;
        let transformed = match pose {
            Some((position, rotation)) if position.is_finite() && rotation.is_finite() => Some(
                pieces
                    .iter()
                    .map(|p| p.repositioned(object.position, position, rotation - object.rotation))
                    .collect(),
            ),
            Some(_) => return None,
            None => None,
        };
        Some((pieces, transformed))
    }

    /// Includes scene-layer and pair overrides captured with this query.
    pub fn components_can_contact(&self, a: ColliderKey2D, b: ColliderKey2D) -> bool {
        let (Some(first), Some(second)) = (self.object(a.entity), self.object(b.entity)) else {
            return false;
        };
        let eligible = |g: &Geometry, kind| {
            g.settings.collider_is_trigger(kind, g.trigger)
                || g.contact_body_type == BodyType2D::Dynamic
                || (g.contact_body_type == BodyType2D::Kinematic
                    && g.settings.full_kinematic_contacts)
        };
        (eligible(first, a.kind) || eligible(second, b.kind))
            && first.components().any(|(key, _)| key == a)
            && second.components().any(|(key, _)| key == b)
            && crate::physics::policy::components_allow(
                self.policy.as_deref(),
                a,
                first.settings,
                b,
                second.settings,
            )
    }

    pub fn component_distance(
        &self,
        a: ColliderKey2D,
        pose_a: Option<(Vec2, f32)>,
        b: ColliderKey2D,
        pose_b: Option<(Vec2, f32)>,
    ) -> Option<ColliderDistance2D> {
        if a == b {
            return None;
        }
        let (original_a, moved_a) = self.component_at(a, pose_a)?;
        let (original_b, moved_b) = self.component_at(b, pose_b)?;
        let mut closest: Option<ColliderDistance2D> = None;
        for first in moved_a.as_deref().unwrap_or(original_a) {
            for second in moved_b.as_deref().unwrap_or(original_b) {
                let Some(candidate) = super::legacy_distance::measure(first, second) else { continue };
                if closest.is_none_or(|best| candidate.distance < best.distance) {
                    closest=Some(candidate);
                }
            }
        }
        closest
    }

    pub fn component_closest_point(&self, key: ColliderKey2D, point: Vec2) -> Option<Vec2> {
        if !point.is_finite() {
            return None;
        }
        self.component_at(key, None)?
            .0
            .iter()
            .map(|part| part.closest_point(point))
            .min_by(|a, b| {
                a.distance_squared(point)
                    .total_cmp(&b.distance_squared(point))
            })
    }

    pub fn component_overlaps_point(&self, key: ColliderKey2D, point: Vec2) -> bool {
        self.component_closest_point(key, point) == Some(point)
    }

    pub fn overlap_component_at(
        &self,
        source: ColliderKey2D,
        pose: Option<(Vec2, f32)>,
        filter: PhysicsFilter2D,
    ) -> Vec<ColliderKey2D> {
        let mut hits = Vec::new();
        self.visit_overlapping_component(source, pose, filter, |key| {
            hits.push(key);
            true
        });
        hits
    }
    pub fn overlap_component_in<A: allocator_api2::alloc::Allocator>(
        &self,
        source: ColliderKey2D,
        pose: Option<(Vec2, f32)>,
        filter: PhysicsFilter2D,
        allocator: A,
    ) -> allocator_api2::vec::Vec<ColliderKey2D, A> {
        let mut hits = allocator_api2::vec::Vec::new_in(allocator);
        self.visit_overlapping_component(source, pose, filter, |key| {
            hits.push(key);
            true
        });
        hits
    }
    /// Writes overlaps in depth order and returns the number of occupied slots.
    pub fn overlap_component_into(
        &self,
        source: ColliderKey2D,
        pose: Option<(Vec2, f32)>,
        filter: PhysicsFilter2D,
        output: &mut [ColliderKey2D],
    ) -> usize {
        let mut written = 0;
        if !output.is_empty() {
            self.visit_overlapping_component(source, pose, filter, |key| {
                output[written] = key;
                written += 1;
                written < output.len()
            });
        }
        written
    }
    pub(super) fn visit_overlapping_component(
        &self,
        source: ColliderKey2D,
        pose: Option<(Vec2, f32)>,
        filter: PhysicsFilter2D,
        mut visit: impl FnMut(ColliderKey2D) -> bool,
    ) {
        let Some((pieces, transformed)) = self.component_at(source, pose) else {
            return;
        };
        let moving = transformed.as_deref().unwrap_or(pieces);
        for &index in self.indices_in_depth_order() {
            let object = &self.objects[index];
            if !self.accepts(object, filter) {
                continue;
            }
            for (key, targets) in object.components() {
                if key != source
                    && moving
                        .iter()
                        .any(|a| targets.iter().any(|b| a.contact(b).is_some()))
                    && !visit(key)
                {
                    return;
                }
            }
        }
    }

    /// One match per collider component, sorted by depth with stable ties.
    pub fn overlap_components(
        &self,
        geometry: &PhysicsGeometry2D,
        filter: PhysicsFilter2D,
    ) -> Vec<ColliderKey2D> {
        let geometry = geometry.convex();
        let mut hits = Vec::new();
        for object in self.filtered(filter) {
            for (key, parts) in object.components() {
                if parts.iter().any(|part| part.contact(&geometry).is_some()) {
                    hits.push((object.depth, key));
                }
            }
        }
        hits.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
        hits.into_iter().map(|(_, key)| key).collect()
    }

    fn cast_components(
        &self,
        filter: PhysicsFilter2D,
        cast: impl Fn(ColliderKey2D, &ConvexShape) -> Option<(f32, Vec2, Vec2)>,
    ) -> Vec<ColliderHit2D> {
        let mut hits = Vec::new();
        self.visit_cast_hits(filter, cast, |hit| hits.push(hit));
        hits.sort_by(hit_order);
        hits
    }

    pub(super) fn visit_cast_hits(
        &self,
        filter: PhysicsFilter2D,
        cast: impl Fn(ColliderKey2D, &ConvexShape) -> Option<(f32, Vec2, Vec2)>,
        mut visit: impl FnMut(ColliderHit2D),
    ) {
        for object in self.filtered(filter) {
            for (collider, parts) in object.components() {
                if let Some((distance, normal, point)) = parts
                    .iter()
                    .filter_map(|part| cast(collider, part))
                    .filter(|(_, normal, _)| !self.ranges.filters_normal(*normal))
                    .min_by(|a, b| a.0.total_cmp(&b.0))
                {
                    visit(ColliderHit2D {
                        collider,
                        distance,
                        normal,
                        point,
                    });
                }
            }
        }
    }

    /// Sweeps a single attached collider. Other colliders attached to its entity
    /// are eligible when ignore_siblings is false. The source itself never hits.
    pub fn cast_component(
        &self,
        source: ColliderKey2D,
        direction: Vec2,
        distance: f32,
        filter: PhysicsFilter2D,
        ignore_siblings: bool,
    ) -> Vec<ColliderHit2D> {
        self.cast_component_at(source, None, direction, distance, filter, ignore_siblings)
    }

    /// Overrides the world pivot and rotation (radians) for this query only.
    pub fn cast_component_at(
        &self,
        source: ColliderKey2D,
        pose: Option<(Vec2, f32)>,
        direction: Vec2,
        distance: f32,
        filter: PhysicsFilter2D,
        ignore_siblings: bool,
    ) -> Vec<ColliderHit2D> {
        let mut hits = Vec::new();
        self.visit_component_cast(
            source,
            pose,
            direction,
            distance,
            filter,
            ignore_siblings,
            |hit| hits.push(hit),
        );
        hits.sort_by(hit_order);
        hits
    }

    /// Sweeps from the current pose and stores hits in the caller's allocator.
    pub fn cast_component_in<A: allocator_api2::alloc::Allocator>(
        &self,
        source: ColliderKey2D,
        direction: Vec2,
        distance: f32,
        filter: PhysicsFilter2D,
        ignore_siblings: bool,
        allocator: A,
    ) -> allocator_api2::vec::Vec<ColliderHit2D, A> {
        self.cast_component_at_in(
            source, None, direction, distance, filter, ignore_siblings, allocator,
        )
    }

    /// Sweeps from an optional world pose without changing the query snapshot.
    pub fn cast_component_at_in<A: allocator_api2::alloc::Allocator>(
        &self,
        source: ColliderKey2D,
        pose: Option<(Vec2, f32)>,
        direction: Vec2,
        distance: f32,
        filter: PhysicsFilter2D,
        ignore_siblings: bool,
        allocator: A,
    ) -> allocator_api2::vec::Vec<ColliderHit2D, A> {
        let mut hits = allocator_api2::vec::Vec::new_in(allocator);
        self.visit_component_cast(
            source, pose, direction, distance, filter, ignore_siblings, |hit| hits.push(hit),
        );
        hits.sort_unstable_by(hit_order);
        hits
    }

    /// Writes the nearest hits in distance order and leaves the unused tail untouched.
    pub fn cast_component_into(
        &self,
        source: ColliderKey2D,
        direction: Vec2,
        distance: f32,
        filter: PhysicsFilter2D,
        ignore_siblings: bool,
        output: &mut [ColliderHit2D],
    ) -> usize {
        let mut count = 0;
        if output.is_empty() {
            return count;
        }
        self.visit_component_cast(
            source,
            None,
            direction,
            distance,
            filter,
            ignore_siblings,
            |hit| {
                let at = output[..count].partition_point(|other| !hit_order(other, &hit).is_gt());
                if at < output.len() {
                    let end = count.min(output.len() - 1);
                    output.copy_within(at..end, at + 1);
                    output[at] = hit;
                    count = (count + 1).min(output.len());
                }
            },
        );
        count
    }

    fn visit_component_cast(
        &self,
        source: ColliderKey2D,
        pose: Option<(Vec2, f32)>,
        direction: Vec2,
        distance: f32,
        filter: PhysicsFilter2D,
        ignore_siblings: bool,
        visit: impl FnMut(ColliderHit2D),
    ) {
        let Some(unit) = direction.try_normalize() else {
            return;
        };
        if !(distance >= 0.) {
            return;
        }
        let Some((moving, transformed)) = self.component_at(source, pose) else {
            return;
        };
        let moving = transformed.as_deref().unwrap_or(moving);
        self.visit_cast_hits(
            filter,
            |key, target| {
                if key == source || (ignore_siblings && key.entity == source.entity) {
                    return None;
                }
                moving
                    .iter()
                    .filter_map(|part| target.cast_shape(part, Vec2::ZERO, unit, distance))
                    .filter(|(_, normal, _)| !self.ranges.filters_normal(*normal))
                    .min_by(|a, b| a.0.total_cmp(&b.0))
            },
            visit,
        );
    }

    /// Default filter for Collider2D.Raycast, including the Ignore Raycast layer.
    pub fn component_ray_filter(&self) -> PhysicsFilter2D {
        PhysicsFilter2D {
            include_triggers: self.queries_hit_triggers,
            ..Default::default()
        }
    }

    /// Casts from the collider pivot plus its authored offset. Sibling colliders are eligible.
    fn rays_from_component(
        &self,
        source: ColliderKey2D,
        direction: Vec2,
        length: f32,
        filter: PhysicsFilter2D,
        ranges: ContactRanges2D,
    ) -> impl Iterator<Item = RayHit2D> + '_ {
        let origin = self.ray_origins.get(&source).copied();
        let unit = direction.normalize_or_zero() * length.signum();
        let length = length.abs();
        let at_origin = unit == Vec2::ZERO || length == 0.;
        self.ray_objects()
            .filter(move |object| {
                !ranges.filters_depth(object.depth)
                    && !filter.filters_layer(object.settings.layer)
                    && filter.ignore != Some(object.entity)
            })
            .flat_map(move |object| {
                object.components().filter_map(move |(key, pieces)| {
                    let trigger = object
                        .settings
                        .collider_is_trigger(key.kind, object.trigger);
                    if key == source
                        || !direction.is_finite()
                        || length.is_nan()
                        || (trigger && (!self.queries_hit_triggers || !filter.include_triggers))
                    {
                        return None;
                    }
                    let origin = origin?;
                    let (distance, normal) = pieces
                        .iter()
                        .filter_map(|piece| {
                            if at_origin {
                                (piece.closest_point(origin) == origin).then_some((0., Vec2::ZERO))
                            } else {
                                piece.raycast(origin, unit, length)
                            }
                        })
                        .filter(|(_, normal)| !ranges.filters_normal(*normal))
                        .min_by(|a, b| a.0.total_cmp(&b.0))?;
                    Some(RayHit2D {
                        revision: object.revision(key.kind),
                        entity: key.entity,
                        kind: key.kind,
                        distance,
                        normal,
                        point: origin + unit * distance,
                        fraction: RayHit2D::cast_fraction(distance, length),
                    })
                })
            })
    }

    pub fn raycast_from_component_with_options(
        &self,
        source: ColliderKey2D,
        direction: Vec2,
        options: ColliderRayOptions2D,
        output: &mut [RayHit2D],
    ) -> usize {
        let filter = PhysicsFilter2D {
            mask: options.layer_mask,
            ..self.component_ray_filter()
        };
        let mut ranges = ContactRanges2D::default();
        let (a, b) = (options.min_depth, options.max_depth);
        if a.is_nan() || b.is_nan() {
            return 0;
        }
        ranges.depth = Some([a.min(b), a.max(b)]);
        Self::write_ordered_hits(
            self.rays_from_component(source, direction, options.distance, filter, ranges),
            output, true,
        )
    }

    pub fn raycast_from_component_into(
        &self,
        source: ColliderKey2D,
        direction: Vec2,
        length: f32,
        filter: PhysicsFilter2D,
        output: &mut [RayHit2D],
    ) -> usize {
        Self::write_ordered_hits(
            self.rays_from_component(source, direction, length, filter, self.ranges),
            output, true,
        )
    }

    pub fn raycast_from_component_list(
        &self,
        source: ColliderKey2D,
        direction: Vec2,
        length: f32,
        filter: PhysicsFilter2D,
        output: &mut Vec<RayHit2D>,
    ) -> usize {
        output.clear();
        output.extend(self.rays_from_component(source, direction, length, filter, self.ranges));
        output.sort_by(|a, b| {
            a.distance
                .total_cmp(&b.distance)

        });
        output.len()
    }

    pub fn raycast_from_component_in<A: allocator_api2::alloc::Allocator>(
        &self,
        source: ColliderKey2D,
        direction: Vec2,
        length: f32,
        filter: PhysicsFilter2D,
        allocator: A,
    ) -> allocator_api2::vec::Vec<RayHit2D, A> {
        let mut output = allocator_api2::vec::Vec::new_in(allocator);
        output.extend(self.rays_from_component(source, direction, length, filter, self.ranges));
        output.sort_by(|a, b| {
            a.distance
                .total_cmp(&b.distance)

        });
        output
    }

    pub fn raycast_components(
        &self,
        origin: Vec2,
        direction: Vec2,
        distance: f32,
        filter: PhysicsFilter2D,
    ) -> Vec<ColliderHit2D> {
        let Some(unit) = direction.try_normalize() else {
            return Vec::new();
        };
        if !origin.is_finite() || !(distance >= 0.) {
            return Vec::new();
        }
        self.cast_components(filter, |_, part| {
            part.raycast(origin, unit, distance)
                .map(|(d, n)| (d, n, origin + unit * d))
        })
    }

    pub fn sweep_components(
        &self,
        moving: &PhysicsGeometry2D,
        direction: Vec2,
        distance: f32,
        filter: PhysicsFilter2D,
    ) -> Vec<ColliderHit2D> {
        let Some(unit) = direction.try_normalize() else {
            return Vec::new();
        };
        if !(distance >= 0.) {
            return Vec::new();
        }
        let moving = moving.convex();
        self.cast_components(filter, |_, part| {
            part.cast_shape(&moving, Vec2::ZERO, unit, distance)
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn component_ray_uses_offset_skips_source_and_keeps_siblings() {
        let mut world = World::new();
        let owner = world.spawn((Transform::default(), Collider2D { half_extents: Vec2::new(1., 3.) },
            CircleCollider2D { radius: 0.5, offset: Vec2::new(0.,2.) }));
        let wall = world.spawn((Transform { position: glam::vec3(7.,2.,0.), ..Default::default() },
            Collider2D { half_extents: Vec2::splat(0.5) }));
        let query = PhysicsQuery2D::new(&world);
        let source = ColliderKey2D { entity: owner, kind: ColliderKind2D::Circle };
        let hits = query.raycast_from_component_in(source, Vec2::X, 10., Default::default(), allocator_api2::alloc::Global);
        assert_eq!(hits.len(), 2);
        assert_eq!((hits[0].entity, hits[0].kind, hits[0].distance), (owner, ColliderKind2D::Box, 0.));
        assert_eq!((hits[1].entity,hits[1].point,hits[1].fraction),(wall,Vec2::new(6.5,2.),0.65));
        let mut one = [hits[1]];
        assert_eq!(query.raycast_from_component_into(source,Vec2::X,10.,Default::default(),&mut one),1);
        assert_eq!(one[0],hits[0]);
        let mut list = one.to_vec();
        assert_eq!(query.raycast_from_component_list(source,Vec2::ZERO,10.,Default::default(),&mut list),1);
        assert_eq!((list[0].entity,list[0].normal,list[0].distance),(owner,Vec2::ZERO,0.));
        {
            let mut transform = world.get::<&mut Transform>(owner).unwrap();
            transform.rotation = glam::Quat::from_rotation_z(std::f32::consts::FRAC_PI_2);
            transform.scale.y = 3.;
        }
        let query = PhysicsQuery2D::new(&world);
        query.raycast_from_component_list(source, Vec2::X, 10., Default::default(), &mut list);
        assert!((list[0].distance - 5.).abs() < 1e-5);
    }

    #[test]
    fn component_rays_transform_offsets_and_reverse_negative_lengths() {
        let mut world = World::new();
        let offset = Vec2::new(0.5, 1.);
        let t = Transform {
            position: glam::vec3(3., 1., 0.),
            scale: glam::vec3(2., 3., 1.),
            rotation: glam::Quat::from_rotation_z(std::f32::consts::FRAC_PI_2),
        };
        let e = world.spawn((
            t,
            Collider2D {
                half_extents: Vec2::ONE,
            },
            PolygonCollider2D {
                points: vec![Vec2::ZERO, Vec2::X, Vec2::Y],
                ..Default::default()
            },
            EdgeCollider2D {
                radius: 0.,
                points: vec![Vec2::ZERO, Vec2::X],
            },
            CollisionSettings2D {
                offsets: ColliderOffsets2D {
                    box_offset: offset,
                    polygon: offset,
                    edge: offset,
                    ..Default::default()
                },
                ..Default::default()
            },
        ));
        let wall = world.spawn((
            Transform::at(glam::vec3(12., 0., 0.)),
            Collider2D {
                half_extents: Vec2::new(1., 50.),
            },
            CollisionSettings2D {
                layer: 8,
                ..Default::default()
            },
        ));
        let query = PhysicsQuery2D::new(&world);
        let filter = PhysicsFilter2D {
            mask: 1 << 8,
            ..Default::default()
        };
        for kind in [
            ColliderKind2D::Box,
            ColliderKind2D::Polygon,
            ColliderKind2D::Edge,
        ] {
            let key = ColliderKey2D { entity: e, kind };
            for (dir, len) in [(Vec2::X, 100.), (-Vec2::X * 2., -100.)] {
                let hits = query.raycast_from_component_in(
                    key,
                    dir,
                    len,
                    filter,
                    allocator_api2::alloc::Global,
                );
                assert_eq!(hits.len(), 1);
                assert_eq!(hits[0].entity, wall);
                assert!((hits[0].distance - 11.).abs() < 1e-5);
                assert!(hits[0].point.abs_diff_eq(Vec2::new(11., 2.), 1e-5));
                assert!((hits[0].fraction - 0.11).abs() < 1e-6);
            }
        }
    }

    #[test]
    fn collider_ray_options_accept_reversed_depth_and_keep_nearest_prefix() {
        let mut world = World::new();
        let collider = Collider2D {
            half_extents: Vec2::splat(0.5),
        };
        let src = ColliderKey2D {
            entity: world.spawn((Transform::default(), collider)),
            kind: ColliderKind2D::Box,
        };
        let walls = [(5., 1.), (4., 0.), (3., -1.)]
            .map(|(x, z)| world.spawn((Transform::at(glam::vec3(x, 0., z)), collider)));
        let mut q = PhysicsQuery2D::new(&world);
        let mut hits = [RayHit2D {
            revision: ColliderRevision::default(),
            entity: src.entity,
            kind: src.kind,
            distance: 0.,
            fraction: 0.,
            point: Vec2::ZERO,
            normal: Vec2::ZERO,
        }; 3];
        q.ranges.set_normal_angle(0., 45.).unwrap();
        let options = ColliderRayOptions2D {
            min_depth: 1.,
            max_depth: 0.,
            ..Default::default()
        };
        assert_eq!(
            q.raycast_from_component_with_options(src, Vec2::X, options, &mut hits),
            2
        );
        assert_eq!(
            (hits[0].entity, hits[1].entity, hits[2].entity),
            (walls[1], walls[0], src.entity)
        );
        assert_eq!(
            q.raycast_from_component_with_options(src, Vec2::X, Default::default(), &mut hits[..1]),
            1
        );
        assert_eq!((hits[0].entity, hits[0].fraction), (walls[2], 2.5));
    }

    #[test]
    fn empty_and_disabled_sources_can_emit_rays_until_the_object_is_inactive() {
        let mut world = World::new();
        let owner = world.spawn((
            Transform::default(),
            PolygonCollider2D {
                no_paths: true,
                ..Default::default()
            },
            CollisionSettings2D::default(),
        ));
        let wall = world.spawn((
            Transform::at(glam::vec3(4., 0., 0.)),
            Collider2D {
                half_extents: Vec2::ONE,
            },
        ));
        let source = ColliderKey2D {
            entity: owner,
            kind: ColliderKind2D::Polygon,
        };
        let mut q = PhysicsQuery2D::new(&world);
        let mut result = Vec::new();
        for enabled in [true, false] {
            world
                .get::<&mut CollisionSettings2D>(owner)
                .unwrap()
                .set_collider_enabled(source.kind, enabled);
            q.sync_transforms(&world);
            assert_eq!(
                q.raycast_from_component_list(
                    source,
                    Vec2::X,
                    100.,
                    q.component_ray_filter(),
                    &mut result
                ),
                1
            );
            assert_eq!(result[0].entity, wall);
        }
        world
            .insert_one(owner, crate::motion::InactiveSceneObject)
            .unwrap();
        q.sync_transforms(&world);
        assert_eq!(
            q.raycast_from_component_list(
                source,
                Vec2::X,
                100.,
                q.component_ray_filter(),
                &mut result
            ),
            0
        );
    }

    #[test]
    fn ray_trigger_filter_combines_global_switch_with_individual_components() {
        let mut world = World::new();
        let e = world.spawn((
            Transform::default(),
            Collider2D {
                half_extents: Vec2::ONE,
            },
        ));
        let source = ColliderKey2D {
            entity: e,
            kind: ColliderKind2D::Box,
        };
        let mut settings = CollisionSettings2D {
            layer: 2,
            ..Default::default()
        };
        settings.set_collider_trigger(ColliderKind2D::Circle, Some(true));
        world.spawn((
            Transform::at(glam::vec3(4., 0., 0.)),
            Collider2D {
                half_extents: Vec2::ONE,
            },
            CircleCollider2D {
                radius: 0.5,
                offset: Vec2::ZERO,
            },
            settings,
        ));
        let mut q = PhysicsQuery2D::new(&world);
        let mut list = Vec::new();
        let filter = q.component_ray_filter();
        assert_eq!(
            q.raycast_from_component_list(source, Vec2::X, 10., filter, &mut list),
            2
        );
        q.queries_hit_triggers = false;
        assert_eq!(
            q.raycast_from_component_list(source, Vec2::X, 10., filter, &mut list),
            1
        );
        assert_eq!(list[0].kind, ColliderKind2D::Box);
        q.queries_hit_triggers = true;
        q.ranges.set_normal_angle(0., 45.).unwrap();
        assert_eq!(
            q.raycast_from_component_list(source, Vec2::X, 10., filter, &mut list),
            0
        );
    }

    #[test]
    fn native_body_types_triggers_and_self_contact() {
        for first in [
            BodyType2D::Static,
            BodyType2D::Kinematic,
            BodyType2D::Dynamic,
        ] {
            for second in [
                BodyType2D::Static,
                BodyType2D::Kinematic,
                BodyType2D::Dynamic,
            ] {
                for (trigger, full) in [(false, false), (true, false), (false, true)] {
                    let mut w = World::new();
                    let make = |w: &mut World, kind, full| ColliderKey2D {
                        entity: w.spawn((
                            Transform::default(),
                            Collider2D {
                                half_extents: Vec2::ONE,
                            },
                            Rigidbody2D {
                                body_type: kind,
                                ..Default::default()
                            },
                            CollisionSettings2D {
                                full_kinematic_contacts: full,
                                ..Default::default()
                            },
                        )),
                        kind: ColliderKind2D::Box,
                    };
                    let a = make(&mut w, first, full);
                    let b = make(&mut w, second, false);
                    if trigger {
                        w.insert_one(b.entity, TriggerZone2D).unwrap();
                    }
                    let q = PhysicsQuery2D::new(&w);
                    let solo =
                        first == BodyType2D::Dynamic || (full && first == BodyType2D::Kinematic);
                    let pair = solo || trigger || second == BodyType2D::Dynamic;
                    assert_eq!(q.components_can_contact(a, a), solo);
                    assert_eq!(q.components_can_contact(a, b), pair);
                    assert_eq!(q.components_can_contact(b, a), pair);
                }
            }
        }
    }

    #[test]
    fn child_body_masks_and_unrelated_override_layers_use_native_priority() -> anyhow::Result<()> {
        use crate::physics::policy::*;
        let mut w = World::new();
        let parent = w.spawn((
            Rigidbody2D::default(),
            Transform::default(),
            CollisionSettings2D {
                body_include_layers: 1 << 9,
                ..Default::default()
            },
        ));
        let shape = Collider2D {
            half_extents: Vec2::ONE,
        };
        let a = ColliderKey2D {
            entity: w.spawn((
                Transform::default(),
                shape,
                crate::components::SceneParent(parent),
                CollisionSettings2D {
                    layer: 8,
                    ..Default::default()
                },
            )),
            kind: ColliderKind2D::Box,
        };
        let b = ColliderKey2D {
            entity: w.spawn((
                Transform::default(),
                shape,
                CollisionSettings2D {
                    layer: 9,
                    ..Default::default()
                },
            )),
            kind: ColliderKind2D::Box,
        };
        ignore_layer_collision(&mut w, 8, 9, true)?;
        for (unrelated, priority, result) in [
            (0, 10, true),
            (1 << 3, 10, false),
            (1 << 3, 0, false),
            (1 << 3, -1, true),
        ] {
            set_collider_layer_override(
                &mut w,
                b,
                ColliderLayerOverride2D {
                    include: unrelated,
                    priority,
                    ..Default::default()
                },
            )?;
            assert_eq!(PhysicsQuery2D::new(&w).components_can_contact(a, b), result);
        }
        w.get::<&mut CollisionSettings2D>(a.entity)?
            .set_collider_enabled(a.kind, false);
        assert!(!PhysicsQuery2D::new(&w).components_can_contact(a, b));
        Ok(())
    }

    #[test]
    fn native_layer_overrides_apply_to_selected_collider_and_touch_records() -> anyhow::Result<()> {
        use crate::physics::policy::*;
        let mut w = World::new();
        let box_collider = Collider2D {
            half_extents: Vec2::ONE,
        };
        let owner = w.spawn((
            Transform::default(),
            Rigidbody2D::default(),
            box_collider,
            CircleCollider2D {
                radius: 1.,
                offset: Vec2::ZERO,
            },
            CollisionSettings2D {
                layer: 8,
                ..Default::default()
            },
        ));
        let a = ColliderKey2D {
            entity: owner,
            kind: ColliderKind2D::Box,
        };
        let sibling = ColliderKey2D {
            kind: ColliderKind2D::Circle,
            ..a
        };
        let b = ColliderKey2D {
            entity: w.spawn((
                Transform::default(),
                box_collider,
                CollisionSettings2D {
                    layer: 9,
                    ..Default::default()
                },
            )),
            kind: ColliderKind2D::Box,
        };
        ignore_layer_collision(&mut w, 8, 9, true)?;
        let check = |w: &World, pair, other| {
            let q = PhysicsQuery2D::new(w);
            assert_eq!(q.components_can_contact(a, b), pair);
            assert_eq!(q.components_can_contact(b, a), pair);
            assert_eq!(q.components_can_contact(sibling, b), other);
            let mut tracker = CollisionTracker2D::default();
            tracker.update(w);
            assert_eq!(
                tracker.is_touching(TouchingSelection2D::Collider(a), Some(b)),
                pair
            );
            assert_eq!(
                tracker.is_touching(TouchingSelection2D::Collider(sibling), Some(b)),
                other
            );
        };
        check(&w, false, false);
        w.get::<&mut CollisionSettings2D>(owner)?
            .body_include_layers = 1 << 9;
        check(&w, true, true);
        let override_a = ColliderLayerOverride2D {
            include: 1 << 9,
            exclude: 1 << 9,
            priority: 0,
        };
        set_collider_layer_override(&mut w, a, override_a)?;
        check(&w, false, true);
        set_collider_layer_override(
            &mut w,
            a,
            ColliderLayerOverride2D {
                exclude: 0,
                ..override_a
            },
        )?;
        set_collider_layer_override(
            &mut w,
            b,
            ColliderLayerOverride2D {
                exclude: 1 << 8,
                ..Default::default()
            },
        )?;
        check(&w, false, false);
        set_collider_layer_override(
            &mut w,
            a,
            ColliderLayerOverride2D {
                exclude: 0,
                priority: 1,
                ..override_a
            },
        )?;
        check(&w, true, false);
        ignore_collider_collision(&mut w, a, b, true)?;
        check(&w, false, false);
        ignore_collider_collision(&mut w, a, b, false)?;
        check(&w, true, false);
        Ok(())
    }

    #[test]
    fn contact_groups_survive_serialization_and_respect_ignored_pairs() -> anyhow::Result<()> {
        let mut world = World::new();
        let filter = CollisionSettings2D {
            mask: 0,
            group_index: 3,
            ..Default::default()
        };
        let saved = ron::to_string(&filter)?;
        let decoded: CollisionSettings2D = ron::from_str(&saved)?;
        assert_eq!(decoded, filter);
        let spawn = |w: &mut World| ColliderKey2D {
            entity: w.spawn((
                Transform::default(),
                Collider2D {
                    half_extents: Vec2::ONE,
                },
                decoded, Rigidbody2D::default(),
            )),
            kind: ColliderKind2D::Box,
        };
        let (a, b) = (spawn(&mut world), spawn(&mut world));
        let initial = PhysicsQuery2D::new(&world);
        assert!(initial.components_can_contact(a, b));
        crate::physics::policy::ignore_collision(&mut world, a.entity, b.entity, true)?;
        assert!(!PhysicsQuery2D::new(&world).components_can_contact(a, b));
        assert!(initial.components_can_contact(a, b));
        Ok(())
    }

    #[test]
    fn component_overlap_writes_sorted_prefix_and_retains_unused_slots() {
        let mut world = World::new();
        let mut spawn = |x, z| ColliderKey2D {
            entity: world.spawn((
                Transform::at(Vec2::new(x, 0.).extend(z)),
                Collider2D { half_extents: Vec2::ONE },
            )),
            kind: ColliderKind2D::Box,
        };
        let source = spawn(0., 0.);
        let far = spawn(5., 8.);
        let near = spawn(5., -4.);
        let query = PhysicsQuery2D::new(&world);
        let pose = Some((Vec2::new(5., 0.), 0.));
        let filter = PhysicsFilter2D::default();
        let alloc = allocator_api2::alloc::Global;
        assert!(query.overlap_component_in(source, None, filter, alloc).is_empty());
        assert_eq!(&query.overlap_component_in(source, pose, filter, alloc)[..], &[near, far]);
        for capacity in 0..=3 {
            let mut out = [source; 3];
            let count = query.overlap_component_into(source, pose, filter, &mut out[..capacity]);
            assert_eq!(count, capacity.min(2));
            assert_eq!(&out[..count], &[near, far][..count]);
            assert!(out[count..].iter().all(|key| *key == source));
        }
    }

    #[test]
    fn two_collider_components_on_one_entity_are_reported_individually() -> anyhow::Result<()> {
        let mut world = World::new();
        let entity = world.spawn((
            Transform::at(Vec2::ZERO.extend(0.)),
            Collider2D {
                half_extents: Vec2::ONE,
            },
            CircleCollider2D {
                radius: 0.5,
                offset: Vec2::ZERO,
            },
        ));
        let query = PhysicsQuery2D::new(&world);
        let keys =
            query.overlap_components(&PhysicsGeometry2D::point(Vec2::ZERO)?, Default::default());
        assert_eq!(
            keys,
            [
                ColliderKey2D {
                    entity,
                    kind: ColliderKind2D::Box
                },
                ColliderKey2D {
                    entity,
                    kind: ColliderKind2D::Circle
                }
            ]
        );
        let hits = query.raycast_components(Vec2::new(-2., 0.), Vec2::X, 4., Default::default());
        let point = Vec2::new(0.9, 0.);
        assert!(query.component_overlaps_point(keys[0], point));
        assert!(!query.component_overlaps_point(keys[1], point));
        assert_eq!(
            query.overlap_component_at(keys[1], None, Default::default()),
            vec![keys[0]]
        );
        assert!(
            query
                .overlap_component_at(keys[1], Some((Vec2::splat(4.), 0.)), Default::default())
                .is_empty()
        );
        let distance = query
            .component_distance(keys[0], None, keys[1], Some((Vec2::new(4., 0.), 0.)))
            .unwrap();
        assert!((distance.distance - 2.49).abs() < 1e-5);
        assert!(distance.normal.distance(-Vec2::X) < 1e-5);
        assert!(distance.point_a.distance(Vec2::X * 1.01) < 1e-5);
        assert!(distance.point_b.distance(Vec2::new(3.5, 0.)) < 1e-5);
        assert!(
            query
                .component_distance(keys[0], None, keys[1], None)
                .unwrap()
                .distance
                < 0.
        );
        let with_siblings = query.cast_component(keys[0], Vec2::X, 2., Default::default(), false);
        assert_eq!(with_siblings.len(), 1);
        assert_eq!(with_siblings[0].collider, keys[1]);
        assert!(
            query
                .cast_component(keys[0], Vec2::X, 2., Default::default(), true)
                .is_empty()
        );
        let mut output = [with_siblings[0]; 2];
        assert_eq!(
            query.cast_component_into(keys[0], Vec2::X, 2., Default::default(), false, &mut output),
            1
        );
        assert_eq!(output[0], with_siblings[0]);
        let from_left = query.cast_component_at(
            keys[1],
            Some((Vec2::new(-4., 0.), 0.)),
            Vec2::X,
            5.,
            Default::default(),
            false,
        );
        assert_eq!(from_left.len(), 1);
        let allocator = crate::memory::MemoryLabel::new("Collider cast");
        let current = query.cast_component_in(keys[0], Vec2::X, 2., Default::default(), false, &allocator);
        assert_eq!(allocator.reserved_bytes(), current.capacity() * std::mem::size_of::<ColliderHit2D>());
        assert_eq!(current.as_slice(), with_siblings);
        drop(current);
        assert_eq!(allocator.reserved_bytes(), 0);
        let posed = query.cast_component_at_in(keys[1], Some((Vec2::new(-4., 0.), 0.)),
            Vec2::X, 5., Default::default(), false, &allocator);
        assert_eq!(posed.as_slice(), from_left);
        drop(posed);
        let empty = query.cast_component_in(keys[0], Vec2::X, 2., Default::default(), true, &allocator);
        assert_eq!(empty.capacity(), 0);
        assert_eq!(allocator.reserved_bytes(), 0);
        assert!((from_left[0].distance - 2.5).abs() < 1e-5);
        assert_eq!(hits.len(), 2);
        assert_eq!(hits[0].collider, keys[0]);
        assert!((hits[1].distance - 1.5).abs() < 1e-5);
        Ok(())
    }
}
