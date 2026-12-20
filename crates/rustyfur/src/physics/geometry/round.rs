use super::{CastRayInput2D, GeometryCastHit2D, PhysicsGeometry2D};
use anyhow::Result;
use glam::Vec2;

/// Editable capsule definition in simulation units.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct CapsuleGeometry2D {
    pub center1: Vec2,
    pub center2: Vec2,
    pub radius: f32,
}
impl CapsuleGeometry2D {
    pub fn new(center1: Vec2, center2: Vec2, radius: f32) -> Self {
        Self {
            center1,
            center2,
            radius: radius.max(0.),
        }
    }
    pub fn is_valid(&self) -> bool {
        self.center1.is_finite()
            && self.center2.is_finite()
            && self.radius.is_finite()
            && self.radius >= 0.
            && self.center1.distance_squared(self.center2) > 0.005_f32.powi(2)
    }
    pub fn validated(mut self) -> Self {
        self.radius = self.radius.max(0.);
        let delta = self.center2 - self.center1;
        if delta.length_squared() <= 0.005_f32.powi(2) {
            let axis = if delta.length_squared() > f32::EPSILON {
                delta.normalize()
            } else {
                Vec2::Y
            };
            self.center1 = 0.0026 * axis;
            self.center2 = -self.center1;
        }
        self
    }
    /// Convert this capsule directly, preserving the output allocation domain.
    pub fn to_polygons_in<A: allocator_api2::alloc::Allocator>(
        self,
        pose: super::PhysicsPose2D,
        stride: f32,
        allocator: A,
    ) -> Result<allocator_api2::vec::Vec<super::PolygonGeometry2D, A>> {
        self.shape_proxy()?.to_polygons_in(pose, stride, allocator)
    }
    pub fn shape_proxy(self) -> Result<PhysicsGeometry2D> {
        anyhow::ensure!(self.is_valid(), "Invalid capsule definition");
        PhysicsGeometry2D::capsule(self.center1, self.center2, self.radius)
    }
}

impl crate::physics::composition::PhysicsComposer2D {
    /// Convert one round geometry independently of the composer's stored layers.
    pub fn to_polygons_in<A: allocator_api2::alloc::Allocator>(
        shape: &PhysicsGeometry2D,
        pose: super::PhysicsPose2D,
        stride: f32,
        allocator: A,
    ) -> Result<allocator_api2::vec::Vec<super::PolygonGeometry2D, A>> {
        shape.to_polygons_in(pose, stride, allocator)
    }
}

fn visit_fan(
    contour: &[Vec2],
    remainder_first: bool,
    mut visit: impl FnMut(&[Vec2]) -> Result<()>,
) -> Result<()> {
    let mut start = 1;
    while start + 1 < contour.len() {
        let triangles = contour.len() - start - 1;
        let batch = if start == 1 && remainder_first {
            1 + (triangles - 1) % 6
        } else {
            triangles.min(6)
        };
        let end = start + batch + 1;
        let mut vertices = [contour[0]; 8];
        let count = end - start + 1;
        vertices[1..count].copy_from_slice(&contour[start..end]);
        visit(&vertices[..count])?;
        start = end - 1;
    }
    Ok(())
}

#[cfg(test)]
fn polygon_area(ring: &[Vec2]) -> f64 {
    if ring.len() < 3 {
        return 0.;
    }
    let origin = ring[0].as_dvec2();
    ring[1..]
        .windows(2)
        .map(|p| (p[0].as_dvec2() - origin).perp_dot(p[1].as_dvec2() - origin))
        .sum::<f64>()
        .abs()
        * 0.5
}

#[path = "round_sweep.rs"]
mod sweep;

impl PhysicsGeometry2D {
    /// Tessellates a disk or capsule at an angular stride (in radians).
    /// Each returned convex fixture has at most eight vertices.
    pub fn to_polygons(&self, pose: super::PhysicsPose2D, stride: f32) -> Result<Vec<Self>> {
        let contour = self.round_contour(pose, stride)?;
        if self.vertices().len() == 1 && self.radius() <= 0.02 {
            return Ok(Vec::new());
        }
        let mut polygons = Vec::new();
        visit_fan(&contour, false, |vertices| {
            polygons.push(Self::polygon(vertices.to_vec())?);
            Ok(())
        })?;
        Ok(polygons)
    }

    /// Editable fixtures in the caller's allocator. Unlike the precision
    /// mesh above, each fixture passes through the physics hull tolerances.
    pub fn to_polygons_in<A: allocator_api2::alloc::Allocator>(
        &self,
        pose: super::PhysicsPose2D,
        stride: f32,
        allocator: A,
    ) -> Result<allocator_api2::vec::Vec<super::PolygonGeometry2D, A>> {
        let contour = self.cooked_contour(pose, stride)?;
        let mut output = allocator_api2::vec::Vec::new_in(allocator);
        if contour.len() < 3 {
            return Ok(output);
        }
        let parts = sweep::partition(&contour)
            .unwrap_or_else(|| crate::polygon::tess_parts(&contour, true));
        for face in parts {
            let polygon = super::PolygonGeometry2D::create(&face, 0.);
            if polygon.is_valid() {
                output.push(polygon);
            }
        }
        Ok(output)
    }

    /// The physics sweep uses accumulated angles. Even a one-bit difference
    /// in an angle can change the diagonal of four nearly cocircular points.
    fn cooked_contour(&self, pose: super::PhysicsPose2D, stride: f32) -> Result<Vec<Vec2>> {
        use crate::physics::math::{atan2, cos_sin};
        use std::f32::consts::{FRAC_PI_2 as Q, TAU};
        self.validate_round(pose, stride)?;
        let radius = self.radius();
        if radius <= 0.01 {
            return Ok(vec![]);
        }
        let rotation = cos_sin(pose.radians);
        let point = |p| pose.position + rotation.rotate(p);
        let mut samples = Vec::new();
        match self.vertices() {
            &[center] => {
                // Rotation moves the disk center but its sampling seam remains on +X.
                let center = point(center);
                let mut angle = 0.;
                while angle < TAU {
                    samples.push(center + radius * cos_sin(angle));
                    angle += stride;
                }
            }
            &[a, b] => {
                let axis = b - a;
                // Measure from the vertical so the two semicircles share
                // the same tangent. Begin at the rightmost cap (lower on ties).
                let start = (2. * Q - atan2(axis.x, axis.y)).rem_euclid(TAU);
                let mut caps = [(b, start + 2. * Q), (a, start)];
                if axis.x < 0. || (axis.x == 0. && axis.y > 0.) {
                    caps.swap(0, 1);
                }
                for (center, start) in caps {
                    for mut angle in [start, start + Q] {
                        let end = angle + Q;
                        while angle < end {
                            samples.push(point(center + radius * cos_sin(angle)));
                            angle += stride;
                        }
                    }
                    samples.push(point(center + radius * cos_sin(start + 2. * Q)));
                }
            }
            _ => unreachable!(),
        }
        anyhow::ensure!(
            samples.iter().all(|v| v.is_finite()),
            "Invalid transformed vertex"
        );
        // Apply the composer's integer clipping grid before the sweep, and
        // the wider physics weld only after convex faces have been produced.
        const GRID: f64 = 10_000_000.;
        let mut grid: Vec<_> = samples
            .into_iter()
            .map(|p| (p.as_dvec2() * GRID).trunc())
            .collect();
        grid.dedup();
        if grid.len() > 1 && grid.first() == grid.last() {
            grid.pop();
        }
        let n = grid.len();
        Ok((0..n)
            .filter_map(|i| {
                let (a, b, c) = (grid[(i + n - 1) % n], grid[i], grid[(i + 1) % n]);
                ((b - a).perp_dot(c - b) != 0.).then(|| (b / GRID).as_vec2())
            })
            .collect())
    }

    fn validate_round(&self, pose: super::PhysicsPose2D, stride: f32) -> Result<()> {
        anyhow::ensure!(
            stride.is_finite() && (0.01..=1.0).contains(&stride),
            "Invalid curve stride"
        );
        anyhow::ensure!(
            pose.position.is_finite() && pose.radians.is_finite(),
            "Invalid polygon pose"
        );
        anyhow::ensure!(self.vertices().len() <= 2, "Expected a circle or capsule");
        Ok(())
    }
    fn round_contour(&self, pose: super::PhysicsPose2D, stride: f32) -> Result<Vec<Vec2>> {
        self.validate_round(pose, stride)?;
        let radius = self.radius();
        if radius <= 0.01 {
            return Ok(Vec::new());
        }
        let mut contour = Vec::new();
        let mut arc = |center: Vec2, axis: Vec2, sweep: f32| {
            for step in 0..(sweep / stride).ceil() as usize {
                let offset = axis.rotate(Vec2::from_angle(step as f32 * stride));
                let p = center + radius * offset;
                if contour
                    .last()
                    .is_none_or(|last: &Vec2| last.distance(p) > 0.005)
                {
                    contour.push(p);
                }
            }
        };
        use std::f32::consts::{FRAC_PI_2, TAU};
        match self.vertices() {
            &[a, b] => {
                let axis = (b - a).normalize();
                for (center, outward) in [(b, axis), (a, -axis)] {
                    arc(center, -outward.perp(), FRAC_PI_2);
                    arc(center, outward, FRAC_PI_2);
                    arc(center, outward.perp(), stride);
                }
            }
            &[center] => arc(center, Vec2::X, TAU),
            _ => unreachable!(),
        }
        if contour.len() > 1 && contour[0].distance(*contour.last().unwrap()) <= 0.005 {
            contour.pop();
        }
        for point in &mut contour {
            *point = pose.point(*point);
            anyhow::ensure!(point.is_finite(), "Invalid transformed vertex");
        }
        Ok(contour)
    }

    pub fn cast_segment_ray(
        &self,
        ray: CastRayInput2D,
        one_sided: bool,
    ) -> Option<GeometryCastHit2D> {
        let &[a, b] = self.vertices() else {
            return None;
        };
        if self.radius() != 0.
            || !ray.origin.is_finite()
            || !ray.translation.is_finite()
            || !ray.max_fraction.is_finite()
        {
            return None;
        }
        let edge = b - a;
        let front = -edge.perp().try_normalize()?;
        let side = front.dot(ray.origin - a);
        if one_sided && side < 0. {
            return None;
        }
        let denominator = front.dot(ray.translation);
        if denominator == 0. {
            return None;
        }
        let fraction = -side / denominator;
        if !(0.0..=ray.max_fraction).contains(&fraction) {
            return None;
        }
        let point = ray.origin + fraction * ray.translation;
        let along = (point - a).dot(edge);
        (along >= 0. && along <= edge.length_squared()).then_some(GeometryCastHit2D {
            fraction,
            point,
            normal: if side < 0. { -front } else { front },
        })
    }

    pub fn cast_ray_input(&self, ray: CastRayInput2D) -> Option<GeometryCastHit2D> {
        self.cast_ray_result(ray).hit
    }

    pub fn cast_ray_result(&self, ray: CastRayInput2D) -> super::GeometryRayResult2D {
        let mut iterations = 0;
        let hit = self.cast_ray_counted(ray, &mut iterations);
        super::GeometryRayResult2D { hit, iterations }
    }

    fn cast_ray_counted(
        &self,
        ray: CastRayInput2D,
        iterations: &mut u32,
    ) -> Option<GeometryCastHit2D> {
        if !ray.origin.is_finite()
            || !ray.translation.is_finite()
            || !ray.max_fraction.is_finite()
            || ray.max_fraction < 0.
        {
            return None;
        }
        let boundary = match self.vertices() {
            &[center] => Some((center, false)),
            &[a, b] if self.radius() > 0. => {
                let edge = b - a;
                let t = (ray.origin - a).dot(edge) / edge.length_squared();
                Some((a + edge * t.clamp(0., 1.), t > 0. && t < 1.))
            }
            &[_, _] => return self.cast_segment_ray(ray, false),
            polygon if polygon.len() >= 3 => {
                if self.radius() == 0. {
                    let mut enter = 0.;
                    let mut exit = ray.max_fraction;
                    let mut normal = Vec2::ZERO;
                    for (&a, &b) in polygon.iter().zip(polygon.iter().cycle().skip(1)) {
                        let outward = -(b - a).perp().normalize();
                        let distance = outward.dot(a - ray.origin);
                        let speed = outward.dot(ray.translation);
                        if speed == 0. {
                            if distance < 0. {
                                return None;
                            }
                        } else {
                            let t = distance / speed;
                            if speed < 0. && t > enter {
                                enter = t;
                                normal = outward;
                            }
                            if speed > 0. {
                                exit = exit.min(t);
                            }
                            if exit < enter {
                                return None;
                            }
                        }
                    }
                    return Some(GeometryCastHit2D {
                        fraction: enter,
                        point: ray.origin + enter * ray.translation,
                        normal,
                    });
                }
                // A rounded polygon uses a point swept against its support
                // vertices, including the solver's initial penetration witness.
                let point = Self::circle(ray.origin, 0.).ok()?;
                let hit = self.cast_proxy_counted(
                    &point,
                    ray.translation,
                    ray.max_fraction,
                    false,
                    iterations,
                )?;
                return Some(GeometryCastHit2D {
                    fraction: hit.fraction,
                    normal: hit.normal,
                    point: hit.point,
                });
            }
            _ => None,
        };
        if let Some((core, flat_side)) = boundary {
            let offset = ray.origin - core;
            let squared = offset.length_squared();
            let radius_squared = self.radius() * self.radius();
            if squared < radius_squared {
                return Some(GeometryCastHit2D {
                    fraction: 0.,
                    point: ray.origin,
                    normal: Vec2::ZERO,
                });
            }
            if squared == radius_squared && radius_squared > 0. {
                let approach = offset.dot(ray.translation);
                if ray.translation == Vec2::ZERO || approach > 0. || (approach == 0. && flat_side) {
                    return None;
                }
                return Some(GeometryCastHit2D {
                    fraction: 0.,
                    point: ray.origin,
                    normal: offset.normalize(),
                });
            }
        }
        let length = ray.translation.length();
        let direction = ray.translation.try_normalize()?;
        let (distance, normal) = self.raycast(ray.origin, direction, length * ray.max_fraction)?;
        Some(GeometryCastHit2D {
            fraction: distance / length,
            normal,
            point: ray.origin + direction * distance,
        })
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    #[cfg(any(
        windows,
        target_os = "linux",
        target_os = "android",
        target_os = "macos",
        target_os = "ios"
    ))]
    fn oriented_round_faces_match_unity() -> Result<()> {
        let mut count = 0;
        for row in include_str!("unity_round_oriented.txt").lines() {
            let mut chunks = row.split(" |");
            let header = chunks.next().unwrap();
            let v: Vec<f32> = header
                .split_whitespace()
                .map(|n| n.parse().unwrap())
                .collect();
            let kind = v[1] as usize;
            let a = Vec2::new(-0.3, 0.7);
            let shape = if kind == 0 {
                PhysicsGeometry2D::circle(a, v[2])?
            } else {
                let b = if v[0] == 0. {
                    match kind {
                        1 => Vec2::new(1.7, 0.7),
                        2 => Vec2::new(-0.3, 2.7),
                        3 => Vec2::new(1.2, -1.3),
                        _ => unreachable!(),
                    }
                } else {
                    a + 2.
                        * [
                            Vec2::X,
                            Vec2::Y,
                            Vec2::NEG_X,
                            Vec2::NEG_Y,
                            Vec2::ONE,
                            Vec2::NEG_ONE,
                            Vec2::new(-1., 1.),
                            Vec2::new(1., -1.),
                        ][kind - 1]
                };
                PhysicsGeometry2D::capsule(a, b, v[2])?
            };
            let pose = super::super::PhysicsPose2D {
                position: Vec2::new(3.1, -1.7),
                radians: v[4],
            };
            let parts = shape.to_polygons_in(pose, v[3], allocator_api2::alloc::Global)?;
            assert_eq!(parts.len(), v[5] as usize, "{header}");
            let area: f64 = parts.iter().map(|p| polygon_area(p.vertices())).sum();
            assert!((area - v[6] as f64).abs() < 1e-5, "{header}");
            let mut unmatched: Vec<_> = parts.iter().map(|p| p.vertices()).collect();
            for chunk in chunks {
                let mut face = Vec::new();
                for pair in chunk.split_whitespace() {
                    let (x, y) = pair.split_once(',').unwrap();
                    face.push(Vec2::new(x.parse()?, y.parse()?));
                }
                let index = unmatched
                    .iter()
                    .position(|ring| {
                        ring.len() == face.len()
                            && (0..ring.len()).any(|start| {
                                face.iter()
                                    .enumerate()
                                    .all(|(i, p)| ring[(start + i) % ring.len()] == *p)
                            })
                    })
                    .unwrap_or_else(|| panic!("{header} missing {face:?}"));
                unmatched.swap_remove(index);
            }
            assert!(unmatched.is_empty());
            count += 1;
        }
        assert_eq!(count, 288);
        Ok(())
    }
    #[test]
    fn small_round_shapes_match_translated_and_rotated_samples() -> Result<()> {
        use crate::physics::composition::PhysicsComposer2D;
        use allocator_api2::alloc::Global;
        let mut matched = [0; 2];
        let mut missed = [0; 2];
        let mut extra = [0; 2];
        let mut area_error = [0.; 2];
        let mut count = 0;
        for row in include_str!("unity_round_small.txt").lines() {
            let v: Vec<f32> = row.split_whitespace().map(|n| n.parse().unwrap()).collect();
            let kind = v[0] as usize;
            let pose = super::super::PhysicsPose2D {
                position: Vec2::new(3.1, -1.7),
                radians: v[3],
            };
            let cap = CapsuleGeometry2D::new(Vec2::ZERO, 2. * Vec2::X, v[1]);
            let shape = if kind == 0 {
                PhysicsGeometry2D::circle(Vec2::ZERO, v[1])?
            } else {
                cap.shape_proxy()?
            };
            let parts = PhysicsComposer2D::to_polygons_in(&shape, pose, v[2], Global)?;
            if kind == 1 {
                assert_eq!(
                    parts.as_slice(),
                    cap.to_polygons_in(pose, v[2], Global)?.as_slice()
                );
            }
            let target = polygon_area(&shape.cooked_contour(pose, v[2])?);
            let area: f64 = parts.iter().map(|p| polygon_area(p.vertices())).sum();
            assert!(parts
                .iter()
                .all(|p| p.is_valid() && (3..=8).contains(&p.vertices().len())));
            assert!(area <= target * 1.00001, "{row}: {area}/{target}");
            if cfg!(any(
                windows,
                target_os = "linux",
                target_os = "android",
                target_os = "macos",
                target_os = "ios"
            )) {
                assert!((area - v[5] as f64).abs() < 1e-6, "{row}");
            }
            area_error[kind] += (area - v[5] as f64).abs() / target;
            matched[kind] += usize::from(parts.len() == v[4] as usize);
            missed[kind] += usize::from(v[4] > 0. && parts.is_empty());
            extra[kind] += usize::from(v[4] == 0. && !parts.is_empty());
            count += 1;
        }
        println!("small round matched {matched:?} missing {missed:?} excess {extra:?} area {area_error:?}");
        assert_eq!(count, 528);
        if cfg!(any(
            windows,
            target_os = "linux",
            target_os = "android",
            target_os = "macos",
            target_os = "ios"
        )) {
            assert_eq!(matched, [264, 264]);
            assert_eq!(missed, [0, 0]);
            assert_eq!(extra, [0, 0]);
        }
        Ok(())
    }
    #[test]
    fn native_round_partition_audit() -> Result<()> {
        let mut totals = [0; 2];
        let mut missing = [0; 2];
        let mut matching_counts = [0; 2];
        let mut matching_parts = [0; 2];
        for line in include_str!("unity_round_parts.txt").lines() {
            let mut chunks = line.split(" |");
            let mut head = chunks.next().unwrap().split_whitespace();
            let kind = head.next().unwrap().parse::<usize>()?;
            let radius = head.next().unwrap().parse::<f32>()?;
            let stride = head.next().unwrap().parse::<f32>()?;
            let expected = head.next().unwrap().parse::<usize>()?;
            let shape = if kind == 0 {
                PhysicsGeometry2D::circle(Vec2::ZERO, radius)?
            } else {
                PhysicsGeometry2D::capsule(Vec2::ZERO, 2. * Vec2::X, radius)?
            };
            let parts =
                shape.to_polygons_in(Default::default(), stride, allocator_api2::alloc::Global)?;
            totals[kind] += 1;
            if expected > 0 && parts.is_empty() {
                missing[kind] += 1;
            }
            for part in &parts {
                assert!(part.is_valid());
                assert!((3..=8).contains(&part.vertices().len()));
                for &v in part.vertices() {
                    let nearest = if kind == 0 {
                        Vec2::ZERO
                    } else {
                        Vec2::X * v.x.clamp(0., 2.)
                    };
                    assert!((v.distance(nearest) - radius).abs() < 1e-5);
                }
            }
            assert_eq!(chunks.clone().count(), expected);
            if parts.len() != expected {
                continue;
            }
            matching_counts[kind] += 1;
            let mut unmatched: Vec<_> = parts.iter().map(|p| p.vertices()).collect();
            for chunk in chunks {
                let mut reference = Vec::new();
                for pair in chunk.split_whitespace() {
                    let (x, y) = pair.split_once(',').unwrap();
                    reference.push(Vec2::new(x.parse()?, y.parse()?));
                }
                let index = unmatched.iter().position(|ring| {
                    ring.len() == reference.len()
                        && (0..ring.len()).any(|start| {
                            reference
                                .iter()
                                .enumerate()
                                .all(|(i, v)| ring[(start + i) % ring.len()].distance(*v) <= 1e-4)
                        })
                });
                if let Some(index) = index {
                    unmatched.swap_remove(index);
                }
            }
            if unmatched.is_empty() {
                matching_parts[kind] += 1;
            }
        }
        eprintln!("round missing {missing:?}");
        eprintln!("round totals {totals:?}, counts {matching_counts:?}, parts {matching_parts:?}");
        assert_eq!(totals, [110, 110]);
        if cfg!(any(
            windows,
            target_os = "linux",
            target_os = "android",
            target_os = "macos",
            target_os = "ios"
        )) {
            assert_eq!(missing, [0, 0]);
            assert_eq!(matching_counts, totals);
            assert_eq!(matching_parts, totals);
        }
        Ok(())
    }

    #[test]
    fn segment_definitions_retain_both_endpoints_before_validation() -> Result<()> {
        use super::super::SegmentGeometry2D;
        assert_eq!(SegmentGeometry2D::default().forward(), Vec2::NEG_X);
        for (length, valid) in [(0., false), (0.005, false), (0.005001, true), (2., true)] {
            let segment = SegmentGeometry2D::new(Vec2::Y, Vec2::Y + length * Vec2::X);
            assert_eq!(segment.is_valid(), valid);
            assert_eq!(segment.backward(), Vec2::NEG_X * length);
            assert_eq!(segment.midpoint(), Vec2::Y + 0.5 * length * Vec2::X);
            assert_eq!(segment.shape_proxy()?.vertices()[0], Vec2::Y);
        }
        Ok(())
    }
    #[test]
    fn cooked_round_fixtures_use_the_requested_allocator_and_filter_short_edges() -> Result<()> {
        let label = crate::memory::MemoryLabel::new("round fixtures");
        let pose = super::super::PhysicsPose2D::default();
        for (r, stride, count, corners) in [
            (1., 1., 1, 7),
            (1., 0.8, 1, 8),
            (1., 0.7, 2, 9),
            (0.05, 1., 1, 6),
            (0.02, 1., 0, 0),
            (0.005, 0.01, 0, 0),
        ] {
            let disk = PhysicsGeometry2D::circle(Vec2::ZERO, r)?;
            let parts = disk.to_polygons_in(pose, stride, &label)?;
            assert_eq!(parts.len(), count, "radius {r} stride {stride}");
            let mut points = Vec::new();
            for part in &parts {
                assert!(part.is_valid());
                for &v in part.vertices() {
                    if !points.contains(&v) {
                        points.push(v);
                    }
                }
            }
            assert_eq!(points.len(), corners, "radius {r} stride {stride}");
            assert_eq!(
                label.reserved_bytes(),
                parts.capacity() * std::mem::size_of::<super::super::PolygonGeometry2D>()
            );
        }
        let cap = PhysicsGeometry2D::capsule(Vec2::ZERO, 2. * Vec2::X, 1.)?;
        let moved = super::super::PhysicsPose2D {
            position: Vec2::new(4., -3.),
            radians: 0.75,
        };
        let parts = cap.to_polygons_in(moved, 1., &label)?;
        assert_eq!(parts.len(), 2);
        let mut area = 0.;
        for part in &parts {
            area += part.shape_proxy()?.mass_configuration(1.)?.mass;
        }
        assert!((area - 6.763546).abs() < 1e-5);
        drop(parts);
        assert!(cap.to_polygons_in(pose, 0., &label).is_err());
        assert_eq!(label.reserved_bytes(), 0);
        Ok(())
    }

    #[test]
    fn angular_stride_preserves_capsule_sides_and_disk_area_under_rigid_motion() -> Result<()> {
        let pose = super::super::PhysicsPose2D {
            position: Vec2::new(4., -3.),
            radians: 0.75,
        };
        let disk = PhysicsGeometry2D::circle(Vec2::ZERO, 1.)?;
        let coarse = disk.to_polygons(pose, 1.)?;
        assert_eq!(coarse.len(), 1);
        assert_eq!(coarse[0].vertices().len(), 7);
        for i in 0..7 {
            let expected = pose.point(Vec2::from_angle(i as f32));
            assert!(coarse[0]
                .vertices()
                .iter()
                .any(|v| v.distance(expected) < 1e-5));
        }
        let cap = PhysicsGeometry2D::capsule(Vec2::NEG_X, Vec2::X, 1.)?;
        for (shape, area) in [
            (&disk, std::f32::consts::PI),
            (&cap, 4. + std::f32::consts::PI),
        ] {
            let parts = shape.to_polygons(pose, 0.1)?;
            assert!(parts.iter().all(|p| p.vertices().len() <= 8));
            let measured = parts
                .iter()
                .map(|p| p.mass_configuration(1.).unwrap().mass)
                .sum::<f32>();
            assert!((area - measured).abs() < 0.01);
        }
        assert!(PhysicsGeometry2D::circle(Vec2::ZERO, 0.01)?
            .to_polygons(pose, 1.)?
            .is_empty());
        Ok(())
    }
    #[test]
    fn native_polygon_and_fixture_rays_match_including_miss_iterations() -> Result<()> {
        use crate::physics::world::PhysicsWorld2D;
        let mut world = PhysicsWorld2D::new();
        let body = world.create_default_body()?;
        let mut failures = Vec::new();
        let mut total = 0;
        // Column zero is the polygon margin or the fixture type index.
        // Then origin, translation, limit, hit, fraction, iterations, normal and point.
        let mut cases = Vec::new();
        for radius in [0., 0.002, 0.2] {
            let mut poly = PhysicsGeometry2D::rectangle(Vec2::new(1., 0.5))?;
            poly.radius = radius;
            cases.push((include_str!("unity_polygon_rays.txt"), radius, poly));
        }
        let fixtures = include_str!("unity_fixture_rays.txt");
        cases.extend([
            (fixtures, 0., PhysicsGeometry2D::circle(Vec2::ZERO, 0.5)?),
            (
                fixtures,
                1.,
                PhysicsGeometry2D::capsule(-Vec2::X, Vec2::X, 0.5)?,
            ),
            (fixtures, 2., PhysicsGeometry2D::segment(-Vec2::X, Vec2::X)?),
        ]);
        for (data, id, geometry) in cases {
            let shape = world.create_defined_shape(body, geometry.clone(), world.default_shape)?;
            for row in data.lines() {
                let t: Vec<f32> = row
                    .split_ascii_whitespace()
                    .map(|n| n.parse().unwrap())
                    .collect();
                if t[0] != id {
                    continue;
                }
                total += 1;
                let ray = CastRayInput2D {
                    origin: Vec2::new(t[1], t[2]),
                    translation: Vec2::new(t[3], t[4]),
                    max_fraction: t[5],
                };
                let result = geometry.cast_ray_result(ray);
                assert_eq!(result, world.shape_ray_result(shape, ray)?, "{row}");
                let matches = match result.hit {
                    None => t[6] == 0.,
                    Some(h) => {
                        t[6] == 1.
                            && (h.fraction - t[7]).abs() < 1e-5
                            && h.normal.abs_diff_eq(Vec2::new(t[9], t[10]), 1e-4)
                            && h.point.abs_diff_eq(Vec2::new(t[11], t[12]), 1e-4)
                    }
                };
                if !matches || result.iterations != t[8] as u32 {
                    failures.push(format!("{row} -> {result:?}"));
                }
            }
        }
        assert_eq!(total, 3000);
        assert!(
            failures.is_empty(),
            "{} failures: {}",
            failures.len(),
            failures.join("\n")
        );
        Ok(())
    }

    #[test]
    fn sharp_rounded_and_one_sided_edges_return_different_entry_points() -> Result<()> {
        let ray = CastRayInput2D::new(-3. * Vec2::X, 4. * Vec2::X);
        let sharp = PhysicsGeometry2D::polygon(vec![
            Vec2::splat(-1.),
            Vec2::new(1., -1.),
            Vec2::ONE,
            Vec2::new(-1., 1.),
        ])?;
        assert_eq!(sharp.cast_ray_input(ray).unwrap().fraction, 0.5);
        assert_eq!(
            sharp
                .cast_ray_input(CastRayInput2D::new(Vec2::NEG_X, Vec2::ZERO))
                .unwrap()
                .normal,
            Vec2::ZERO
        );
        let mut rounded = sharp;
        rounded.radius = 0.5;
        let hit = rounded.cast_ray_input(ray).unwrap();
        assert!(
            (hit.fraction - 0.37625).abs() < 1e-5 && hit.point.abs_diff_eq(-1.5 * Vec2::X, 1e-5)
        );
        let edge = PhysicsGeometry2D::segment(Vec2::NEG_Y, Vec2::Y)?;
        assert!(edge.cast_segment_ray(ray, true).is_none());
        assert_eq!(
            edge.cast_segment_ray(ray, false).unwrap().normal,
            Vec2::NEG_X
        );
        assert_eq!(
            edge.cast_segment_ray(CastRayInput2D::new(Vec2::ZERO, Vec2::X), true)
                .unwrap()
                .normal,
            Vec2::X
        );
        Ok(())
    }
    #[test]
    fn capsule_repair_and_round_ray_entry_match_native_boundaries() -> Result<()> {
        let c = CapsuleGeometry2D::new(Vec2::splat(3.), Vec2::splat(3.), -1.);
        assert!(!c.is_valid());
        assert_eq!(c.radius, 0.);
        let fixed = c.validated();
        assert_eq!(fixed.center1, Vec2::Y * 0.0026);
        assert!(fixed.is_valid());
        let near = CapsuleGeometry2D::new(Vec2::ZERO, Vec2::X * 0.005, 1.);
        assert_eq!(near.validated().center2, Vec2::NEG_X * 0.0026);
        let c = CapsuleGeometry2D::new(Vec2::NEG_Y, Vec2::Y, 1.).shape_proxy()?;
        let circle = PhysicsGeometry2D::circle(Vec2::ZERO, 1.)?;
        for shape in [&circle, &c] {
            let ray = |x: f32, translation| {
                shape.cast_ray_input(CastRayInput2D::new(x * Vec2::X, translation))
            };
            assert_eq!(ray(-3., Vec2::X * 4.).unwrap().fraction, 0.5);
            assert_eq!(ray(-0.5, Vec2::ZERO).unwrap().normal, Vec2::ZERO);
            assert!(ray(-1., Vec2::NEG_X).is_none());
            assert_eq!(ray(-1., Vec2::X).unwrap().normal, Vec2::NEG_X);
        }
        let tangent = CastRayInput2D::new(Vec2::NEG_X, Vec2::Y);
        assert!(circle.cast_ray_input(tangent).is_some());
        assert!(c.cast_ray_input(tangent).is_none());
        Ok(())
    }
}
