use super::*;
use crate::physics::geometry::PhysicsPose2D;

/// Polygon input to a cut. Output vertices use this target's local coordinates.
pub struct FragmentGeometry2D<'a> {
    pub pose: PhysicsPose2D,
    polygons: &'a [PhysicsGeometry2D],
}
impl<'a> FragmentGeometry2D<'a> {
    pub fn new(pose: PhysicsPose2D, polygons: &'a [PhysicsGeometry2D]) -> Result<Self> {
        ensure!(
            pose.position.is_finite() && pose.radians.is_finite(),
            "Invalid fragment pose"
        );
        ensure!(
            !polygons.is_empty() && polygons.iter().all(|p| p.vertices().len() >= 3),
            "Expected target polygons"
        );
        Ok(Self { pose, polygons })
    }
    fn valid_polygons(&self) -> impl Iterator<Item = &PhysicsGeometry2D> {
        self.polygons.iter().filter(|p| p.radius() == 0.)
    }
    fn cut_pieces(
        polygons: &[PhysicsGeometry2D],
        local_seeds: &[Vec2],
    ) -> Result<Vec<PhysicsGeometry2D>> {
        let mut pieces = Vec::new();
        for polygon in polygons {
            let result = fragment(polygon, local_seeds, 8)?;
            for part in result.broken.into_iter().chain(result.unbroken) {
                pieces.extend(split_to_eight(part)?);
            }
        }
        Ok(pieces)
    }
    /// World-space seeds partition both the target and the optional carving mask.
    pub fn fragment(&self, mask: Option<&Self>, seeds: &[Vec2]) -> Result<Fragments2D> {
        ensure!(
            seeds.len() >= 2 && seeds.iter().all(|p| p.is_finite()),
            "Expected two or more finite fragment points"
        );
        let inverse = self.pose.inverse();
        let seeds: Vec<_> = seeds.iter().map(|&s| inverse.point(s)).collect();
        let target: Vec<_> = self.valid_polygons().cloned().collect();
        if let Some(mask) = mask {
            let map = inverse.compose(mask.pose);
            let cutter: Vec<_> = mask.valid_polygons().map(|g| g.transformed(map)).collect();
            let clip_target = |op| {
                let mut composer = PhysicsComposer2D::default();
                composer.add_layer_group(ComposeOperation::Union, target.clone());
                composer.add_layer_group(op, cutter.clone());
                composer.polygons(8)
            };
            let mut unbroken = Vec::new();
            for piece in clip_target(ComposeOperation::Subtract)? {
                unbroken.extend(split_to_eight(piece)?);
            }
            return Ok(Fragments2D {
                broken: Self::cut_pieces(&clip_target(ComposeOperation::Intersect)?, &seeds)?,
                unbroken,
            });
        }
        let hit = seeds
            .iter()
            .any(|&s| target.iter().any(|p| p.contains_point(s)));
        let pieces = Self::cut_pieces(&target, &seeds)?;
        Ok(if hit {
            Fragments2D {
                broken: pieces,
                unbroken: vec![],
            }
        } else {
            Fragments2D {
                broken: vec![],
                unbroken: pieces,
            }
        })
    }
    pub fn slice(&self, origin: Vec2, translation: Vec2) -> Result<Slice2D> {
        ensure!(
            origin.is_finite() && translation.is_finite() && translation != Vec2::ZERO,
            "Invalid slicing ray"
        );
        let inverse = self.pose.inverse();
        let normal = inverse.vector(translation).perp();
        let mut result = Slice2D {
            positive: vec![],
            negative: vec![],
        };
        for p in self.valid_polygons() {
            let parts = slice(p, inverse.point(origin), normal, 8)?;
            for piece in parts.positive {
                result.positive.extend(split_to_eight(piece)?);
            }
            for piece in parts.negative {
                result.negative.extend(split_to_eight(piece)?);
            }
        }
        Ok(result)
    }
}
fn split_to_eight(p: PhysicsGeometry2D) -> Result<Vec<PhysicsGeometry2D>> {
    if p.vertices().len() <= 8 {
        Ok(vec![p])
    } else {
        PhysicsGeometry2D::polygons_from_contour(
            p.vertices(),
            PhysicsPose2D::default(),
            Vec2::ONE,
            0.,
        )
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn masked_fragments_conserve_area_in_target_coordinates() -> Result<()> {
        let square = [PhysicsGeometry2D::rectangle(Vec2::ONE)?];
        let target = FragmentGeometry2D::new(PhysicsPose2D::at(Vec2::splat(4.)), &square)?;
        let mask = FragmentGeometry2D::new(PhysicsPose2D::at(Vec2::new(5., 4.)), &square)?;
        let seeds = [Vec2::new(4.4, 4.), Vec2::new(4.6, 4.)];
        let area = |ps: &[PhysicsGeometry2D]| {
            ps.iter()
                .map(|p| p.mass_configuration(1.).unwrap().mass)
                .sum::<f32>()
        };
        let parts = target.fragment(Some(&mask), &seeds)?;
        assert!((area(&parts.broken) - 2.).abs() < 1e-4);
        assert!((area(&parts.unbroken) - 2.).abs() < 1e-4);
        assert!(target.fragment(None, &seeds)?.unbroken.is_empty());
        assert!(
            target
                .fragment(None, &[Vec2::X, Vec2::Y])?
                .broken
                .is_empty()
        );
        let slice = target.slice(Vec2::splat(4.), Vec2::Y)?;
        assert!((area(&slice.positive) - 2.).abs() < 1e-4);
        assert!(
            slice
                .positive
                .iter()
                .flat_map(|p| p.vertices())
                .all(|v| v.x <= 0.)
        );
        Ok(())
    }
}
