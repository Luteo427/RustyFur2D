mod edge_contact;
use super::CollisionShape2D;
use crate::components::{EdgeCollider2D, PolygonCollider2D, Transform};
use glam::Vec2;

pub(super) struct ConvexShape {
    slot: u64,
    rejected_slots: Option<std::sync::Arc<Vec<u64>>>,
    pub(super) surface: Option<super::defaults::ShapeSurfaceMaterial2D>,
    simulation_filter: Option<(super::mask::ShapeContactFilter2D, super::mask::ContactFilterPolicy2D)>,
    pub(super) chain_neighbors: Option<[Vec2; 2]>,
    pub(super) legacy_edge: Option<[Option<Vec2>;2]>,
    vertices: Vec<Vec2>,
    min: Vec2,
    max: Vec2,
    radius: f32,
}

impl ConvexShape {
    /// Radius of the largest centered disk used to classify fast-moving fixtures.
    pub(super) fn min_extent(&self) -> f32 {
        if self.vertices.len() < 3 {
            return self.radius;
        }
        let Some(center) = self.centroid_from_first_vertex() else { return self.radius };
        let edges = self.vertices.iter().zip(self.vertices.iter().cycle().skip(1));
        self.radius + edges.filter_map(|(&a, &b)| {
            let edge = (b - a).try_normalize()?;
            Some(edge.perp_dot(center - (a - self.vertices[0])).abs())
        }).fold(f32::INFINITY, f32::min)
    }

    fn centroid_from_first_vertex(&self) -> Option<Vec2> {
        let origin = self.vertices[0];
        let mut double_area = 0.;
        let mut moment = Vec2::ZERO;
        for pair in self.vertices[1..].windows(2) {
            let a = pair[0] - origin;
            let b = pair[1] - origin;
            let cross = a.perp_dot(b);
            double_area += cross;
            moment += (a + b) * cross;
        }
        if double_area == 0. {
            return None;
        }
        Some(moment / (3. * double_area))
    }

    pub(super) fn max_distance_from(&self, center: Vec2) -> f32 {
        self.vertices.iter().map(|p| p.distance(center)).fold(0., f32::max) + self.radius
    }
    pub(super) fn core(&self) -> (&[Vec2], f32) { (&self.vertices, self.radius) }
    pub(super) fn translate(&mut self, delta: Vec2) {
        if let Some(ends) = &mut self.legacy_edge {
            for v in ends.iter_mut().flatten() {
                *v += delta;
            }
        }
        self.chain_neighbors = self.chain_neighbors.map(|ends| ends.map(|v| v + delta));
        self.min += delta;
        self.max += delta;
        for point in &mut self.vertices {
            *point += delta;
        }
    }

    pub(super) fn repositioned(&self, pivot: Vec2, position: Vec2, radians: f32) -> Self {
        let rotation = Vec2::from_angle(radians);
        let mut moved = Self::new(
            self.vertices
                .iter()
                .map(|p| position + rotation.rotate(*p - pivot))
                .collect(),
            self.radius,
        );
        moved.chain_neighbors = self.chain_neighbors
            .map(|ends| ends.map(|v| position + rotation.rotate(v - pivot)));
        moved.legacy_edge = self
            .legacy_edge
            .map(|ends| ends.map(|p| p.map(|v| position + rotation.rotate(v - pivot))));
        moved
    }

    pub(super) fn mesh_outline(&self, round_segments: usize) -> Vec<Vec2> {
        if self.radius == 0. {
            return convex_hull(self.vertices.clone());
        }
        // The native six-degree loop accumulates f32 angles. Its final
        // direction falls just short of TAU, leaving a small edge at the seam.
        if self.vertices.len()==1 && round_segments==60 {
            let mut angle=0f32;
            let mut ring=Vec::with_capacity(61);
            for _ in 0..=60 {
                ring.push(self.vertices[0]+self.radius*Vec2::from_angle(angle));
                angle+=std::f32::consts::TAU/60.;
            }
            return convex_hull(ring);
        }
        let mut points = Vec::with_capacity(self.vertices.len() * round_segments);
        for &vertex in &self.vertices {
            for i in 0..round_segments {
                let angle = std::f32::consts::TAU * i as f32 / round_segments as f32;
                points.push(vertex + Vec2::from_angle(angle) * self.radius);
            }
        }
        convex_hull(points)
    }

    /// Coordinate of the support plane and tangent interval of the supporting feature.
    pub(super) fn feature(&self, normal: Vec2, tangent: Vec2, offset: Vec2) -> (f32, f32, f32) {
        let far = self
            .vertices
            .iter()
            .map(|p| p.dot(normal))
            .fold(f32::NEG_INFINITY, f32::max);
        let mut min = f32::INFINITY;
        let mut max = f32::NEG_INFINITY;
        for p in &self.vertices {
            if far - p.dot(normal) <= 1e-5 {
                let v = p.dot(tangent) + offset.dot(tangent);
                min = min.min(v);
                max = max.max(v);
            }
        }
        (far + self.radius + offset.dot(normal), min, max)
    }

    pub(super) fn closest_point(&self, point: Vec2) -> Vec2 {
        let (direction, distance) = nearest_boundary(&self.vertices, point);
        point + direction * (distance - self.radius).max(0.0)
    }

    pub(super) fn separation(&self, other: &Self) -> (Vec2, f32) {
        self.separation_axis(other, false)
    }

    pub(super) fn separation_axis(&self, other: &Self, exact_face: bool) -> (Vec2, f32) {
        let hull = convex_hull(
            other
                .vertices
                .iter()
                .flat_map(|&b| self.vertices.iter().map(move |&a| b - a))
                .collect(),
        );
        let (normal, distance) = boundary_axis(&hull, Vec2::ZERO, exact_face);
        (normal, distance - self.radius - other.radius)
    }

    pub(super) fn accepts_chain_contact(&self, other: &Self, offset: Vec2) -> bool {
        let Some([before, after]) = self.chain_neighbors else { return true };
        let (a, b) = (self.vertices[0], self.vertices[1]);
        let edge = b - a;
        let center = offset + match other.vertices.as_slice() {
            [p] => *p,
            [p, q] => (*p + *q) * 0.5,
            points => points[0] + other.centroid_from_first_vertex().unwrap_or_default(),
        };
        if edge.perp_dot(center - a) > 0. {
            return false;
        }
        if other.vertices.len() == 1 {
            // At a shared projection boundary the preceding edge owns the disk.
            if (center - a).dot(edge) <= 0. && (center - a).dot(a - before) <= 0. {
                return false;
            }
            if (center - b).dot(edge) >= 0. && (center - b).dot(after - b) > 0. {
                return false;
            }
        } else {
            // Clip flat and concave joins to the projected core. At a convex
            // corner use the closest feature's normal to choose the edge.
            for (endpoint, toward, neighbor, start) in [
                (a, edge, a - before, true),
                (b, -edge, after - b, false),
            ] {
                let turn = if start { neighbor.perp_dot(edge) } else { edge.perp_dot(neighbor) };
                if turn <= 0. {
                    if other.vertices.iter().all(|&p| (p + offset - endpoint).dot(toward) < -1e-6) {
                        return false;
                    }
                } else if (center - endpoint).dot(toward) <= 0. {
                    let (axis, _) = boundary_axis(&other.vertices, endpoint - offset, true);
                    if (start && axis.dot(neighbor) <= 0.) || (!start && axis.dot(neighbor) > 0.) {
                        return false;
                    }
                }
            }
        }
        true
    }

    /// The adjacent segment owns the disk when its centre lies in the
    /// adjacent endpoint region. A centre on the shared boundary is accepted.
    pub(super) fn accepts_edge_contact(&self, other: &Self, relative_offset: Vec2) -> bool {
        if !self.accepts_chain_contact(other, relative_offset) {
            return false;
        }
        let (Some([before, after]), [center]) = (self.legacy_edge, other.vertices.as_slice())
        else {
            return true;
        };
        let (a, b) = (self.vertices[0], self.vertices[1]);
        let center = *center + relative_offset;
        let edge = b - a;
        if (center - a).dot(edge) <= 0. && before.is_some_and(|p| (p - a).dot(center - a) > 0.) {
            return false;
        }
        if (center - b).dot(edge) >= 0. && after.is_some_and(|p| (p - b).dot(center - b) > 0.) {
            return false;
        }
        true
    }

    /// Skin belongs to polygonal features in the legacy collision pipeline.
    /// It affects contact surfaces without moving the authored vertices.
    pub(super) fn legacy_contact_skin(&self, other: &Self) -> f32 {
        if self.legacy_edge.is_some() || (other.legacy_edge.is_some() && self.vertices.len() >= 3) {
            0.01
        } else {
            0.
        }
    }

    pub(super) fn contact(&self, other: &Self) -> Option<(Vec2, f32)> {
        let (a_min, a_max) = self.bounds();
        let (b_min, b_max) = other.bounds();
        if !self.accepts_edge_contact(other, Vec2::ZERO) || !other.accepts_edge_contact(self, Vec2::ZERO)
        {
            return None;
        }
        let margin = self.legacy_contact_skin(other) + other.legacy_contact_skin(self);
        let tolerance = Vec2::splat(1e-5 + margin);
        if (a_min - b_max).cmpgt(tolerance).any() || (b_min - a_max).cmpgt(tolerance).any() {
            return None;
        }
        if self.legacy_edge.is_some() && other.vertices.len() >= 3 {
            let face = self.edge_polygon_contact(other);
            if self.radius == 0. || face.is_some() { return face; }
        }
        if other.legacy_edge.is_some() && self.vertices.len() >= 3 {
            let face = other.edge_polygon_contact(self).map(|(n, d)| (-n, d));
            if other.radius == 0. || face.is_some() { return face; }
        }
        let (normal, separation) = self.separation(other);
        let penetration = margin - separation;
        (penetration >= -1e-5).then_some((normal, penetration.max(0.0)))
    }

    pub(super) fn raycast(
        &self,
        origin: Vec2,
        direction: Vec2,
        distance: f32,
    ) -> Option<(f32, Vec2)> {
        self.raycast_expanded(origin, direction, distance, 0.0)
    }

    pub(super) fn raycast_expanded(
        &self,
        origin: Vec2,
        direction: Vec2,
        distance: f32,
        radius: f32,
    ) -> Option<(f32, Vec2)> {
        let (min, max) = self.bounds();
        if distance.is_finite() {
            let end = origin + direction * distance;
            if (origin.min(end) - Vec2::splat(radius)).cmpgt(max).any()
                || (origin.max(end) + Vec2::splat(radius)).cmplt(min).any()
            {
                return None;
            }
        }
        let across = direction.perp();
        let vertices: Vec<_> = self
            .vertices
            .iter()
            .map(|&point| {
                let relative = point - origin;
                Vec2::new(relative.dot(direction), relative.dot(across))
            })
            .collect();
        let [near, far] = rounded_slice(&vertices, 0, 0.0, self.radius + radius)?;
        if far < 0.0 || near > distance {
            return None;
        }
        if near <= 0.0 {
            return Some((0.0, -direction));
        }
        let point = origin + direction * near;
        let (normal, _) = nearest_boundary(&self.vertices, point);
        Some((near, -normal))
    }

    /// Cast a shape centred at the local origin against this world-space obstacle.
    pub(super) fn cast_shape(
        &self,
        moving: &Self,
        origin: Vec2,
        direction: Vec2,
        distance: f32,
    ) -> Option<(f32, Vec2, Vec2)> {
        let hull = convex_hull(
            self.vertices
                .iter()
                .flat_map(|&target| moving.vertices.iter().map(move |&offset| target - offset))
                .collect(),
        );
        let expanded = Self::new(hull, self.radius + moving.radius);
        let (at, normal) = expanded.raycast(origin, direction, distance)?;
        let tangent = normal.perp();
        let center = origin + at * direction;
        let (plane, low, high) = self.feature(normal, tangent, Vec2::ZERO);
        let (_, other_low, other_high) = moving.feature(-normal, tangent, center);
        let along = (low.max(other_low) + high.min(other_high)) * 0.5;
        Some((
            at,
            normal,
            normal * plane + tangent * along.clamp(low, high),
        ))
    }

    /// High-level Physics2D sweeps use polygon skin and a target separation of three linear slops.
    pub(super) fn cast_region(
        &self,
        moving: &Self,
        direction: Vec2,
        limit: f32,
        initial: bool,
    ) -> Option<(f32, Vec2, Vec2)> {
        self.cast_with_skin(moving, direction, limit, initial, None)
    }

    pub(super) fn cast_body_shape(
        &self, moving: &Self, direction: Vec2, limit: f32, initial: bool, axes: (Vec2, Vec2),
    ) -> Option<(f32, Vec2, Vec2)> {
        self.cast_with_skin(moving, direction, limit, initial, Some(axes))
    }

    fn cast_with_skin(
        &self, moving: &Self, direction: Vec2, limit: f32, initial: bool, body_axes: Option<(Vec2, Vec2)>,
    ) -> Option<(f32, Vec2, Vec2)> {
        const SLOP: f32 = 0.005;
        let skin = |shape: &Self| {
            if shape.radius == 0. && shape.vertices.len() >= 2 {
                2. * SLOP
            } else {
                0.
            }
        };
        let (target_skin, moving_skin) = (skin(self), skin(moving));
        let hull = convex_hull(
            self.vertices
                .iter()
                .flat_map(|&t| moving.vertices.iter().map(move |&m| t - m))
                .collect(),
        );
        let target_radius = self.radius + target_skin;
        let moving_radius = moving.radius + moving_skin;
        let (inward, core_distance) = nearest_boundary(&hull, Vec2::ZERO);
        let combined = target_radius + moving_radius;
        let cast_radius = (combined - 3. * SLOP).max(SLOP);
        let initial_radius = match body_axes {
            None => cast_radius + SLOP * 0.25,
            Some(_) if initial => cast_radius,
            Some(_) => combined,
        };
        let (distance, normal) = if core_distance <= initial_radius {
            if !initial {
                return None;
            }
            let normal = if body_axes.is_none() && core_distance < 0. {
                // Region boxes start at their lower left corner. Preserve the
                // local edge order for equal-depth axes even after rotation.
                let source = &moving.vertices;
                let mut candidate = None;
                for (&a, &b) in source.iter().zip(source.iter().cycle().skip(1)) {
                    let Some(mut axis) = (b-a).perp().try_normalize() else { continue };
                    if source.len() == 2 { axis = -axis; }
                    let extent = self.vertices.iter().map(|&v| (v-a).dot(axis)).fold(f32::NEG_INFINITY, f32::max);
                    if (extent + core_distance).abs() <= 1e-6 {
                        candidate = Some(axis);
                        break;
                    }
                }
                candidate.or_else(|| self.penetration_face_normal(moving, core_distance, false, Vec2::X)).unwrap_or(-inward)
            } else if let Some((source_x, target_x)) = body_axes.filter(|_| core_distance < 0.) {
                moving.penetration_face_normal(self, core_distance, true, source_x)
                    .or_else(|| self.penetration_face_normal(moving, core_distance, false, target_x))
                    .unwrap_or(-inward)
            } else {
                -inward
            };
            (0., normal)
        } else {
            if direction == Vec2::ZERO {
                return None;
            }
            if body_axes.is_some() {
                let proxy = Self::new(hull, cast_radius);
                let (at, _) = proxy.raycast(Vec2::ZERO, direction, limit)?;
                // Recover the supporting face before projecting slide travel.
                // A tiny skin makes a point-difference normal unstable on long edges.
                let (axis, _) = boundary_axis(&proxy.vertices, at * direction, true);
                (at, -axis)
            } else {
                // Advance to the separating plane, then recompute the closest
                // feature. At a grazing contact the linear tolerance matters
                // well before the exact ray/rounded-hull intersection.
                let mut travel = 0.;
                let mut axis = inward;
                let mut gap = core_distance - cast_radius;
                for _ in 0..20 {
                    if gap <= SLOP * 0.25 { break; }
                    let speed = direction.dot(axis);
                    if speed <= 0. { return None; }
                    travel += gap / speed;
                    if !travel.is_finite() || travel > limit { return None; }
                    let (next, separation) = boundary_axis(&hull, travel * direction, true);
                    axis = next;
                    gap = separation - cast_radius;
                }
                if gap > SLOP * 0.25 { return None; }
                (travel, -axis)
            }
        };
        let tangent = normal.perp();
        let (a, lo_a, hi_a) = self.feature(normal, tangent, Vec2::ZERO);
        let (b, lo_b, hi_b) = moving.feature(-normal, tangent, distance * direction);
        let plane = 0.5 * (a + target_skin - b - moving_skin);
        let along = 0.5 * (lo_a.max(lo_b) + hi_a.min(hi_b));
        Some((distance, normal, normal * plane + tangent * along))
    }

    // At equal penetration depths the body's face order breaks the tie. Using
    // the world-space Minkowski hull order here would change the normal when
    // both colliders turn rigidly together.
    fn penetration_face_normal(&self, other: &Self, core_distance: f32, moving: bool, axis: Vec2) -> Option<Vec2> {
        let count = self.vertices.len();
        if count < 3 { return None; }
        // A physics hull begins at its rightmost vertex in body coordinates.
        // On a vertical support face the lower endpoint comes first.
        let mut first = 0;
        for i in 1..count {
            let delta = self.vertices[i] - self.vertices[first];
            let dx = delta.dot(axis);
            if dx > 1e-6 || (dx.abs() <= 1e-6 && delta.dot(axis.perp()) < 0.) { first = i; }
        }
        for i in first..first+count {
            let start = self.vertices[i % count];
            let edge = self.vertices[(i + 1) % count] - start;
            let Some(outward) = (-edge.perp()).try_normalize() else { continue; };
            let separation = other.vertices.iter().map(|&v| (v-start).dot(outward)).fold(f32::INFINITY, f32::min);
            if (separation - core_distance).abs() <= 1e-6 {
                return Some(if moving { -outward } else { outward });
            }
        }
        None
    }

    pub(super) fn sweep(&self, other: &Self, travel: Vec2) -> Option<(f32, Vec2)> {
        self.sweep_at_radius(
            other,
            travel,
            self.radius
                + other.radius
                + (self.legacy_contact_skin(other) + other.legacy_contact_skin(self)),
            false,
        )
    }

    // During continuous collision detection the moving fixture contributes
    // its convex core. Only the obstacle selects the blocking side. Contact
    // generation still applies the full ghost-vertex rules on both fixtures.
    pub(super) fn accepts_swept_pair(&self, obstacle: &Self, offset: Vec2) -> bool {
        if self.legacy_edge.is_some() && !self.accepts_edge_contact(obstacle, -offset) {
            return false;
        }
        if obstacle.chain_neighbors.is_some() {
            let a = obstacle.vertices[0];
            let edge = obstacle.vertices[1] - a;
            let center = match self.vertices.as_slice() {
                [p] => *p,
                [p, q] => (*p + *q) * 0.5,
                points => points[0] + self.centroid_from_first_vertex().unwrap_or_default(),
            };
            return edge.perp_dot(center + offset - a) <= 0.;
        }
        obstacle.accepts_edge_contact(self, offset)
    }

    pub(super) fn time_of_impact(&self, other: &Self, travel: Vec2) -> Option<(f32, Vec2)> {
        let target = (self.radius
            + other.radius
            + (self.legacy_contact_skin(other) + other.legacy_contact_skin(self))
            - 0.005)
            .max(0.005);
        self.sweep_at_radius(other, travel, target, true)
    }

    fn sweep_at_radius(&self, other: &Self, travel: Vec2, radius: f32, continuous: bool) -> Option<(f32, Vec2)> {
        let distance = travel.length();
        if distance <= 1e-5 {
            return None;
        }
        let extra = Vec2::splat((radius - self.radius - other.radius).max(0.));
        let (a_min, a_max) = self.bounds();
        let (b_min, b_max) = other.bounds();
        if (a_min + travel.min(Vec2::ZERO)).cmpgt(b_max + extra).any()
            || (a_max + travel.max(Vec2::ZERO)).cmplt(b_min - extra).any()
        {
            return None;
        }
        let hull = convex_hull(
            other
                .vertices
                .iter()
                .flat_map(|&b| self.vertices.iter().map(move |&a| b - a))
                .collect(),
        );
        let shape = Self::new(hull, radius);
        let (at, normal) = shape.raycast(Vec2::ZERO, travel / distance, distance)?;
        let fraction = at / distance;
        let delta = travel * fraction;
        if continuous {
            return self.accepts_swept_pair(other, delta).then_some((fraction, -normal));
        }
        (self.accepts_edge_contact(other, -delta) && other.accepts_edge_contact(self, delta))
            .then_some((fraction, -normal))
    }

    pub(super) fn new(vertices: Vec<Vec2>, radius: f32) -> Self {
        let (min, max) = vertices.iter().fold(
            (Vec2::splat(f32::INFINITY), Vec2::splat(f32::NEG_INFINITY)),
            |(min, max), &p| (min.min(p), max.max(p)),
        );
        Self {
            slot: 0,
            rejected_slots: None,
            surface: None,
            simulation_filter: None,
            chain_neighbors: None,
            legacy_edge: None,
            vertices,
            min,
            max,
            radius,
        }
    }

    pub(super) fn primitive(center: Vec2, shape: CollisionShape2D) -> Self {
        let center = center + shape.offset;
        let h = shape.half_extents;
        let vertices = if h.x > 0.0 && h.y > 0.0 {
            vec![
                center - h,
                center + Vec2::new(h.x, -h.y),
                center + h,
                center + Vec2::new(-h.x, h.y),
            ]
        } else if h != Vec2::ZERO {
            vec![center - h, center + h]
        } else {
            vec![center]
        };
        Self::new(vertices, shape.radius)
    }

    pub(super) fn rotated_primitive(
        transform: Transform,
        origin: Vec2,
        shape: CollisionShape2D,
    ) -> Self {
        let local = Self::primitive(Vec2::ZERO, shape);
        let position = transform.position.truncate() - origin;
        let rotation =
            glam::Quat::from_rotation_z(transform.rotation.to_euler(glam::EulerRot::XYZ).2);
        Self::new(
            local
                .vertices
                .into_iter()
                .map(|point| position + (rotation * point.extend(0.0)).truncate())
                .collect(),
            local.radius,
        )
    }

    /// Vertices already in world axes, optionally relative to the body's position.
    pub(super) fn attached<'a>(
        transform: Transform,
        origin: Vec2,
        polygon: Option<&'a PolygonCollider2D>,
        edge: Option<&'a EdgeCollider2D>,
    ) -> impl Iterator<Item = Self> + 'a {
        let matrix = transform.matrix();
        let translation = transform.position.truncate() - origin;
        let map_point =
            move |&p: &Vec2| matrix.transform_vector3(p.extend(0.0)).truncate() + translation;
        let polygons=polygon.and_then(|p|p.convex_paths().ok()).unwrap_or_default().into_iter()
            .map(move |vertices|Self::new(vertices.iter().map(map_point).collect(),0.));
        let edges = edge.into_iter().flat_map(move |edge| {
            edge.segments(transform.scale.truncate())
                .map(move |pair| Self::new(pair.iter().map(map_point).collect(), edge.radius))
        });
        polygons.into_iter().chain(edges)
    }

    pub(super) fn bounds(&self) -> (Vec2, Vec2) {
        let radius = Vec2::splat(self.radius);
        (self.min - radius, self.max + radius)
    }

    pub(super) fn compound(
        transform: Transform,
        origin: Vec2,
        compound: Option<&crate::object_components::CompoundCollider2D>,
        include_triggers: bool,
    ) -> impl Iterator<Item = Self> + '_ {
        compound.into_iter().flat_map(move |compound| {
            compound
                .polygons
                .iter()
                .flat_map(move |polygon| Self::attached(transform, origin, Some(polygon), None))
                .chain(
                    compound
                        .edges
                        .iter()
                        .flat_map(move |edge| Self::attached(transform, origin, None, Some(edge))),
                )
                .chain(compound.fixtures.iter().filter(move |(_, f)| include_triggers || !f.is_trigger).map(move |(&slot, fixture)| {
                    let pose = super::geometry::PhysicsPose2D {
                        position: transform.position.truncate() - origin,
                        radians: transform.rotation.to_euler(glam::EulerRot::XYZ).2,
                    };
                    let mut part = fixture.simulation_geometry(pose);
                    part.slot = slot;
                    part.surface = fixture.defined_surface.then_some(fixture.surface);
                    part.rejected_slots = fixture.rejected_slots.clone();
                    part.simulation_filter = Some((fixture.contact_filter, fixture.filter_policy));
                    part
                }))
        })
    }

    // Explicit distance, overlap and cast queries keep their own filters.
    pub(super) fn fixture_slot(&self) -> Option<u64> {
        self.simulation_filter.map(|_| self.slot)
    }

    pub(super) fn vetoed(&self, other: &Self) -> bool {
        self.rejected_slots.as_ref().is_some_and(|v| v.contains(&other.slot))
            || other.rejected_slots.as_ref().is_some_and(|v| v.contains(&self.slot))
    }

    /// The full shape may already intersect a rejected obstacle at the
    /// start of a fast step. Its center can still cross a new boundary.
    pub(super) fn center_probe(&self) -> Self {
        let center = match self.vertices.as_slice() {
            [a] => *a,
            [a,b] => (*a + *b) * 0.5,
            _ => self.vertices[0] + self.centroid_from_first_vertex().unwrap_or_default(),
        };
        Self::new(vec![center], 0.)
    }

    pub(super) fn simulation_allows(&self, other: &Self) -> bool {
        match (self.simulation_filter, other.simulation_filter) {
            (Some((a, policy)), Some((b, _))) => a.can_contact_with(b, policy)
                && !self.vetoed(other),
            _ => true,
        }
    }

    pub(super) fn overlaps(&self, other: &Self) -> bool {
        let points = self
            .vertices
            .iter()
            .flat_map(|&a| other.vertices.iter().map(move |&b| a - b));
        let hull = convex_hull(points.collect());
        if hull.len() >= 3
            && hull
                .iter()
                .zip(hull.iter().cycle().skip(1))
                .all(|(&a, &b)| (b - a).perp_dot(-a) >= 0.0)
        {
            return true;
        }

        let radius = self.radius + other.radius;
        hull.iter()
            .zip(hull.iter().cycle().skip(1))
            .any(|(&a, &b)| {
                let edge = b - a;
                let length_squared = edge.length_squared();
                let t = if length_squared > 0.0 {
                    (-a.dot(edge) / length_squared).clamp(0.0, 1.0)
                } else {
                    0.0
                };
                (a + edge * t).length_squared() <= radius * radius
            })
    }

    pub(super) fn limit_against_primitive(
        &self,
        center: Vec2,
        shape: CollisionShape2D,
        position: Vec2,
        axis: usize,
        travel: f32,
    ) -> f32 {
        let shape_center = center + shape.offset;
        let extent = shape.half_extents + Vec2::splat(shape.radius + self.radius);
        if !possible_hit(
            shape_center - extent - self.max,
            shape_center + extent - self.min,
            position,
            axis,
            travel,
        ) {
            return travel;
        }
        Self::limit(
            self,
            &Self::primitive(center, shape),
            position,
            axis,
            travel,
        )
    }

    pub(super) fn limit(
        moving: &Self,
        obstacle: &Self,
        position: Vec2,
        axis: usize,
        travel: f32,
    ) -> f32 {
        let other = 1 - axis;
        let radius = moving.radius + obstacle.radius;
        let min = obstacle.min - moving.max - Vec2::splat(radius);
        let max = obstacle.max - moving.min + Vec2::splat(radius);
        if !possible_hit(min, max, position, axis, travel) {
            return travel;
        }
        // Translation-space collision shape: obstacle minus the moving shape, then
        // expanded by the sum of their rounding radii.
        let points = obstacle
            .vertices
            .iter()
            .flat_map(|&point| moving.vertices.iter().map(move |&vertex| point - vertex));
        let hull = convex_hull(points.collect());
        let coordinate = position[other];
        let Some([low, high]) = rounded_slice(&hull, axis, coordinate, radius) else {
            return travel;
        };
        super::limit_travel(travel, low - position[axis], high - position[axis])
    }
}

// Outside the hull the vector points toward it. Inside it points toward the interior.
pub(super) fn nearest_boundary(points: &[Vec2], sample: Vec2) -> (Vec2, f32) {
    boundary_axis(points, sample, false)
}

fn boundary_axis(points: &[Vec2], sample: Vec2, exact_face: bool) -> (Vec2, f32) {
    let edges = || points.iter().zip(points.iter().cycle().skip(1));
    let inside = points.len() >= 3 && edges().all(|(&a, &b)| (b - a).perp_dot(sample - a) >= 0.0);
    let mut nearest = Vec2::ZERO;
    let mut inward = Vec2::X;
    let mut best = f32::INFINITY;
    for (&a, &b) in edges() {
        let edge = b - a;
        let t = if edge.length_squared() > 0.0 {
            ((sample - a).dot(edge) / edge.length_squared()).clamp(0.0, 1.0)
        } else {
            0.0
        };
        let difference = a + edge * t - sample;
        if difference.length_squared() < best {
            best = difference.length_squared();
            // Normalizing a tiny difference of two world positions can tilt
            // a face normal enough to select only one endpoint as support.
            nearest = if exact_face && t > 0. && t < 1. {
                let perpendicular = edge.perp();
                perpendicular * perpendicular.dot(difference).signum()
            } else {
                difference
            };
            inward = edge.perp().try_normalize().unwrap_or(Vec2::X);
        }
    }
    let (axis, sign) = if inside {
        (-nearest, -1.0)
    } else {
        (nearest, 1.0)
    };
    (axis.try_normalize().unwrap_or(inward), best.sqrt() * sign)
}

fn possible_hit(min: Vec2, max: Vec2, position: Vec2, axis: usize, travel: f32) -> bool {
    let other = 1 - axis;
    position[other] > min[other]
        && position[other] < max[other]
        && position[axis] + travel.max(0.0) >= min[axis]
        && position[axis] + travel.min(0.0) <= max[axis]
}

pub(super) fn convex_hull(mut points: Vec<Vec2>) -> Vec<Vec2> {
    points.sort_unstable_by(|a, b| a.x.total_cmp(&b.x).then(a.y.total_cmp(&b.y)));
    points.dedup();
    if points.len() <= 2 {
        return points;
    }
    let mut hull = Vec::with_capacity(points.len() + 1);
    append_half(&mut hull, points.iter().copied(), 0);
    let upper_start = hull.len() - 1;
    append_half(&mut hull, points.iter().rev().skip(1).copied(), upper_start);
    hull.pop();
    hull
}

fn append_half(hull: &mut Vec<Vec2>, points: impl Iterator<Item = Vec2>, start: usize) {
    for point in points {
        while hull.len().saturating_sub(start) >= 2 {
            let last = hull[hull.len() - 1];
            let before = hull[hull.len() - 2];
            if (last - before).perp_dot(point - last) > 0.0 {
                break;
            }
            hull.pop();
        }
        hull.push(point);
    }
}

fn rounded_slice(points: &[Vec2], axis: usize, at: f32, radius: f32) -> Option<[f32; 2]> {
    let mut interval = polygon_slice(points, axis, at);
    if radius > 0.0 {
        let other = 1 - axis;
        for &vertex in points {
            let distance = (vertex[other] - at).abs();
            if distance <= radius {
                let width = ((radius - distance) * (radius + distance)).sqrt();
                merge_interval(&mut interval, [vertex[axis] - width, vertex[axis] + width]);
            }
        }
        for (&a, &b) in points.iter().zip(points.iter().cycle().skip(1)) {
            if let Some(tangent) = (b - a).try_normalize() {
                let normal = tangent.perp() * radius;
                if let Some(slice) =
                    polygon_slice(&[a - normal, b - normal, b + normal, a + normal], axis, at)
                {
                    merge_interval(&mut interval, slice);
                }
            }
        }
    }
    interval
}

fn polygon_slice(points: &[Vec2], axis: usize, at: f32) -> Option<[f32; 2]> {
    let other = 1 - axis;
    let mut interval = None;
    for (&a, &b) in points.iter().zip(points.iter().cycle().skip(1)) {
        if !(a[other].min(b[other])..=a[other].max(b[other])).contains(&at) {
            continue;
        }
        if a[other] == b[other] {
            merge_interval(&mut interval, [a[axis].min(b[axis]), a[axis].max(b[axis])]);
        } else {
            let t = (at - a[other]) / (b[other] - a[other]);
            let contact = a[axis] + (b[axis] - a[axis]) * t;
            merge_interval(&mut interval, [contact, contact]);
        }
    }
    interval
}

fn merge_interval(interval: &mut Option<[f32; 2]>, [low, high]: [f32; 2]) {
    let existing = interval.get_or_insert([low, high]);
    existing[0] = existing[0].min(low);
    existing[1] = existing[1].max(high);
}
