use super::{PhysicsGeometry2D, PhysicsPose2D, PhysicsRotation2D};
use crate::physics::shape_array::ConvexHull2D;
use anyhow::{ensure, Result};
use glam::{Mat4, Vec2};

/// Editable eight-vertex polygon. The centroid is refreshed when the edited polygon is validated.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct PolygonGeometry2D {
    vertices: [Vec2; 8],
    count: usize,
    pub radius: f32,
    pub centroid: Vec2,
}

impl PolygonGeometry2D {
    pub fn vertices(&self) -> &[Vec2] {
        &self.vertices[..self.count]
    }
    pub fn vertices_mut(&mut self) -> &mut [Vec2] {
        &mut self.vertices[..self.count]
    }

    /// Checked live span, corresponding to PolygonGeometry.AsSpan on an authored definition.
    pub fn as_span(&mut self) -> Result<&mut [Vec2]> {
        ensure!(self.count > 0, "Empty polygon has no vertex span");
        Ok(self.vertices_mut())
    }

    pub fn create(points: &[Vec2], radius: f32) -> Self {
        let hull = cook_hull(points);
        Self::from_ordered(&hull, radius)
    }
    pub fn create_at(points: &[Vec2], radius: f32, pose: PhysicsPose2D) -> Self {
        Self::create_with_rotation(
            points,
            radius,
            pose.position,
            PhysicsRotation2D::from_radians(pose.radians),
        )
    }
    /// Preserve the stored cosine and sine of an imported physics transform.
    pub fn create_with_rotation(
        points: &[Vec2],
        radius: f32,
        position: Vec2,
        rotation: PhysicsRotation2D,
    ) -> Self {
        Self::create_mapped(points, radius, |p| position + rotation.rotate_vector(p))
    }
    pub fn create_matrix(points: &[Vec2], radius: f32, matrix: Mat4) -> Self {
        Self::create_mapped(points, radius, |p| {
            matrix.transform_point3(p.extend(0.)).truncate()
        })
    }
    fn create_mapped(points: &[Vec2], radius: f32, map: impl Fn(Vec2) -> Vec2) -> Self {
        if !(3..=8).contains(&points.len()) {
            return Self::default();
        }
        let mut mapped = [Vec2::ZERO; 8];
        for (target, &point) in mapped.iter_mut().zip(points) {
            *target = map(point);
        }
        Self::create(&mapped[..points.len()], radius)
    }
    fn from_ordered(points: &[Vec2], radius: f32) -> Self {
        if !(3..=8).contains(&points.len()) {
            return Self::default();
        }
        let mut result = Self {
            count: points.len(),
            radius,
            ..Default::default()
        };
        result.vertices_mut().copy_from_slice(points);
        let origin = points[0];
        let mut area = 0.;
        let mut weighted = Vec2::ZERO;
        for pair in points[1..].windows(2) {
            let a = pair[0] - origin;
            let b = pair[1] - origin;
            let weight = a.perp_dot(b);
            area += weight;
            weighted += (a + b) * weight;
        }
        result.centroid = origin + weighted / (3. * area);
        result
    }
    pub fn create_from_hull(hull: &ConvexHull2D, radius: f32) -> Self {
        Self::create(hull.as_slice(), radius.max(0.))
    }
    pub fn create_box(size: Vec2, radius: f32, inscribe: bool) -> Self {
        Self::create_box_at(size, radius, PhysicsPose2D::default(), inscribe)
    }
    pub fn create_box_at(size: Vec2, radius: f32, pose: PhysicsPose2D, inscribe: bool) -> Self {
        let half = size * 0.5
            - if inscribe {
                Vec2::splat(radius)
            } else {
                Vec2::ZERO
            };
        if !half.is_finite()
            || half.min_element() <= 0.
            || !radius.is_finite()
            || radius < 0.
            || !pose.position.is_finite()
            || !pose.radians.is_finite()
        {
            return Self::default();
        }
        let mut result = Self {
            count: 4,
            radius,
            centroid: pose.position,
            ..Default::default()
        };
        let corners = [
            -half,
            Vec2::new(half.x, -half.y),
            half,
            Vec2::new(-half.x, half.y),
        ];
        for (target, point) in result.vertices_mut().iter_mut().zip(corners) {
            *target = pose.point(point);
        }
        result
    }
    pub fn validated(&self) -> Self {
        if !self.radius.is_finite() || self.radius < 0. {
            return Self::default();
        }
        Self::create(self.vertices(), self.radius)
    }
    pub fn is_valid(&self) -> bool {
        self.count >= 3
            && self.radius.is_finite()
            && self.radius >= 0.
            && self.centroid.is_finite()
            && cook_hull(self.vertices()).len() == self.count
    }
    pub fn shape_proxy(&self) -> Result<PhysicsGeometry2D> {
        ensure!(self.is_valid(), "Invalid polygon geometry");
        PhysicsGeometry2D::new(self.vertices().to_vec(), self.radius)
    }
}

// QuickHull over at most eight points; retain the input order when extremal distances tie.
fn extreme(points: &[Vec2], origin: Vec2) -> usize {
    let mut best = 0;
    for i in 1..points.len() {
        if points[i].distance_squared(origin) > points[best].distance_squared(origin) {
            best = i;
        }
    }
    best
}
fn outer_vertices(a: Vec2, b: Vec2, points: &[Vec2], result: &mut Vec<Vec2>) {
    let unit = (b - a).normalize_or_zero();
    let mut distance = 0.;
    let mut far = a;
    let mut right = Vec::new();
    for &p in points {
        let offset = (p - a).perp_dot(unit);
        if offset > 0. {
            right.push(p);
        }
        if offset > distance {
            distance = offset;
            far = p;
        }
    }
    if distance < 0.01 {
        return;
    }
    right.retain(|p| *p != far);
    outer_vertices(a, far, &right, result);
    result.push(far);
    outer_vertices(far, b, &right, result);
}
fn cook_hull(source: &[Vec2]) -> Vec<Vec2> {
    if !(3..=8).contains(&source.len()) || source.iter().any(|p| !p.is_finite()) {
        return vec![];
    }
    let mut points = Vec::with_capacity(source.len());
    let mut lo = source[0];
    let mut hi = lo;
    for (i, &p) in source.iter().enumerate() {
        lo = lo.min(p);
        hi = hi.max(p);
        if source[..i]
            .iter()
            .all(|q| p.distance_squared(*q) >= 0.02_f32.powi(2))
        {
            points.push(p);
        }
    }
    if points.len() < 3 {
        return vec![];
    }
    let a = points.swap_remove(extreme(&points, (lo + hi) * 0.5));
    let b = points.swap_remove(extreme(&points, a));
    let mut hull = vec![a];
    outer_vertices(a, b, &points, &mut hull);
    hull.push(b);
    outer_vertices(b, a, &points, &mut hull);
    while hull.len() >= 3 {
        let n = hull.len();
        let redundant = (0..n).find(|&i| {
            let (a, b, c) = (hull[i], hull[(i + 1) % n], hull[(i + 2) % n]);
            (b - a).perp_dot((c - a).normalize_or_zero()) <= 0.01
        });
        let Some(i) = redundant else {
            return hull;
        };
        hull.remove((i + 1) % n);
    }
    vec![]
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rounded_box_supports_inset_and_independent_vertex_edits() -> Result<()> {
        let pose = PhysicsPose2D::at(Vec2::new(2., 3.));
        let p = PolygonGeometry2D::create_box_at(Vec2::new(4., 2.), 0.25, pose, true);
        assert_eq!(p.vertices()[0], Vec2::new(0.25, 2.25));
        assert_eq!(p.shape_proxy()?.radius(), 0.25);
        let mut edited = p;
        edited.vertices_mut()[1] = edited.vertices()[0];
        assert!(!edited.is_valid());
        let cooked = edited.validated();
        assert_eq!(cooked.vertices().len(), 3);
        assert_eq!(edited.vertices().len(), 4);
        assert!(cooked.is_valid());
        let tiny = PolygonGeometry2D::create_box(Vec2::new(0.01, 2.), 0., false);
        assert!(!tiny.is_valid());
        assert_eq!(tiny.vertices().len(), 4);
        assert!(tiny.validated().vertices().is_empty());
        let mut bad_radius = p;
        bad_radius.radius = -1.;
        assert!(bad_radius.validated().vertices().is_empty());
        assert!(PolygonGeometry2D::default().as_span().is_err());
        let mut hull = ConvexHull2D::from_polygon(&PhysicsGeometry2D::rectangle(Vec2::ONE)?)?;
        hull.as_mut_slice().swap(0, 1);
        let rebuilt = PolygonGeometry2D::create_from_hull(&hull, -1.);
        assert!(rebuilt.is_valid());
        assert_eq!(rebuilt.radius, 0.);
        let original = edited.vertices()[0];
        edited.as_span()?[0] += Vec2::X;
        assert_eq!(edited.vertices()[0], original + Vec2::X);
        Ok(())
    }
}
