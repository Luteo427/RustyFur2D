use super::*;
use crate::physics::chain_segment::ChainSegment2D;
use allocator_api2::{alloc::Allocator, vec::Vec as AllocVec};

impl PhysicsWorld2D {
    /// Volume queries use unsigned proxy separation, without the one-sided
    /// contact normal or neighboring edges used when solving a chain collision.
    pub(super) fn query_overlaps(&self, a: &PhysicsGeometry2D, b: &PhysicsGeometry2D) -> bool {
        a.distance(b).1 <= 0.0005 * self.length_units_per_meter
    }
    pub fn overlap_chain_segments_in<A: Allocator>(
        &self,
        links: &[ChainSegment2D],
        filter: FixtureQueryFilter2D,
        allocator: A,
    ) -> Result<AllocVec<PhysicsShapeHandle, A>> {
        self.overlap_world_in(
            links.iter().copied().map(WorldOverlapInput2D::ChainSegment),
            filter,
            allocator,
        )
    }
    pub fn test_overlap_chain_segments(
        &self,
        links: &[ChainSegment2D],
        filter: FixtureQueryFilter2D,
    ) -> bool {
        links.iter().any(|link| {
            let proxy = link.proxy();
            self.visit_query(filter, |_, g| self.query_overlaps(g, &proxy))
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use allocator_api2::alloc::Global;

    #[test]
    fn chain_overlap_matches_1470_native_queries_in_both_shape_orders() -> Result<()> {
        let mut w = PhysicsWorld2D::new();
        let body = w.create_default_body()?;
        let filter = FixtureQueryFilter2D::default();
        let mut counts = [0; 3];
        let mut cases = [0; 3];
        for side in [-1., 1.] {
            for ghost in [-1., 0., 1.] {
                let link = ChainSegment2D::new(
                    Vec2::new(-2. * side, ghost),
                    -Vec2::X * side,
                    Vec2::X * side,
                    Vec2::new(2. * side, ghost),
                )?;
                let edge = w.create_chain_segment(body, link, None)?;
                assert!(!w.test_overlap_shape(edge, filter)?);
                w.destroy_shape(edge)?;
                let mut check = |group: usize, p: Vec2, kind: usize| -> Result<()> {
                    let shape = match kind {
                        0 => PhysicsGeometry2D::segment(p, p + Vec2::Y)?,
                        1 => PhysicsGeometry2D::capsule(p, p + Vec2::Y, 0.25)?,
                        _ => PhysicsGeometry2D::circle(p, 0.25)?,
                    };
                    let radius = shape.radius();
                    let expected =
                        Vec2::new((p.x.abs() - 1.).max(0.), p.y).length() - radius <= 0.0005;
                    let h = w.create_default_shape(body, shape)?;
                    let one = w.overlap_chain_segments_in(&[link], filter, Global)?;
                    let two = w.overlap_chain_segments_in(&[link, link], filter, Global)?;
                    assert_eq!(one.len(), usize::from(expected), "{p:?} {kind}");
                    assert_eq!(two.len(), one.len() * 2);
                    assert!(two.iter().all(|&target| target == h));
                    assert_eq!(w.test_overlap_chain_segments(&[link], filter), expected);
                    assert_eq!(
                        w.test_overlap_chain_segments(&[link, link], filter),
                        expected
                    );
                    let edge = w.create_chain_segment(body, link, None)?;
                    assert_eq!(w.test_overlap_shape(edge, filter)?, expected);
                    assert_eq!(w.test_overlap_shape(h, filter)?, expected);
                    w.destroy_shape(edge)?;
                    w.destroy_shape(h)?;
                    cases[group] += 1;
                    counts[group] += one.len();
                    Ok(())
                };
                for x in [-1.6, -1.25, -1.2, -1., -0.5, 0., 0.5, 1., 1.2, 1.25, 1.6] {
                    for y in [-0.6, -0.26, -0.25, -0.2, 0., 0.2, 0.25, 0.26, 0.6] {
                        check(0, Vec2::new(x, y), 2)?;
                    }
                }
                for x in [0., 1., 1.000001, 1.00002] {
                    for y in [
                        0., 1e-7, 1e-6, 1e-5, 1e-4, 0.25, 0.250001, 0.25001, 0.251, 0.5, 0.50001,
                    ] {
                        for kind in 0..3 {
                            check(1, Vec2::new(x, y), kind)?;
                        }
                    }
                }
                if side == 1. && ghost == 0. {
                    for gap in [
                        0., 0.0001, 0.000125, 0.00015, 0.0002, 0.00024, 0.00025, 0.00026, 0.0003,
                        0.0004, 0.00049, 0.0004999, 0.0005, 0.0005001, 0.00051, 0.0006, 0.0007,
                        0.0008, 0.0009, 0.00099, 0.001, 0.0011, 0.00125, 0.0015, 0.002, 0.003,
                        0.005, 0.01,
                    ] {
                        for kind in 0..3 {
                            check(
                                2,
                                Vec2::new(0., gap + if kind == 0 { 0. } else { 0.25 }),
                                kind,
                            )?;
                        }
                    }
                }
            }
        }
        assert_eq!(cases, [594, 792, 84]);
        assert_eq!(counts, [174, 504, 39]);
        Ok(())
    }
}
