use super::*;
use geometry::ShapeDistanceResult2D;

#[derive(Clone, Copy)]
pub enum ShapeDistanceTarget2D<'a> {
    Shape(PhysicsShapeHandle),
    ShapeAt(PhysicsShapeHandle, PhysicsPose2D),
    Shapes(&'a [PhysicsShapeHandle]),
    Body(PhysicsBodyHandle),
}

pub(super) fn query_distance<'w>(
    shape: PhysicsShapeHandle,
    target: ShapeDistanceTarget2D<'_>,
    radii: bool,
    world_for: impl Fn(PhysicsBodyHandle) -> Result<&'w PhysicsWorld2D>,
) -> Result<ShapeDistanceResult2D> {
    let world = world_for(shape.body)?;
    let source = world.fixture(shape)?.geometry;
    let pose = world.pose(shape.body)?;
    let distance = |other: PhysicsShapeHandle, override_pose: Option<PhysicsPose2D>| {
        let world = world_for(other.body)?;
        let geometry = world.fixture(other)?.geometry;
        let other_pose = match override_pose {
            Some(value) => value,
            None => world.pose(other.body)?,
        };
        source.distance_result_at(pose, &geometry, other_pose, radii)
    };
    let attached;
    let shapes = match target {
        ShapeDistanceTarget2D::Shape(s) => return distance(s, None),
        ShapeDistanceTarget2D::ShapeAt(s, t) => return distance(s, Some(t)),
        ShapeDistanceTarget2D::Shapes(input) => input,
        ShapeDistanceTarget2D::Body(b) => {
            attached = world_for(b)?.shapes_in(b, allocator_api2::alloc::Global)?;
            ensure!(!attached.is_empty(), "Distance target body has no shapes");
            attached.as_slice()
        }
    };
    let mut nearest: Option<ShapeDistanceResult2D> = None;
    for &shape in shapes {
        let hit = distance(shape, None)?;
        if nearest
            .as_ref()
            .is_none_or(|previous| hit.distance < previous.distance)
        {
            nearest = Some(hit);
        }
    }
    Ok(nearest.unwrap_or_default())
}

impl PhysicsWorld2D {
    pub fn shape_distance_result(
        &self,
        shape: PhysicsShapeHandle,
        target: ShapeDistanceTarget2D<'_>,
        use_radii: bool,
    ) -> Result<ShapeDistanceResult2D> {
        query_distance(shape, target, use_radii, |_| Ok(self))
    }
    pub fn body_shape_distance(
        &self,
        body: PhysicsBodyHandle,
        shape: PhysicsShapeHandle,
        use_radii: bool,
    ) -> Result<ShapeDistanceResult2D> {
        self.shape_distance_result(shape, ShapeDistanceTarget2D::Body(body), use_radii)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ShapeDistanceTarget2D::*;
    use geometry::PhysicsGeometry2D as Geo;

    #[test]
    fn rounded_witnesses_and_iterations_match_native_at_independent_poses() -> Result<()> {
        let mut w = PhysicsWorld2D::new();
        let a = w.create_default_body()?;
        let b = w.create_default_body()?;
        let sq = Geo::new(
            vec![
                -Vec2::ONE,
                Vec2::new(1., -1.),
                Vec2::ONE,
                Vec2::new(-1., 1.),
            ],
            0.25,
        )?;
        let x = w.create_default_shape(a, sq)?;
        let y = w.create_default_shape(b, Geo::capsule(-Vec2::X, Vec2::X, 0.3)?)?;
        for (pos, degrees, d, pa, pb, n, it) in [
            (
                Vec2::ZERO,
                0_f32,
                0.,
                Vec2::new(-0.5, 0.),
                Vec2::new(-0.5, 0.),
                Vec2::ZERO,
                0,
            ),
            (
                Vec2::new(0.2, 0.5),
                35.,
                0.,
                Vec2::new(-0.260355, 0.177656),
                Vec2::new(-0.260355, 0.177656),
                Vec2::ZERO,
                0,
            ),
            (
                Vec2::new(2., 1.),
                35.,
                0.,
                Vec2::new(1.25, 0.426424),
                Vec2::new(0.880848, 0.426424),
                Vec2::X,
                3,
            ),
            (
                Vec2::new(4., -3.),
                35.,
                2.82333565,
                Vec2::new(1.161624, -1.190729),
                Vec2::new(2.986899, -3.344701),
                Vec2::new(0.646496, -0.762917),
                2,
            ),
        ] {
            let pose = PhysicsPose2D {
                position: pos,
                radians: degrees.to_radians(),
            };
            let r = w.shape_distance_result(x, ShapeAt(y, pose), true)?;
            assert!(
                r.point_a.abs_diff_eq(pa, 0.00001) && r.point_b.abs_diff_eq(pb, 0.00001),
                "{r:?} expected {pa} {pb}"
            );
            assert!(r.normal.abs_diff_eq(n, 0.00001) && (r.distance - d).abs() < 0.00001);
            assert_eq!(r.iterations, it);
            w.set_pose(b, pose)?;
            let reverse = w.body_shape_distance(a, y, true)?;
            assert!(
                reverse.point_a.abs_diff_eq(pb, 0.00001) && reverse.normal.abs_diff_eq(-n, 0.00001)
            );
        }
        Ok(())
    }

    #[test]
    fn mixed_world_span_ties_and_body_order_match_unity() -> Result<()> {
        let mut scenes = scenes::PhysicsScenes2D::default();
        let id = scenes.default_scene();
        let other = scenes.create();
        let left = scenes.get_mut(id).unwrap();
        let a = left.create_default_body()?;
        let x = left.create_default_shape(a, Geo::circle(Vec2::X, 1.)?)?;
        let right = scenes.get_mut(other).unwrap();
        let empty = right.create_default_body()?;
        let b = right.create_default_body()?;
        let y = right.create_default_shape(b, Geo::circle(Vec2::ZERO, 0.5)?)?;
        let z = right.create_default_shape(b, Geo::rectangle(Vec2::ONE)?)?;
        right.set_pose(b, PhysicsPose2D::at(Vec2::X * 2.))?;
        assert_eq!(
            scenes.shape_distance_result(x, Shapes(&[]), true)?,
            Default::default()
        );
        assert!(scenes.shape_distance_result(x, Body(empty), true).is_err());
        let first = scenes.shape_distance_result(x, Shapes(&[y, z]), true)?;
        assert_eq!(
            (
                first.distance,
                first.point_a,
                first.point_b,
                first.iterations
            ),
            (0., Vec2::X * 2., Vec2::X * 1.5, 1)
        );
        let last = scenes.shape_distance_result(x, Body(b), true)?;
        assert_eq!(
            (last.point_a, last.point_b, last.iterations),
            (Vec2::X, Vec2::X, 0)
        );
        scenes.get_mut(other).unwrap().destroy_shape(z)?;
        assert!(
            scenes
                .shape_distance_result(x, Shapes(&[y, z]), true)
                .is_err()
        );
        let r = scenes.shape_distance_result(x, Shape(y), false)?;
        assert_eq!((r.distance, r.normal), (1., Vec2::X));
        Ok(())
    }
}
