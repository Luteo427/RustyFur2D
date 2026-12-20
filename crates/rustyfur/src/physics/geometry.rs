use super::paths::ConvexShape;
use anyhow::{Result, ensure};
use glam::Vec2;
mod distance;
mod static_pairs;
mod pair_cast;
pub use pair_cast::{CastShapePairInput2D,ShapePairCastResult2D};
#[cfg(test)]
mod chain_sweeps;
pub use distance::{ShapeDistanceProxy2D, ShapeDistanceResult2D, ShapeSweepResult2D};

#[derive(Clone, Copy, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct PhysicsPose2D {
    pub position: Vec2,
    pub radians: f32,
}
impl PhysicsPose2D {
    pub fn vector(self, p: Vec2) -> Vec2 {
        Vec2::from_angle(self.radians).rotate(p)
    }
    pub fn point(self, p: Vec2) -> Vec2 {
        self.position + self.vector(p)
    }
    pub fn inverse(self) -> Self {
        let rotation = Self {
            position: Vec2::ZERO,
            radians: -self.radians,
        };
        Self {
            position: rotation.vector(-self.position),
            ..rotation
        }
    }
    pub fn compose(self, other: Self) -> Self {
        Self {
            position: self.point(other.position),
            radians: self.radians + other.radians,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PhysicsBounds2D {
    pub min: Vec2,
    pub max: Vec2,
}
impl PhysicsBounds2D {
    pub fn new(a: Vec2, b: Vec2) -> Self {
        Self {
            min: a.min(b),
            max: a.max(b),
        }
    }
    pub fn normalized(self) -> Self {
        Self::new(self.min, self.max)
    }
    pub fn contains_point(self, p: Vec2) -> bool {
        p.cmpge(self.min).all() && p.cmple(self.max).all()
    }
    pub fn contains(self, b: Self) -> bool {
        self.contains_point(b.min) && self.contains_point(b.max)
    }
    pub fn overlaps(self, b: Self) -> bool {
        self.min.cmple(b.max).all() && self.max.cmpge(b.min).all()
    }
    pub fn translated(self, by: Vec2) -> Self {
        Self {
            min: self.min + by,
            max: self.max + by,
        }
    }
    pub fn union(self, b: Self) -> Self {
        Self {
            min: self.min.min(b.min),
            max: self.max.max(b.max),
        }
    }
    pub fn raycast(self, origin: Vec2, direction: Vec2, length: f32) -> Option<(f32, Vec2)> {
        let center = (self.min + self.max) * 0.5;
        let half = (self.max - self.min) * 0.5;
        let shape = ConvexShape::primitive(
            center,
            super::CollisionShape2D {
                half_extents: half,
                radius: 0.,
                offset: Vec2::ZERO,
            },
        );
        if !origin.is_finite() || length.is_nan() || length < 0. {
            return None;
        }
        shape.raycast(origin, direction.try_normalize()?, length)
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PhysicsRotation2D(Vec2);
impl Default for PhysicsRotation2D {
    fn default() -> Self {
        Self(Vec2::X)
    }
}
impl PhysicsRotation2D {
    pub fn from_plane_rotation(
        rotation: glam::Quat,
        plane: super::plane::SimulationPlane2D,
    ) -> Option<Self> {
        plane.angle(rotation).map(Self::from_radians)
    }
    pub fn plane_rotation(self, plane: super::plane::SimulationPlane2D) -> glam::Quat {
        plane.rotation(self.radians())
    }
    pub fn plane_matrix(self, plane: super::plane::SimulationPlane2D) -> glam::Mat4 {
        glam::Mat4::from_quat(self.plane_rotation(plane))
    }
    /// Advance the direction by its angular derivative, then restore unit length.
    pub fn integrated(self, delta_angle: f32) -> Self {
        self.multiply(Self::from_radians(delta_angle.atan()))
    }
    /// Import an existing rotation without renormalizing and shifting hull tie-breaks.
    pub fn from_unit_axis(axis: Vec2) -> Option<Self> {
        (axis.is_finite() && (axis.length_squared() - 1.).abs() <= 1e-4).then_some(Self(axis))
    }
    pub fn from_radians(angle: f32) -> Self {
        if angle.is_finite() {
            Self(super::math::cos_sin(angle))
        } else {
            Self::default()
        }
    }
    pub fn from_degrees(angle: f32) -> Self {
        Self::from_radians(angle.to_radians())
    }
    pub fn from_vector(axis: Vec2) -> Option<Self> {
        axis.try_normalize().map(Self)
    }
    pub fn radians(self) -> f32 {
        super::math::atan2(self.0.y, self.0.x)
    }
    pub fn components(self) -> Vec2 {
        self.0
    }
    pub fn inverse(self) -> Self {
        Self(Vec2::new(self.0.x, -self.0.y))
    }
    pub fn multiply(self, other: Self) -> Self {
        Self(self.0.rotate(other.0).normalize())
    }
    pub fn rotate_vector(self, p: Vec2) -> Vec2 {
        self.0.rotate(p)
    }
    pub fn relative_angle(self, to: Self) -> f32 {
        self.0.perp_dot(to.0).atan2(self.0.dot(to.0))
    }
    pub fn angular_velocity(self, to: Self, seconds: f32) -> Option<f32> {
        (seconds.is_finite() && seconds > 0.).then(|| self.relative_angle(to) / seconds)
    }
    pub fn lerp(self, to: Self, t: f32) -> Self {
        Self::from_vector(self.0.lerp(to.0, t))
            .unwrap_or_else(|| Self::from_radians(self.radians() + self.relative_angle(to) * t))
    }
    pub fn rotated(self, angle: f32) -> Self {
        self.multiply(Self::from_radians(angle))
    }
    pub fn matrix(self) -> glam::Mat2 {
        glam::Mat2::from_cols(self.0, self.0.perp())
    }
    pub fn unwind(angle: f32) -> f32 {
        (angle + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU) - std::f32::consts::PI
    }
}

impl TryFrom<Vec2> for PhysicsRotation2D {
    type Error = anyhow::Error;
    fn try_from(value: Vec2) -> Result<Self> {
        Self::from_vector(value).ok_or_else(|| anyhow::anyhow!("Invalid rotation direction"))
    }
}
impl From<PhysicsRotation2D> for Vec2 {
    fn from(value: PhysicsRotation2D) -> Self {
        value.components()
    }
}
impl From<PhysicsRotation2D> for glam::Quat {
    fn from(value: PhysicsRotation2D) -> Self {
        value.plane_rotation(super::plane::SimulationPlane2D::XY)
    }
}
impl serde::Serialize for PhysicsRotation2D {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        self.0
            .try_normalize()
            .unwrap_or(Vec2::X)
            .serialize(serializer)
    }
}
impl<'de> serde::Deserialize<'de> for PhysicsRotation2D {
    fn deserialize<D: serde::Deserializer<'de>>(
        deserializer: D,
    ) -> std::result::Result<Self, D::Error> {
        Ok(Self::from_vector(Vec2::deserialize(deserializer)?).unwrap_or_default())
    }
}

#[cfg(test)]
mod rotation_conversion_tests {
    use super::super::plane::SimulationPlane2D;
    use super::*;

    #[test]
    fn rotations_from_radians_match_unity_components_and_return_angle() {
        for row in include_str!("testdata/unity_rotation_radians.txt").lines() {
            let words: Vec<_> = row.split_whitespace().map(|s| u32::from_str_radix(s, 16).unwrap()).collect();
            let rotation = PhysicsRotation2D::from_radians(f32::from_bits(words[0]));
            let axis = rotation.components();
            assert_eq!([axis.x.to_bits(), axis.y.to_bits()], words[1..3], "{row}");
            assert_eq!(rotation.radians().to_bits(), words[3], "{row}");
        }
    }

    #[test]
    fn plane_matrices_and_quaternions_agree_with_signed_rotation() -> Result<()> {
        let r = PhysicsRotation2D::try_from(Vec2::new(0., -3.))?;
        for plane in [
            SimulationPlane2D::XY,
            SimulationPlane2D::XZ,
            SimulationPlane2D::YZ,
        ] {
            let (x, y, _) = plane.axes();
            assert!(
                r.plane_matrix(plane)
                    .transform_vector3(x)
                    .abs_diff_eq(-y, 1e-5)
            );
            let again =
                PhysicsRotation2D::from_plane_rotation(r.plane_rotation(plane), plane).unwrap();
            assert!(again.components().abs_diff_eq(Vec2::NEG_Y, 1e-5));
        }
        assert!(
            r.integrated(1.)
                .components()
                .abs_diff_eq(Vec2::new(1., -1.).normalize(), 1e-5)
        );
        let id = PhysicsRotation2D::default();
        assert_eq!(ron::from_str::<PhysicsRotation2D>("(0.0,0.0)")?, id);
        assert_eq!(
            ron::from_str::<PhysicsRotation2D>(&ron::to_string(&PhysicsRotation2D(Vec2::NAN))?)?,
            id
        );
        Ok(())
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ShapeMass2D {
    pub mass: f32,
    pub center: Vec2,
    pub inertia_about_origin: f32,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct GeometryCastHit2D {
    pub fraction: f32,
    pub normal: Vec2,
    pub point: Vec2,
}
/// The solver counts iterations even if the ray never reaches the shape.
#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub struct GeometryRayResult2D {
    pub hit: Option<GeometryCastHit2D>,
    pub iterations: u32,
}
mod polygon_definition;
mod contact_faces;
mod chain_faces;
pub use polygon_definition::PolygonGeometry2D;
mod pair_queries;
pub use pair_queries::SegmentDistance2D;
mod round;
pub use round::CapsuleGeometry2D;

/// Geometric contact data before a simulation step applies impulses.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct GeometryManifoldPoint2D {
    pub point: Vec2,
    pub anchor_a: Vec2,
    pub anchor_b: Vec2,
    pub separation: f32,
    pub normal_impulse: f32,
    pub tangent_impulse: f32,
    pub total_normal_impulse: f32,
    pub normal_velocity: f32,
    pub id: u16,
    pub persisted: bool,
}
impl GeometryManifoldPoint2D {
    pub fn speculative(self) -> bool { self.total_normal_impulse == 0. }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct GeometryManifold2D {
    pub normal: Vec2,
    pub rolling_impulse: f32,
    pub points: [GeometryManifoldPoint2D; 2],
    point_count: usize,
}
impl GeometryManifold2D {
    pub(super) fn from_contact(
        patch: &super::ContactManifold2D, origins: [Vec2; 2], cores: [&[Vec2]; 2],
    ) -> Self {
        let mut result = Self { normal: patch.normal, point_count: patch.points().len(), ..Default::default() };
        for (i, &point) in patch.points().iter().enumerate() {
            let id = if cores.iter().any(|vertices| vertices.len() <= 1) { 0 } else {
                let nearest = cores.map(|vertices| vertices.iter().enumerate().min_by(|(_,a),(_,b)| {
                    a.distance_squared(point).total_cmp(&b.distance_squared(point))
                }).map_or(0, |(index,_)| index as u16));
                (nearest[0] << 8) | nearest[1]
            };
            result.points[i] = GeometryManifoldPoint2D {
                point, anchor_a: point-origins[0], anchor_b: point-origins[1],
                separation: -patch.depth, id, ..Default::default()
            };
        }
        result
    }

    pub(super) fn record_responses(&mut self, patch: &super::ContactManifold2D) {
        for (point,response) in self.points[..self.point_count].iter_mut().zip(patch.responses()) {
            point.normal_impulse = response.normal;
            point.total_normal_impulse += response.normal;
            point.tangent_impulse = response.tangent;

        }
    }

    pub(super) fn mark_persisted(&mut self, previous: &Self) {
        for point in &mut self.points[..self.point_count] {
            point.persisted = previous.active_points().iter().any(|p| p.id == point.id);
        }
    }
    pub(super) fn single(normal: Vec2, anchor: Vec2, separation: f32, origin_a: Vec2, origin_b: Vec2) -> Self {
        let point = GeometryManifoldPoint2D {
            point: origin_a + anchor, anchor_a: anchor, anchor_b: anchor - (origin_b - origin_a),
            separation, ..Default::default()
        };
        Self { normal, points: [point, Default::default()], point_count: 1, rolling_impulse: 0. }
    }

    pub fn active_points(&self) -> &[GeometryManifoldPoint2D] { &self.points[..self.point_count] }
    /// Unity counts speculative entries in both buffer slots, even on a miss.
    pub fn speculative_point_count(&self) -> usize {
        self.points.iter().filter(|point| point.speculative()).count()
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct SegmentGeometry2D {
    pub point1: Vec2,
    pub point2: Vec2,
}
impl Default for SegmentGeometry2D {
    fn default() -> Self {
        Self::new(Vec2::X * 0.5, Vec2::NEG_X * 0.5)
    }
}
impl SegmentGeometry2D {
    pub fn intersect_circle(self, pose: PhysicsPose2D, circle: &PhysicsGeometry2D,
        circle_pose: PhysicsPose2D) -> Result<GeometryManifold2D> {
        if !self.is_valid() { return Ok(GeometryManifold2D::default()); }
        self.rounded_circle_contact(0., pose, circle, circle_pose)
    }
    fn rounded_circle_contact(self, radius: f32, pose: PhysicsPose2D, circle: &PhysicsGeometry2D,
        circle_pose: PhysicsPose2D) -> Result<GeometryManifold2D> {
        let [center] = circle.points.as_slice() else { anyhow::bail!("Expected a circle"); };
        let displacement = circle_pose.position - pose.position;
        let center_relative = displacement + circle_pose.vector(*center);
        let local = Vec2::from_angle(-pose.radians).rotate(center_relative);
        let edge = self.forward();
        let projection = if edge.length_squared() > 0. {
            ((local - self.point1).dot(edge) / edge.length_squared()).clamp(0., 1.)
        } else { 0. };
        let closest = self.point1 + projection * edge;
        let delta = local - closest;
        let distance = delta.length();
        let separation = distance - (radius + circle.radius);
        if separation > 0.02 { return Ok(GeometryManifold2D::default()); }
        let normal = if distance > f32::EPSILON { delta / distance } else { Vec2::ZERO };
        let anchor = pose.vector(closest + (radius + 0.5 * separation) * normal);
        Ok(GeometryManifold2D::single(pose.vector(normal), anchor, separation,
            pose.position, circle_pose.position))
    }
    pub const fn new(point1: Vec2, point2: Vec2) -> Self {
        Self { point1, point2 }
    }
    pub fn forward(self) -> Vec2 {
        self.point2 - self.point1
    }
    pub fn backward(self) -> Vec2 {
        self.point1 - self.point2
    }
    pub fn midpoint(self) -> Vec2 {
        self.point1 * 0.5 + self.point2 * 0.5
    }
    pub fn is_valid(self) -> bool {
        self.point1.is_finite()
            && self.point2.is_finite()
            && self.forward().length_squared() > 0.005_f32.powi(2)
    }
    pub fn shape_proxy(self) -> Result<PhysicsGeometry2D> {
        if self.point1 == self.point2 {
            return PhysicsGeometry2D::point(self.point1);
        }
        PhysicsGeometry2D::segment(self.point1, self.point2)
    }
}

/// A convex polygon, segment, disk or capsule represented by vertices and a rounded margin.
/// Construction validates ordering and rejects concave or self-intersecting polygons.
#[derive(Clone, Debug, PartialEq)]
pub struct PhysicsGeometry2D {
    pub(super) legacy_edge: Option<[Option<Vec2>;2]>,
    points: Vec<Vec2>,
    radius: f32,
}
impl PhysicsGeometry2D {
    /// One member must be a circle. For mixed pairs Unity always uses the
    /// noncircular shape as shape A, even when called on the circle.
    pub fn circle_pair_manifold_at(&self, pose: PhysicsPose2D, other: &Self,
        other_pose: PhysicsPose2D) -> Result<GeometryManifold2D> {
        match (self.points.as_slice(), other.points.as_slice()) {
            ([a, b], [_]) => SegmentGeometry2D::new(*a, *b)
                .rounded_circle_contact(self.radius, pose, other, other_pose),
            ([_], [a, b]) => SegmentGeometry2D::new(*a, *b)
                .rounded_circle_contact(other.radius, other_pose, self, pose),
            ([a], [_]) => SegmentGeometry2D::new(*a, *a)
                .rounded_circle_contact(self.radius, pose, other, other_pose),
            (polygon, [center]) if polygon.len() >= 3 =>
                Ok(self.polygon_circle_contact(pose, *center, other.radius, other_pose)),
            ([center], polygon) if polygon.len() >= 3 =>
                Ok(other.polygon_circle_contact(other_pose, *center, self.radius, pose)),
            _ => anyhow::bail!("One shape must be a circle"),
        }
    }

    fn polygon_circle_contact(&self, pose: PhysicsPose2D, center: Vec2, radius: f32,
        circle_pose: PhysicsPose2D) -> GeometryManifold2D {
        let relative = (circle_pose.position - pose.position) + circle_pose.vector(center);
        let local = Vec2::from_angle(-pose.radians).rotate(relative);
        // Select the supporting face before testing its two vertex regions.
        // Subtracting a projected point loses the direction near a flat edge.
        let mut signed_distance = f32::NEG_INFINITY;
        let mut outward = Vec2::ZERO;
        let mut edge = [Vec2::ZERO; 2];
        for (&a, &b) in self.points.iter().zip(self.points.iter().cycle().skip(1)) {
            let n = -(b - a).normalize().perp();
            let distance = n.dot(local - a);
            if distance > signed_distance {
                signed_distance = distance;
                outward = n;
                edge = [a, b];
            }
        }
        if signed_distance > f32::EPSILON {
            let [a,b] = edge;
            for (p,q) in [(a,b),(b,a)] {
                let delta = local - p;
                if delta.dot(q - p) < 0. {
                    signed_distance = delta.length();
                    outward = delta / signed_distance;
                    break;
                }
            }
        }
        let separation = signed_distance - (radius + self.radius);
        if separation > 0.02 { return GeometryManifold2D::default(); }
        let normal = pose.vector(outward);
        let anchor = relative - normal * (radius + separation * 0.5);
        GeometryManifold2D::single(normal, anchor, separation, pose.position, circle_pose.position)
    }

    pub fn point(position: Vec2) -> Result<Self> {
        Self::circle(position, 0.0)
    }
    pub fn circle(center: Vec2, radius: f32) -> Result<Self> {
        Self::new(vec![center], radius)
    }
    pub fn capsule(a: Vec2, b: Vec2, radius: f32) -> Result<Self> {
        Self::new(vec![a, b], radius)
    }
    pub fn segment(a: Vec2, b: Vec2) -> Result<Self> {
        Self::capsule(a, b, 0.)
    }
    /// Scale both endpoints about their midpoint. Zero scale yields a queryable point.
    pub fn scaled_segment(&self, scale: f32) -> Result<Self> {
        let [a, b] = self.points.as_slice() else {
            anyhow::bail!("Expected a line segment");
        };
        ensure!(
            self.radius == 0. && scale.is_finite(),
            "Invalid segment scale"
        );
        let midpoint = (*a + *b) * 0.5;
        if scale == 0. {
            return Self::point(midpoint);
        }
        let half = (*b - *a) * 0.5 * scale;
        Self::segment(midpoint - half, midpoint + half)
    }
    pub fn polygon(points: Vec<Vec2>) -> Result<Self> {
        ensure!(points.len() >= 3, "Polygon requires three vertices");
        Self::new(points, 0.)
    }
    /// Partition a simple contour into convex fixtures of at most eight vertices.
    /// Vertex scaling precedes tessellation. The rounded margin uses world units.
    pub fn polygons_from_contour(
        vertices: &[Vec2],
        pose: PhysicsPose2D,
        scale: Vec2,
        radius: f32,
    ) -> Result<Vec<Self>> {
        Self::tessellate_contour(vertices, pose, scale, radius, false)
    }
    pub fn tessellate_contour(
        vertices: &[Vec2],
        pose: PhysicsPose2D,
        scale: Vec2,
        radius: f32,
        use_delaunay: bool,
    ) -> Result<Vec<Self>> {
        use crate::polygon::{ConvexParts, decompose};
        ensure!(
            pose.position.is_finite() && pose.radians.is_finite(),
            "Invalid polygon pose"
        );
        let scaled: Vec<_> = vertices.iter().map(|&v| v * scale).collect();
        let build = |points: Vec<Vec2>| {
            Self::new(points.into_iter().map(|v| pose.point(v)).collect(), radius)
        };
        let mut triangles: Vec<_> = match decompose(&scaled) {
            Some(ConvexParts::Contour(p)) if p.len() <= 8 && !use_delaunay => {
                return Ok(vec![build(p)?]);
            }
            Some(ConvexParts::Contour(p)) => p[1..]
                .windows(2)
                .map(|pair| [p[0], pair[0], pair[1]])
                .collect(),
            Some(ConvexParts::Triangles(t)) => t,
            None => anyhow::bail!("Expected a closed simple polygon contour"),
        };
        if use_delaunay {
            crate::polygon::refine_delaunay(&mut triangles);
        }
        triangles.into_iter().map(|t| build(t.into())).collect()
    }
    pub fn rectangle(half: Vec2) -> Result<Self> {
        ensure!(
            half.min_element() > 0. && half.is_finite(),
            "Invalid half extents"
        );
        Self::polygon(vec![
            -half,
            Vec2::new(half.x, -half.y),
            half,
            Vec2::new(-half.x, half.y),
        ])
    }
    pub(super) fn new(points: Vec<Vec2>, radius: f32) -> Result<Self> {
        ensure!(
            radius.is_finite() && radius >= 0. && points.iter().all(|p| p.is_finite()),
            "Invalid convex geometry"
        );
        if points.len() == 2 {
            ensure!(points[0] != points[1], "Zero length segment");
        }
        let points = if points.len() > 2 {
            ensure!(
                points.len() <= crate::components::COLLIDER_POINT_LIMIT,
                "Too many polygon vertices"
            );
            let Some(crate::polygon::ConvexParts::Contour(points)) =
                crate::polygon::decompose(&points)
            else {
                anyhow::bail!("Expected a simple convex polygon")
            };
            points
        } else {
            points
        };
        Ok(Self { points, radius, legacy_edge: None })
    }
    pub fn mass_configuration(&self, density: f32) -> Result<ShapeMass2D> {
        ensure!(density.is_finite() && density >= 0., "Invalid density");
        let (area, center, inertia_per_density) = match self.points.as_slice() {
            [center] => {
                let area = std::f32::consts::PI * self.radius * self.radius;
                (
                    area,
                    *center,
                    area * (0.5 * self.radius * self.radius + center.length_squared()),
                )
            }
            [a, b] => {
                let r = self.radius;
                let h = a.distance(*b) * 0.5;
                let center = (*a + *b) * 0.5;
                let disk = std::f32::consts::PI * r * r;
                let rect = 4. * r * h;
                let area = disk + rect;
                let moment = rect * (r * r + h * h) / 3.
                    + disk * (r * r / 2. + h * h)
                    + 8. * h * r * r * r / 3.;
                (area, center, moment + area * center.length_squared())
            }
            p => {
                // Unity 6000.5 integrates a polygon expanded along unit corner bisectors.
                let vertex = |i: usize| {
                    let v = p[i];
                    if self.radius == 0. { return v.as_dvec2(); }
                    let previous = p[(i+p.len()-1)%p.len()];
                    let next = p[(i+1)%p.len()];
                    let normal = -(v-previous).normalize().perp() - (next-v).normalize().perp();
                    v.as_dvec2() + normal.normalize_or_zero().as_dvec2() * (1.412 * self.radius as f64)
                };
                let origin = vertex(0);
                let mut twice_area = 0.;
                let mut centroid = glam::DVec2::ZERO;
                let mut moment = 0.;
                for i in 1..p.len()-1 {
                    let a = vertex(i)-origin;
                    let b = vertex(i+1)-origin;
                    let cross = a.perp_dot(b);
                    twice_area += cross;
                    centroid += cross*(a+b);
                    moment += cross*(a.length_squared()+a.dot(b)+b.length_squared());
                }
                let area = twice_area*0.5;
                let local = centroid/(3.*twice_area);
                let center = origin+local;
                let inertia = moment/12. + area*origin.dot(origin+2.*local);
                (area as f32, center.as_vec2(), inertia as f32)
            }
        };
        let result = ShapeMass2D {
            mass: area * density,
            center,
            inertia_about_origin: inertia_per_density * density,
        };
        ensure!(
            result.mass.is_finite()
                && result.center.is_finite()
                && result.inertia_about_origin.is_finite(),
            "Invalid shape mass"
        );
        Ok(result)
    }

    pub fn vertices(&self) -> &[Vec2] {
        &self.points
    }
    /// Edit hull vertices together. Invalid geometry leaves the original intact.
    pub fn edit_vertices(&mut self, edit: impl FnOnce(&mut [Vec2])) -> Result<()> {
        let mut points = self.points.clone();
        edit(&mut points);
        self.points = Self::new(points, self.radius)?.points;
        Ok(())
    }
    pub fn radius(&self) -> f32 {
        self.radius
    }
    pub fn transformed(&self, pose: PhysicsPose2D) -> Self {
        Self {
            legacy_edge: self
                .legacy_edge
                .map(|ends| ends.map(|p| p.map(|v| pose.point(v)))),
            points: self.points.iter().map(|&p| pose.point(p)).collect(),
            radius: self.radius,
        }
    }
    pub fn inverse_transformed(&self, pose: PhysicsPose2D) -> Self {
        self.transformed(pose.inverse())
    }
    /// Scale the rounded margin by the largest in-plane axis when requested.
    pub fn transformed_matrix(&self, matrix: glam::Mat4, scale_radius: bool) -> Result<Self> {
        let scale = matrix
            .x_axis
            .truncate()
            .length()
            .max(matrix.y_axis.truncate().length());
        self.map_matrix(matrix, if scale_radius { scale } else { 1. })
    }

    pub fn inverse_transformed_matrix(
        &self,
        matrix: glam::Mat4,
        scale_radius: bool,
    ) -> Result<Self> {
        let det = matrix.determinant();
        ensure!(det.is_finite() && det != 0., "Singular geometry transform");
        let scale = matrix
            .x_axis
            .truncate()
            .length()
            .max(matrix.y_axis.truncate().length());
        self.map_matrix(
            matrix.inverse(),
            if scale_radius { scale.recip() } else { 1. },
        )
    }

    fn map_matrix(&self, matrix: glam::Mat4, radius_scale: f32) -> Result<Self> {
        ensure!(matrix.is_finite(), "Invalid geometry transform");
        let points = self
            .points
            .iter()
            .map(|p| matrix.transform_point3(p.extend(0.)).truncate())
            .collect();
        let mut geometry = Self::new(points, self.radius * radius_scale)?;
        geometry.legacy_edge = self
            .legacy_edge
            .map(|ends| ends.map(|p| p.map(|v| matrix.transform_point3(v.extend(0.)).truncate())));
        Ok(geometry)
    }

    pub fn transform_slice(
        geometries: &mut [Self],
        transform: impl Fn(&Self) -> Result<Self>,
    ) -> Result<()> {
        let transformed = geometries
            .iter()
            .map(transform)
            .collect::<Result<Vec<_>>>()?;
        for (out, value) in geometries.iter_mut().zip(transformed) {
            *out = value;
        }
        Ok(())
    }

    pub fn manifold_at(
        &self,
        pose: PhysicsPose2D,
        other: &Self,
        other_pose: PhysicsPose2D,
    ) -> Option<super::ContactManifold2D> {
        self.transformed(pose)
            .manifold(&other.transformed(other_pose))
    }
    pub(super) fn convex(&self) -> ConvexShape {
        let mut shape = ConvexShape::new(self.points.clone(), self.radius);
        shape.legacy_edge = self.legacy_edge;
        shape
    }

    pub fn projected_perimeter(&self, axis: Vec2) -> f32 {
        let diameter = 2. * self.radius;
        if self.points.len() == 1 { return diameter; }
        let mut low = axis.dot(self.points[0]);
        let mut high = low;
        for &point in &self.points[1..] {
            let projection = axis.dot(point);
            if projection < low { low = projection; }
            if projection > high { high = projection; }
        }
        high - low + diameter
    }
    pub fn bounds(&self) -> PhysicsBounds2D {
        let (min, max) = self.convex().bounds();
        PhysicsBounds2D { min, max }
    }
    pub fn closest_point(&self, p: Vec2) -> Vec2 {
        self.convex().closest_point(p)
    }
    pub fn contains_point(&self, p: Vec2) -> bool {
        self.convex()
            .contact(&ConvexShape::new(vec![p], 0.))
            .is_some()
    }
    /// Point containment for filled fixtures. Simulation contact tolerances do
    /// not enlarge the boundary, and a bare edge has no interior.
    pub(crate) fn contains_closed_point(&self, p: Vec2) -> bool {
        if !p.is_finite() {
            return false;
        }
        let radius_sq = self.radius * self.radius;
        let near_edge = |a: Vec2, b: Vec2| {
            let edge = b - a;
            let t = ((p - a).dot(edge) / edge.length_squared()).clamp(0., 1.);
            p.distance_squared(a + edge * t) <= radius_sq
        };
        match self.points.as_slice() {
            [center] => p.distance_squared(*center) <= radius_sq,
            [a, b] => self.radius > 0. && near_edge(*a, *b),
            polygon => {
                let edges = polygon.iter().copied().zip(polygon.iter().copied().cycle().skip(1));
                edges.clone().all(|(a, b)| (b - a).perp_dot(p - a) >= 0.)
                    || (self.radius > 0. && edges.into_iter().any(|(a, b)| near_edge(a, b)))
            }
        }
    }
    pub fn distance(&self, other: &Self) -> (Vec2, f32) {
        self.convex().separation(&other.convex())
    }
    pub fn manifold(&self, other: &Self) -> Option<super::ContactManifold2D> {
        let a = self.convex();
        let b = other.convex();
        let (normal, depth) = a.contact(&b)?;
        Some(super::ContactManifold2D::new(
            &a,
            &b,
            normal,
            depth,
            [Vec2::ZERO; 2],
        ))
    }

    pub fn intersects(&self, other: &Self) -> bool {
        self.convex().contact(&other.convex()).is_some()
    }
    /// Returns None on a miss. A hit at fraction zero is a valid result.
    pub fn sweep_translation(&self, moving: &Self, translation: Vec2) -> Option<GeometryCastHit2D> {
        let length = translation.length();
        if !length.is_finite() || length == 0. {
            return None;
        }
        let (distance, normal, point) = self.cast_shape(moving, translation / length, length)?;
        Some(GeometryCastHit2D {
            fraction: distance / length,
            normal,
            point,
        })
    }
    pub fn raycast(&self, start: Vec2, direction: Vec2, length: f32) -> Option<(f32, Vec2)> {
        if !start.is_finite() || length.is_nan() || length < 0. {
            return None;
        }
        self.convex()
            .raycast(start, direction.try_normalize()?, length)
    }
    /// Shape casts exclude shapes already touching at the start of the sweep.
    pub fn cast_shape(
        &self,
        moving: &Self,
        direction: Vec2,
        length: f32,
    ) -> Option<(f32, Vec2, Vec2)> {
        if length.is_nan() || length < 0. || self.intersects(moving) {
            return None;
        }
        self.convex().cast_shape(
            &moving.convex(),
            Vec2::ZERO,
            direction.try_normalize()?,
            length,
        )
    }
    pub fn outline(&self, round_segments: usize) -> Result<Vec<Vec2>> {
        ensure!(
            (3..=256).contains(&round_segments),
            "Invalid number of segments"
        );
        Ok(self.convex().mesh_outline(round_segments))
    }
    pub fn insert_vertex(&mut self, index: usize, point: Vec2) -> Result<()> {
        ensure!(
            self.points.len() >= 3 && index <= self.points.len(),
            "Invalid polygon index"
        );
        let mut points = self.points.clone();
        points.insert(index, point);
        *self = Self::polygon(points)?;
        Ok(())
    }
    pub fn delete_vertex(&mut self, index: usize) -> Result<()> {
        ensure!(
            self.points.len() > 3 && index < self.points.len(),
            "Invalid polygon deletion"
        );
        let mut points = self.points.clone();
        points.remove(index);
        *self = Self::polygon(points)?;
        Ok(())
    }
}

/// Piecewise-linear chain. Adjacent segments share vertices; closing the chain adds the last-to-first segment.
pub struct PhysicsChainGeometry2D {
    vertices: Vec<Vec2>,
    closed: bool,
}
impl AsRef<[Vec2]> for PhysicsChainGeometry2D {
    fn as_ref(&self) -> &[Vec2] {
        &self.vertices
    }
}
impl PhysicsChainGeometry2D {
    /// Fixture chains use the outer vertices of an open path as neighbours.
    /// The standalone polyline queries below still traverse every authored edge.
    pub fn chain_segments(&self) -> Result<Vec<super::chain_segment::ChainSegment2D>> {
        super::chain_segment::ChainSegment2D::create(&self.vertices, Default::default(), self.closed)
    }
    pub fn from_loop(vertices: Vec<Vec2>) -> Result<Self> {
        Self::new(vertices, true)
    }
    pub fn bounds_at(&self, pose: PhysicsPose2D) -> PhysicsBounds2D {
        let first = pose.point(self.vertices[0]);
        self.vertices[1..]
            .iter()
            .map(|p| pose.point(*p))
            .fold(PhysicsBounds2D::new(first, first), |b, p| {
                b.union(PhysicsBounds2D::new(p, p))
            })
    }
    pub fn cast_ray(&self, ray: CastRayInput2D, one_sided: bool) -> Option<BoundsRayHit2D> {
        let n = self.vertices.len();
        let count = if self.closed { n } else { n - 1 };
        (0..count)
            .filter_map(|i| {
                let start = self.vertices[i];
                let end = self.vertices[(i + 1) % n];
                let segment =
                    super::chain_segment::ChainSegment2D::new(start, start, end, end).ok()?;
                segment.cast_ray(ray, one_sided)
            })
            .min_by(|a, b| a.fraction.total_cmp(&b.fraction))
    }
    pub fn new(vertices: Vec<Vec2>, closed: bool) -> Result<Self> {
        ensure!(
            vertices.len() >= if closed { 3 } else { 2 }
                && vertices.iter().all(|p| p.is_finite())
                && vertices.windows(2).all(|p| p[0] != p[1])
                && (!closed || vertices.first() != vertices.last()),
            "Invalid chain vertices"
        );
        Ok(Self { vertices, closed })
    }
    pub fn segments(&self) -> impl Iterator<Item = PhysicsGeometry2D> + '_ {
        let n = self.vertices.len();
        (0..if self.closed { n } else { n - 1 }).map(move |i| PhysicsGeometry2D {
            points: vec![self.vertices[i], self.vertices[(i + 1) % n]],
            legacy_edge: None,
            radius: 0.,
        })
    }
    pub fn bounds(&self) -> PhysicsBounds2D {
        let first = self.vertices[0];
        self.vertices
            .iter()
            .fold(PhysicsBounds2D::new(first, first), |b, &p| {
                b.union(PhysicsBounds2D::new(p, p))
            })
    }
    pub fn closest_point(&self, p: Vec2) -> Vec2 {
        self.segments()
            .map(|s| s.closest_point(p))
            .min_by(|a, b| a.distance_squared(p).total_cmp(&b.distance_squared(p)))
            .unwrap()
    }
    pub fn raycast(&self, p: Vec2, direction: Vec2, length: f32) -> Option<(f32, Vec2)> {
        self.segments()
            .filter_map(|s| s.raycast(p, direction, length))
            .min_by(|a, b| a.0.total_cmp(&b.0))
    }
    /// Unity's standalone ChainGeometry compares fractions before checking
    /// the hit flag. A miss and a starting overlap both have fraction zero.
    /// The first such result wins, even if a later edge would be hit.
    pub fn cast_proxy_input(
        &self,
        moving: &PhysicsGeometry2D,
        translation: Vec2,
        max_fraction: f32,
        can_encroach: bool,
    ) -> Option<ShapeSweepResult2D> {
        let mut closest: Option<ShapeSweepResult2D> = None;
        for edge in self.segments() {
            let hit = edge.cast_proxy_input(moving, translation, max_fraction, can_encroach)?;
            if hit.fraction == 0. {
                return Some(hit);
            }
            if closest.is_none_or(|old| hit.fraction < old.fraction) {
                closest = Some(hit);
            }
        }
        closest
    }

    /// Nearest geometric hit, skipping missed segments.
    pub fn cast_shape(
        &self,
        moving: &PhysicsGeometry2D,
        d: Vec2,
        length: f32,
    ) -> Option<(f32, Vec2, Vec2)> {
        self.segments()
            .filter_map(|s| s.cast_shape(moving, d, length))
            .min_by(|a, b| a.0.total_cmp(&b.0))
    }
}
/// Signed distance along the plane's unit normal. Offset is the normal coordinate of the plane.
pub struct PhysicsPlane2D {
    normal: Vec2,
    offset: f32,
}
impl PhysicsPlane2D {
    pub fn new(normal: Vec2, offset: f32) -> Result<Self> {
        ensure!(offset.is_finite(), "Invalid plane offset");
        Ok(Self {
            normal: normal
                .try_normalize()
                .ok_or_else(|| anyhow::anyhow!("Invalid plane normal"))?,
            offset,
        })
    }
    pub fn separation(&self, point: Vec2) -> f32 {
        self.normal.dot(point) - self.offset
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn segment_circle_manifold_has_world_anchors_and_speculative_margin() -> Result<()> {
        let segment = SegmentGeometry2D::new(-4. * Vec2::X, 4. * Vec2::X);
        let pose = PhysicsPose2D { position: Vec2::new(6.,7.), radians: std::f32::consts::FRAC_PI_2 };
        let circle = PhysicsGeometry2D::circle(Vec2::ZERO, 1.)?;
        let contact = segment.intersect_circle(pose, &circle, PhysicsPose2D::at(Vec2::new(6.5,8.)))?;
        let point = contact.active_points()[0];
        assert!((point.separation + 0.5).abs() < 1e-5);
        assert!(point.point.abs_diff_eq(Vec2::new(5.75,8.), 1e-5));
        assert!(point.anchor_a.abs_diff_eq(Vec2::new(-0.25,1.), 1e-5));
        assert!(point.anchor_b.abs_diff_eq(Vec2::new(-0.75,0.), 1e-5));
        let capsule = PhysicsGeometry2D::capsule(segment.point1, segment.point2, 0.25)?;
        let other_pose = PhysicsPose2D::at(Vec2::new(6.5, 8.));
        let capsule_first = capsule.circle_pair_manifold_at(pose, &circle, other_pose)?;
        assert_eq!(circle.circle_pair_manifold_at(other_pose, &capsule, pose)?, capsule_first);
        assert!((capsule_first.points[0].separation + 0.75).abs() < 1e-5);
        let circle_pair = circle.circle_pair_manifold_at(Default::default(), &circle, PhysicsPose2D::at(Vec2::X))?;
        assert_eq!(circle_pair.points[0].point, Vec2::X * 0.5);
        let square = PhysicsGeometry2D::rectangle(Vec2::ONE)?;
        let circle_pose = PhysicsPose2D::at(Vec2::new(1.5, 0.25));
        let polygon_hit = circle.circle_pair_manifold_at(circle_pose, &square, Default::default())?;
        assert_eq!(polygon_hit.normal, Vec2::X);
        assert!(polygon_hit.points[0].point.abs_diff_eq(Vec2::new(0.75, 0.25), 1e-6));
        for (height, count) in [(0.,1), (1.015,1), (1.025,0)] {
            let contact = segment.intersect_circle(Default::default(), &circle, PhysicsPose2D::at(Vec2::Y * height))?;
            assert_eq!(contact.active_points().len(), count);
            assert_eq!(contact.speculative_point_count(), 2);
            if height == 0. { assert_eq!(contact.normal, Vec2::ZERO); }
        }
        Ok(())
    }
    use super::*;
    #[test]
    fn concave_contour_preserves_area_and_notch_after_transform() -> Result<()> {
        let quad = [[0., 0.], [2., 0.], [2., 2.], [0., 1.]].map(Vec2::from);
        let triangles =
            PhysicsGeometry2D::tessellate_contour(&quad, Default::default(), Vec2::ONE, 0.2, true)?;
        assert_eq!(triangles.len(), 2);
        for t in triangles {
            assert!(t.vertices().contains(&quad[1]) && t.vertices().contains(&quad[3]));
            assert_eq!(t.radius(), 0.2);
        }
        let vertices = [[0., 0.], [2., 0.], [2., 1.], [1., 1.], [1., 2.], [0., 2.]].map(Vec2::from);
        let pose = PhysicsPose2D {
            position: Vec2::new(4., 2.),
            radians: 0.6,
        };
        let scale = Vec2::new(-2., 3.);
        let parts = PhysicsGeometry2D::polygons_from_contour(&vertices, pose, scale, 0.)?;
        let area: f32 = parts
            .iter()
            .map(|p| p.mass_configuration(1.).unwrap().mass)
            .sum();
        assert!((area - 18.).abs() < 1e-4);
        assert!(
            parts
                .iter()
                .any(|p| p.contains_point(pose.point(scale * Vec2::new(1.5, 0.5))))
        );
        assert!(
            !parts
                .iter()
                .any(|p| p.contains_point(pose.point(scale * Vec2::splat(1.5))))
        );
        assert!(PhysicsGeometry2D::polygons_from_contour(&vertices, pose, Vec2::ZERO, 0.).is_err());
        Ok(())
    }
    #[test]
    fn rigid_geometry_queries_and_transforms_agree() -> Result<()> {
        let bounds = PhysicsBounds2D::new(Vec2::ONE, -Vec2::ONE);
        let b = PhysicsGeometry2D::rectangle(Vec2::ONE)?;
        assert_eq!(b.bounds(), bounds);
        let pose = PhysicsPose2D {
            position: Vec2::new(2., 3.),
            radians: std::f32::consts::FRAC_PI_2,
        };
        let moved = b.transformed(pose);
        assert!(moved.contains_point(pose.position));
        assert!(
            moved
                .inverse_transformed(pose)
                .bounds()
                .min
                .abs_diff_eq(bounds.min, 1e-5)
        );
        let rotation = PhysicsRotation2D::from_degrees(90.);
        assert!(rotation.rotate_vector(Vec2::X).abs_diff_eq(Vec2::Y, 1e-6));
        let chain = PhysicsChainGeometry2D::new(vec![Vec2::ZERO, Vec2::X, Vec2::ONE], false)?;
        assert_eq!(chain.segments().count(), 2);
        assert_eq!(chain.closest_point(Vec2::new(0.5, -1.)), Vec2::new(0.5, 0.));
        let disk = PhysicsGeometry2D::circle(-4. * Vec2::X, 0.5)?;
        let mass = disk.mass_configuration(2.)?;
        assert!((mass.mass - std::f32::consts::PI / 2.).abs() < 1e-6);
        let hit = b.cast_shape(&disk, Vec2::X, 8.).unwrap();
        let sweep = b.sweep_translation(&disk, 8. * Vec2::X).unwrap();
        assert!((sweep.fraction - hit.0 / 8.).abs() < 1e-6);
        assert!(b.sweep_translation(&disk, -Vec2::X).is_none());
        let edge = PhysicsGeometry2D::segment(Vec2::ZERO, 4. * Vec2::X)?;
        assert_eq!(
            edge.scaled_segment(-0.5)?.vertices(),
            &[3. * Vec2::X, Vec2::X]
        );
        assert_eq!(edge.scaled_segment(0.)?.vertices(), &[2. * Vec2::X]);
        assert!((hit.0 - 2.5).abs() < 1e-5);
        assert!(b.cast_shape(&b, Vec2::X, 8.).is_none());
        Ok(())
    }
}

/// A finite parametric ray, p(t) = origin + translation * t.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CastRayInput2D {
    pub origin: Vec2,
    pub translation: Vec2,
    pub max_fraction: f32,
}

impl CastRayInput2D {
    pub fn new(origin: Vec2, translation: Vec2) -> Self {
        Self {
            origin,
            translation,
            max_fraction: 1.0,
        }
    }
    pub fn from_to(from: Vec2, to: Vec2) -> Self {
        Self::new(from, to - from)
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BoundsRayHit2D {
    pub point: Vec2,
    pub normal: Vec2,
    pub fraction: f32,
}

impl PhysicsBounds2D {
    /// Entry hit only. A cast starting within the box has no entry surface.
    pub fn cast_ray(self, ray: CastRayInput2D) -> Option<BoundsRayHit2D> {
        if !self.min.is_finite()
            || !self.max.is_finite()
            || !self.min.cmple(self.max).all()
            || !ray.origin.is_finite()
            || !ray.translation.is_finite()
            || !ray.max_fraction.is_finite()
            || ray.max_fraction < 0.0
        {
            return None;
        }
        let mut enter = f32::NEG_INFINITY;
        let mut leave = ray.max_fraction;
        let mut normal = Vec2::ZERO;
        for (axis, unit) in [Vec2::X, Vec2::Y].into_iter().enumerate() {
            let from = ray.origin[axis];
            let step = ray.translation[axis];
            if step == 0.0 {
                if from < self.min[axis] || from > self.max[axis] {
                    return None;
                }
                continue;
            }
            let a = (self.min[axis] - from) / step;
            let b = (self.max[axis] - from) / step;
            if a.min(b) > enter {
                enter = a.min(b);
                normal = -step.signum() * unit;
            }
            leave = leave.min(a.max(b));
            if enter > leave {
                return None;
            }
        }
        (enter >= 0.0).then(|| BoundsRayHit2D {
            point: ray.origin + ray.translation * enter,
            normal,
            fraction: enter,
        })
    }
}

impl PhysicsPose2D {
    pub fn at(position: Vec2) -> Self {
        Self {
            position,
            radians: 0.0,
        }
    }
    pub fn with_rotation(position: Vec2, rotation: PhysicsRotation2D) -> Self {
        Self {
            position,
            radians: rotation.radians(),
        }
    }
}

#[cfg(test)]
mod cast_input_tests {
    use super::*;
    #[test]
    fn casts_report_entry_and_respect_travel_fraction() {
        let bounds = PhysicsBounds2D::new(Vec2::ZERO, Vec2::splat(2.0));
        let mut ray = CastRayInput2D::from_to(Vec2::new(4.0, 1.0), Vec2::new(0.0, 1.0));
        let hit = bounds.cast_ray(ray).unwrap();
        assert_eq!(
            (hit.point, hit.normal, hit.fraction),
            (Vec2::new(2.0, 1.0), Vec2::X, 0.5)
        );
        ray.max_fraction = 0.49;
        assert!(bounds.cast_ray(ray).is_none());
        assert!(
            bounds
                .cast_ray(CastRayInput2D::new(Vec2::ONE, Vec2::X))
                .is_none()
        );
        assert!(
            bounds
                .cast_ray(CastRayInput2D::new(Vec2::ONE, Vec2::ZERO))
                .is_none()
        );
        assert!(
            bounds
                .cast_ray(CastRayInput2D::new(Vec2::new(-1., 3.), Vec2::X))
                .is_none()
        );
        let pose = PhysicsPose2D::with_rotation(Vec2::ONE, PhysicsRotation2D::from_degrees(90.0));
        assert!(pose.point(Vec2::X).abs_diff_eq(Vec2::new(1.0, 2.0), 1e-6));
    }
}

impl From<Vec2> for PhysicsPose2D {
    fn from(position: Vec2) -> Self {
        Self::at(position)
    }
}
impl From<PhysicsRotation2D> for PhysicsPose2D {
    fn from(rotation: PhysicsRotation2D) -> Self {
        Self::with_rotation(Vec2::ZERO, rotation)
    }
}

#[cfg(test)]
mod rounded_mass_tests {
    use super::*;
    #[test]
    fn reflected_nonuniform_matrix_scales_radius_and_batch_failure_is_atomic() -> Result<()> {
        let circle = PhysicsGeometry2D::circle(Vec2::ONE, 2.)?;
        let matrix = glam::Mat4::from_scale(glam::Vec3::new(-3., 2., 1.));
        let moved = circle.transformed_matrix(matrix, true)?;
        assert_eq!(moved.vertices(), &[Vec2::new(-3., 2.)]);
        assert_eq!(moved.radius(), 6.);
        let restored = moved.inverse_transformed_matrix(matrix, true)?;
        assert_eq!(restored.radius(), 2.);
        assert!(restored.vertices()[0].abs_diff_eq(Vec2::ONE, 1e-6));
        let mut batch = [circle, PhysicsGeometry2D::segment(Vec2::ZERO, Vec2::X)?];
        let collapse = glam::Mat4::from_scale(glam::Vec3::new(0., 2., 1.));
        assert!(
            PhysicsGeometry2D::transform_slice(&mut batch, |g| g
                .transformed_matrix(collapse, false))
            .is_err()
        );
        assert_eq!(batch[0].vertices(), &[Vec2::ONE]);
        Ok(())
    }
    #[test]
    fn rounded_square_mass_includes_margin_and_obeys_parallel_axis_theorem() -> Result<()> {
        let r = 0.5;
        let points = PhysicsGeometry2D::rectangle(Vec2::ONE)?.vertices().to_vec();
        let geometry = PhysicsGeometry2D::new(points, r)?;
        let mass = geometry.mass_configuration(1.)?;
        let expected = (2. + 2. * r * (1.412 / std::f32::consts::SQRT_2)).powi(2);
        assert!((mass.mass - expected).abs() < 2e-5);
        assert!(mass.center.length() < 1e-5);
        let offset = Vec2::new(1.5, -2.0);
        let translated = geometry
            .transformed(PhysicsPose2D::at(offset))
            .mass_configuration(1.)?;
        assert!(translated.center.abs_diff_eq(offset, 1e-5));
        assert!(
            (translated.inertia_about_origin
                - (mass.inertia_about_origin + mass.mass * offset.length_squared()))
            .abs()
                < 0.0001
        );
        Ok(())
    }
}
