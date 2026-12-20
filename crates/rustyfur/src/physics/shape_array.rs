use super::geometry::PhysicsGeometry2D;
use anyhow::{Result, ensure};
use glam::Vec2;

/// Inline scratch storage for the eight vertices of a low-level convex polygon.
#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub struct ShapeArray2D([Vec2; 8]);

/// Editable polygon definition with a fixed number of live vertices.
/// Validate before supplying its data to a world or geometry query.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ConvexHull2D {
    storage: ShapeArray2D,
    count: usize,
}
impl ConvexHull2D {
    pub fn from_points(points: &[Vec2]) -> Result<Self> {
        ensure!(points.iter().all(|p| p.is_finite()), "Invalid hull vertex");
        let hull = super::paths::convex_hull(points.to_vec());
        Self::from_polygon(&PhysicsGeometry2D::polygon(hull)?)
    }
    pub fn from_polygon(polygon: &PhysicsGeometry2D) -> Result<Self> {
        Self::from_ordered(polygon.vertices())
    }
    pub(super) fn from_ordered(points: &[Vec2]) -> Result<Self> {
        Ok(Self {
            storage: ShapeArray2D::from_vertices(points)?,
            count: points.len(),
        })
    }
    pub fn as_slice(&self) -> &[Vec2] {
        &self.storage.0[..self.count]
    }
    pub fn as_mut_slice(&mut self) -> &mut [Vec2] {
        &mut self.storage.0[..self.count]
    }
    pub fn polygon(&self, radius: f32) -> Result<PhysicsGeometry2D> {
        PhysicsGeometry2D::new(self.as_slice().to_vec(), radius)
    }
}

impl ShapeArray2D {
    pub fn from_vertices(vertices: &[Vec2]) -> Result<Self> {
        ensure!(
            (3..=8).contains(&vertices.len()),
            "Expected three to eight initial vertices"
        );
        let mut array = Self::default();
        array.0[..vertices.len()].copy_from_slice(vertices);
        Ok(array)
    }
    pub fn as_slice(&self, count: usize) -> Result<&[Vec2]> {
        ensure!((1..=8).contains(&count), "Expected one to eight vertices");
        Ok(&self.0[..count])
    }
    pub fn as_mut_slice(&mut self, count: usize) -> Result<&mut [Vec2]> {
        ensure!((1..=8).contains(&count), "Expected one to eight vertices");
        Ok(&mut self.0[..count])
    }
    pub fn polygon(&self, count: usize) -> Result<PhysicsGeometry2D> {
        PhysicsGeometry2D::polygon(self.as_slice(count)?.to_vec())
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn padded_vertices_can_be_edited_and_passed_to_geometry() -> Result<()> {
        let mut hull =
            ConvexHull2D::from_points(&[Vec2::Y, Vec2::X, Vec2::ZERO, Vec2::splat(0.25)])?;
        assert_eq!(hull.as_slice().len(), 3);
        let triangle = hull.polygon(0.25)?;
        assert_eq!(triangle.radius(), 0.25);
        hull.as_mut_slice()[0] = hull.as_slice()[1];
        assert!(hull.polygon(0.).is_err());
        let mut v = ShapeArray2D::from_vertices(&[Vec2::ZERO, Vec2::X, Vec2::Y])?;
        assert_eq!(v.as_slice(8)?[7], Vec2::ZERO);
        v.as_mut_slice(3)?[1] = Vec2::X * 2.;
        assert!(v.polygon(3)?.contains_point(Vec2::new(1.4, 0.2)));
        assert!(v.as_slice(0).is_err() && v.as_slice(9).is_err());
        assert!(ShapeArray2D::from_vertices(&[Vec2::X; 2]).is_err());
        Ok(())
    }
}
