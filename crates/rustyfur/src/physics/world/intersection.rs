use super::super::geometry::{GeometryManifold2D, PhysicsGeometry2D};
use super::*;

impl PhysicsWorld2D {
    /// Query the fixtures at their current body poses without advancing the simulation.
    pub fn shape_intersect(
        &self,
        a: PhysicsShapeHandle,
        b: PhysicsShapeHandle,
    ) -> Result<GeometryManifold2D> {
        self.shape_intersect_at(a, self.pose(a.body)?, b, self.pose(b.body)?)
    }

    /// Use local fixture geometry with explicit poses, without modifying the bodies.
    pub fn shape_intersect_at(
        &self,
        a: PhysicsShapeHandle,
        pa: PhysicsPose2D,
        b: PhysicsShapeHandle,
        pb: PhysicsPose2D,
    ) -> Result<GeometryManifold2D> {
        let fa = self.fixture(a)?;
        let fb = self.fixture(b)?;
        let (x, y) = (&fa.geometry, &fb.geometry);
        // In the release-specific query path a reverse pair dispatches to
        // the forward routine with the original argument fields. Model the
        // observed values explicitly, never by reinterpreting native memory.
        if self.unity_ordered_intersections && x.vertices().len() == 1 && y.vertices().len() > 1 {
            ensure!(
                pa.position.is_finite()
                    && pb.position.is_finite()
                    && pa.radians.is_finite()
                    && pb.radians.is_finite(),
                "Invalid intersection pose"
            );
            let first = y.vertices()[0];
            if y.vertices().len() >= 3 {
                let anchor = pb.position - pa.position + pb.vector(first);
                return Ok(GeometryManifold2D::single(
                    Vec2::ZERO,
                    anchor,
                    f32::MIN,
                    pa.position,
                    pb.position,
                ));
            }
            let radius = y.vertices()[1].x;
            let start = x.vertices()[0];
            let end = Vec2::X * x.radius();
            if radius < 0. || start == end {
                return Ok(Default::default());
            }
            let disk = PhysicsGeometry2D::circle(first, radius)?;
            if fb.chain_neighbors.is_some() {
                let link = crate::physics::chain_segment::ChainSegment2D::new(
                    Vec2::ZERO,
                    start,
                    end,
                    Vec2::ZERO,
                )?;
                return link.intersect_circle(pa, &disk, pb);
            }
            return crate::physics::geometry::SegmentGeometry2D::new(start, end)
                .intersect_circle(pa, &disk, pb);
        }
        if self.unity_ordered_intersections && fb.chain_neighbors.is_some() {
            return Ok(Default::default());
        }
        if let Some([before, after]) = fa.chain_neighbors {
            if fb.chain_neighbors.is_some() || (y.vertices().len() == 2 && y.radius() == 0.) {
                return Ok(Default::default());
            }
            let [start, end] = x.vertices() else {
                anyhow::bail!("Invalid chain edge")
            };
            let chain =
                crate::physics::chain_segment::ChainSegment2D::new(before, *start, *end, after)?;
            return match y.vertices().len() {
                1 => chain.intersect_circle(pa, y, pb),
                2 => PhysicsQuery2D::chain_segment_and_capsule(chain, pa, y, pb),
                _ => PhysicsQuery2D::chain_segment_and_polygon(chain, pa, y, pb),
            };
        }
        if fb.chain_neighbors.is_some() {
            return self.shape_intersect_at(b, pb, a, pa);
        }
        match (x.vertices().len(), y.vertices().len()) {
            (2, 2) if x.radius() == 0. && y.radius() == 0. => Ok(Default::default()),
            (2, 2) if y.radius() == 0. => {
                // The ordered shape query treats the first capsule as an edge here.
                let origin = pa.vector(x.vertices()[0]);
                let left =
                    PhysicsGeometry2D::segment(Vec2::ZERO, pa.vector(x.vertices()[1]) - origin)?
                        .convex();
                let displacement = pb.position - pa.position;
                let relative = |v| (displacement + pb.vector(v)) - origin;
                let right = PhysicsGeometry2D::segment(
                    relative(y.vertices()[0]),
                    relative(y.vertices()[1]),
                )?
                .convex();
                let mut result = GeometryManifold2D::pair_faces(
                    [&left, &right],
                    [-origin, displacement - origin],
                );
                let count = result.active_points().len();
                for p in &mut result.points[..count] {
                    p.point += pa.position + origin;
                }
                Ok(result)
            }
            (2, 2) if x.radius() > 0. => y.intersect_at(pb, x, pa),
            (2, 3..) if x.radius() > 0. => Ok(Default::default()),
            (3.., 2) if y.radius() == 0. => Ok(Default::default()),
            _ => x.intersect_at(pa, y, pb),
        }
    }
}

impl PhysicsQuery2D {
    /// Resolve both local shapes against the supplied poses without touching the simulated bodies.
    pub fn shape_and_shape(
        world: &PhysicsWorld2D,
        a: PhysicsShapeHandle,
        pa: PhysicsPose2D,
        b: PhysicsShapeHandle,
        pb: PhysicsPose2D,
    ) -> Result<GeometryManifold2D> {
        world.shape_intersect_at(a, pa, b, pb)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn native_shape_intersections() -> Result<()> {
        let mut world = PhysicsWorld2D::new();
        let mut create = || -> Result<_> {
            let body = world.create_body(Default::default(), Default::default())?;
            let rect = PhysicsGeometry2D::rectangle(Vec2::new(0.7, 0.6))?;
            let shapes = [
                PhysicsGeometry2D::segment(Vec2::new(-0.35, 0.2), Vec2::new(0.8, -0.5))?,
                PhysicsGeometry2D::capsule(Vec2::new(-0.6, -0.4), Vec2::new(0.3, 0.6), 0.35)?,
                PhysicsGeometry2D::new(rect.vertices().to_vec(), 0.15)?,
                PhysicsGeometry2D::circle(Vec2::new(0.15, 0.3), 0.45)?,
            ];
            let handles = shapes
                .into_iter()
                .map(|g| world.create_shape(body, g, 1.))
                .collect::<Result<Vec<_>>>()?;
            Ok((body, handles))
        };
        let (a, first) = create()?;
        let (b, second) = create()?;
        for (variant, data, expected) in [
            (
                0,
                include_str!("testdata/unity_shape_intersections.txt"),
                4200,
            ),
            (
                1,
                include_str!("testdata/unity_chain_intersections.txt"),
                3150,
            ),
            (2, include_str!("testdata/unity_chain_corners.txt"), 4950),
            (3, include_str!("testdata/unity_chain_grid.txt"), 891),
        ] {
            let mut first = first.clone();
            let mut second = second.clone();
            if variant == 3 {
                second[1] = world.create_shape(
                    b,
                    PhysicsGeometry2D::capsule(-0.5 * Vec2::X, 0.5 * Vec2::X, 0.35)?,
                    1.,
                )?;
                second[2] = world.create_shape(
                    b,
                    PhysicsGeometry2D::rectangle(Vec2::new(0.5, 0.4))?,
                    1.,
                )?;
                second[3] =
                    world.create_shape(b, PhysicsGeometry2D::circle(Vec2::ZERO, 0.45)?, 1.)?;
            }
            if variant != 0 {
                for (i, h) in first.iter_mut().take(3).enumerate() {
                    let bend = i as f32 - 1.;
                    let (before, after) = if variant != 2 {
                        (Vec2::new(-2., bend), Vec2::new(2., bend))
                    } else {
                        (Vec2::new(-1.5, bend), Vec2::new(1.25, -bend))
                    };
                    let chain = crate::physics::chain_segment::ChainSegment2D::new(
                        before,
                        -Vec2::X,
                        Vec2::X,
                        after,
                    )?;
                    *h = world.create_chain_segment(a, chain, None)?;
                }
            }
            assert_eq!(data.lines().count(), expected);
            let mut failures = Vec::new();
            for row in data.lines() {
                let f: Vec<f32> = row.split_whitespace().map(|s| s.parse().unwrap()).collect();
                let k = f[1] as usize;
                let v = |j: usize| Vec2::new(f[j], f[j + 1]);
                let pa = PhysicsPose2D {
                    position: Vec2::new(1., -2.),
                    radians: f[4],
                };
                let pb = PhysicsPose2D {
                    position: v(2),
                    radians: f[5],
                };
                let (x, y) = (first[k / 4], second[k % 4]);
                let explicit = PhysicsQuery2D::shape_and_shape(&world, x, pa, y, pb)?;
                if k == 1 {
                    world.set_pose(a, pa)?;
                    world.set_pose(b, pb)?;
                }
                for m in [explicit, world.shape_intersect(x, y)?] {
                    if m.active_points().len() != f[6] as usize
                        || !m.normal.abs_diff_eq(v(7), 1e-4)
                        || !m.active_points().iter().enumerate().all(|(i, h)| {
                            let j = 9 + 8 * i;
                            h.point.abs_diff_eq(v(j), 1e-4)
                                && h.anchor_a.abs_diff_eq(v(j + 2), 1e-4)
                                && h.anchor_b.abs_diff_eq(v(j + 4), 1e-4)
                                && (h.separation - f[j + 6]).abs() <= 1e-4
                                && h.id == f[j + 7] as u16
                        })
                    {
                        failures.push(format!("{row} => {m:?}"));
                    }
                }
            }
            assert!(
                failures.is_empty(),
                "{} failures {:#?}",
                failures.len(),
                &failures[..failures.len().min(5)]
            );
        }
        Ok(())
    }

    #[test]
    fn reverse_queries_are_opt_in_and_never_drive_the_solver() -> Result<()> {
        let mut world = PhysicsWorld2D::new();
        let a = world.create_body(Default::default(), Default::default())?;
        let b = world.create_body(Default::default(), Default::default())?;
        let v = Vec2::new;
        let mut pairs = Vec::new();
        for other in [false, true] {
            let disk = if other {
                PhysicsGeometry2D::circle(v(-0.25, 0.2), 0.6)?
            } else {
                PhysicsGeometry2D::circle(v(0.15, 0.3), 0.45)?
            };
            let seg = if other {
                PhysicsGeometry2D::segment(v(0.15, 0.05), v(0.6, 0.2))?
            } else {
                PhysicsGeometry2D::segment(v(-0.35, 0.2), v(0.8, -0.5))?
            };
            let cap = if other {
                PhysicsGeometry2D::capsule(v(0.1, 0.1), v(0.8, 0.55), 0.35)?
            } else {
                PhysicsGeometry2D::capsule(v(-0.6, -0.4), v(0.3, 0.6), 0.35)?
            };
            let size = if other { v(1.2, 0.9) } else { v(0.7, 0.6) };
            let rect = PhysicsGeometry2D::rectangle(size)?;
            let poly = PhysicsGeometry2D::new(rect.vertices().to_vec(), 0.15)?;
            let first = world.create_shape(a, disk.clone(), 1.)?;
            for g in [seg, cap.clone(), poly.clone()] {
                pairs.push((first, world.create_shape(b, g, 1.)?));
            }
            if !other {
                let link = crate::physics::chain_segment::ChainSegment2D::new(
                    v(-2., 1.),
                    -Vec2::X,
                    Vec2::X,
                    v(2., 1.),
                )?;
                let target = world.create_chain_segment(b, link, None)?;
                for g in [disk, cap, poly] {
                    pairs.push((world.create_shape(a, g, 1.)?, target));
                }
            }
        }
        let (x, y) = pairs[2];
        assert!(!world.unity_ordered_intersections);
        assert!(world
            .shape_intersect(x, y)?
            .active_points()
            .iter()
            .all(|p| p.separation > -10.));
        world.unity_ordered_intersections = true;
        let mut bad = 0;
        for row in include_str!("testdata/unity_ordered_intersections.tsv").lines() {
            let f = row
                .split_whitespace()
                .map(str::parse::<f32>)
                .collect::<Result<Vec<_>, _>>()?;
            let k = f[1] as usize;
            let (x, y) = pairs[match f[0] as i32 {
                73 => k - 12,
                74 => k - 6,
                _ => k + 3,
            }];
            let p = |i: usize| v(f[i], f[i + 1]);
            let pa = PhysicsPose2D {
                position: v(1., -2.),
                radians: f[4],
            };
            let pb = PhysicsPose2D {
                position: p(2),
                radians: f[5],
            };
            world.set_pose(a, pa)?;
            world.set_pose(b, pb)?;
            let m = PhysicsQuery2D::shape_and_shape(&world, x, pa, y, pb)?;
            assert_eq!(m, world.shape_intersect(x, y)?);
            if !(m.active_points().len() == f[6] as usize
                && m.normal.abs_diff_eq(p(7), 1e-4)
                && m.active_points().iter().all(|h| {
                    h.point.abs_diff_eq(p(9), 1e-4)
                        && h.anchor_a.abs_diff_eq(p(11), 1e-4)
                        && h.anchor_b.abs_diff_eq(p(13), 1e-4)
                        && (h.separation - f[15]).abs() <= 1e-4
                        && h.id == f[16] as u16
                }))
            {
                bad += 1;
                if bad < 5 {
                    println!("REVMISS {row} {m:?}");
                }
            }
        }
        assert_eq!(bad, 0);
        Ok(())
    }
}
