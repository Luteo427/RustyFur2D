use super::geometry::{
    BoundsRayHit2D, CastRayInput2D, PhysicsBounds2D, PhysicsGeometry2D, PhysicsPose2D,
};
use anyhow::{Result, ensure};
use glam::{Mat4, Vec2};

/// One collidable edge with two adjacent vertices describing its neighbourhood.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ChainSegment2D {
    points: [Vec2; 4],
}

impl ChainSegment2D {
    pub fn new(before: Vec2, start: Vec2, end: Vec2, after: Vec2) -> Result<Self> {
        let points = [before, start, end, after];
        ensure!(
            points.iter().all(|p| p.is_finite()) && start != end,
            "Invalid chain segment"
        );
        Ok(Self { points })
    }

    pub fn vertices(&self) -> &[Vec2; 4] {
        &self.points
    }

    /// Open chains reserve the first and last vertex for adjacency.
    pub fn create(vertices: &[Vec2], pose: PhysicsPose2D, closed: bool) -> Result<Vec<Self>> {
        let n = vertices.len();
        ensure!(
            n >= if closed { 3 } else { 4 },
            "Insufficient chain vertices"
        );
        let v = |i: usize| pose.point(vertices[i % n]);
        (0..if closed { n } else { n - 3 })
            .map(|i| {
                let j = if closed { (i + n - 1) % n } else { i };
                Self::new(v(j), v(j + 1), v(j + 2), v(j + 3))
            })
            .collect()
    }

    pub fn proxy(self) -> PhysicsGeometry2D {
        PhysicsGeometry2D::segment(self.points[1], self.points[2]).expect("validated segment")
    }

    /// Volume sweeps test the central edge from either side. Ghost vertices
    /// affect contact generation, not the endpoints of the queried segment.
    pub fn cast_proxy_input(
        self, moving: &PhysicsGeometry2D, translation: Vec2, max_fraction: f32, can_encroach: bool,
    ) -> Option<super::geometry::ShapeSweepResult2D> {
        self.proxy().cast_proxy_input(moving, translation, max_fraction, can_encroach)
    }

    pub fn transformed(self, pose: PhysicsPose2D) -> Result<Self> {
        let [a, b, c, d] = self.points.map(|p| pose.point(p));
        Self::new(a, b, c, d)
    }

    pub fn transformed_matrix(self, matrix: Mat4) -> Result<Self> {
        let [a, b, c, d] = self
            .points
            .map(|p| matrix.transform_point3(p.extend(0.)).truncate());
        Self::new(a, b, c, d)
    }

    pub fn inverse_transformed(self, pose: PhysicsPose2D) -> Result<Self> {
        self.transformed(pose.inverse())
    }

    pub fn inverse_transformed_matrix(self, matrix: Mat4) -> Result<Self> {
        let determinant = matrix.determinant();
        ensure!(
            determinant.is_finite() && determinant != 0.,
            "Singular chain transform"
        );
        self.transformed_matrix(matrix.inverse())
    }

    pub fn cast_shape(
        self,
        moving: &PhysicsGeometry2D,
        direction: Vec2,
        length: f32,
    ) -> Option<(f32, Vec2, Vec2)> {
        self.proxy().cast_shape(moving, direction, length)
    }

    /// Transform a whole slice atomically, including both adjacency vertices.
    pub fn transform_slice(
        segments: &mut [Self],
        transform: impl Fn(Self) -> Result<Self>,
    ) -> Result<()> {
        let moved: Result<Vec<Self>> = segments.iter().copied().map(transform).collect();
        segments.copy_from_slice(&moved?);
        Ok(())
    }

    pub fn bounds(self, pose: PhysicsPose2D) -> PhysicsBounds2D {
        PhysicsBounds2D::new(pose.point(self.points[1]), pose.point(self.points[2]))
    }

    pub fn closest_point(self, point: Vec2) -> Vec2 {
        self.proxy().closest_point(point)
    }

    /// The front face is on the right when walking from start to end.
    pub fn cast_ray(self, ray: CastRayInput2D, one_sided: bool) -> Option<BoundsRayHit2D> {
        let edge = self.points[2] - self.points[1];
        let offset = self.points[1] - ray.origin;
        let denominator = ray.translation.perp_dot(edge);
        if denominator == 0. || (one_sided && denominator >= 0.) || !ray.max_fraction.is_finite() {
            return None;
        }
        let fraction = offset.perp_dot(edge) / denominator;
        let along = offset.perp_dot(ray.translation) / denominator;
        if !(0.0..=ray.max_fraction).contains(&fraction) || !(0.0..=1.0).contains(&along) {
            return None;
        }
        let normal = edge.perp().try_normalize()? * denominator.signum();
        Some(BoundsRayHit2D {
            point: ray.origin + fraction * ray.translation,
            normal,
            fraction,
        })
    }
}

impl From<ChainSegment2D> for PhysicsGeometry2D {
    fn from(segment: ChainSegment2D) -> Self {
        segment.proxy()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn open_chain_ghosts_do_not_collide_and_winding_selects_front() -> Result<()> {
        let points = [Vec2::NEG_X, Vec2::ZERO, Vec2::X, Vec2::X * 2.];
        let segments = ChainSegment2D::create(&points, PhysicsPose2D::default(), false)?;
        assert_eq!(segments.len(), 1);
        let cast = |x, y| CastRayInput2D::new(Vec2::new(x, y), Vec2::new(0., -2. * y));
        let hit = segments[0].cast_ray(cast(0.5, -1.), true).unwrap();
        assert_eq!((hit.fraction, hit.normal), (0.5, Vec2::NEG_Y));
        assert!(segments[0].cast_ray(cast(0.5, 1.), true).is_none());
        assert!(segments[0].cast_ray(cast(-0.5, -1.), false).is_none());
        let triangle = ChainSegment2D::create(
            &[Vec2::ZERO, Vec2::X, Vec2::Y],
            PhysicsPose2D::default(),
            true,
        )?;
        assert_eq!(triangle[0].points, [Vec2::Y, Vec2::ZERO, Vec2::X, Vec2::Y]);
        Ok(())
    }
}
