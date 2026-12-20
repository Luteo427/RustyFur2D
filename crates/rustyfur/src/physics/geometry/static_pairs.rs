use super::*;
use crate::physics::PhysicsQuery2D;
#[derive(Clone, Copy, PartialEq, Debug)]
enum Core {
    Segment,
    Capsule,
    Polygon,
    Circle,
}
fn core(g: &PhysicsGeometry2D) -> Core {
    match g.points.len() {
        1 => Core::Circle,
        2 if g.radius == 0. => Core::Segment,
        2 => Core::Capsule,
        _ => Core::Polygon,
    }
}
macro_rules! pair_query {
    ($name:ident,$a:ident,$b:ident) => {
        pub fn $name(
            a: &PhysicsGeometry2D,
            pa: PhysicsPose2D,
            b: &PhysicsGeometry2D,
            pb: PhysicsPose2D,
        ) -> Result<GeometryManifold2D> {
            ensure!(
                core(a) == Core::$a && core(b) == Core::$b,
                "Expected {} and {}",
                stringify!($a),
                stringify!($b)
            );
            // CapsuleGeometry.Intersect presents B as the reference for two capsules.
            // PhysicsQuery instead keeps the incoming order for this pair.
            if Core::$a == Core::Capsule && Core::$b == Core::Capsule {
                b.intersect_at(pb, a, pa)
            } else {
                a.intersect_at(pa, b, pb)
            }
        }
    };
}
impl PhysicsQuery2D {
    pair_query!(segment_and_polygon, Segment, Polygon);
    pair_query!(segment_and_capsule, Segment, Capsule);
    pair_query!(polygon_and_capsule, Polygon, Capsule);
    pair_query!(polygon_and_polygon, Polygon, Polygon);
    pair_query!(capsule_and_capsule, Capsule, Capsule);
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn static_queries_keep_their_first_anchor() -> Result<()> {
        let shapes = [
            PhysicsGeometry2D::segment(-Vec2::X, Vec2::X)?,
            PhysicsGeometry2D::capsule(-Vec2::X, Vec2::X, 0.25)?,
            PhysicsGeometry2D::rectangle(Vec2::new(1., 0.3))?,
        ];
        let mut counts = [0; 5];
        for line in include_str!("unity_intersections.txt").lines() {
            let v: Vec<f32> = line
                .split_whitespace()
                .map(|n| n.parse().unwrap())
                .collect();
            let k = v[1] as usize;
            let a = &shapes[k / 3];
            let b = &shapes[k % 3];
            let p = PhysicsPose2D {
                position: Vec2::new(1., -2.),
                radians: v[4],
            };
            let q = PhysicsPose2D {
                position: Vec2::new(v[2], v[3]),
                radians: v[5],
            };
            let (i, m) = match k {
                1 => (0, PhysicsQuery2D::segment_and_capsule(a, p, b, q)?),
                2 => (1, PhysicsQuery2D::segment_and_polygon(a, p, b, q)?),
                4 => (2, PhysicsQuery2D::capsule_and_capsule(b, q, a, p)?),
                7 => (3, PhysicsQuery2D::polygon_and_capsule(a, p, b, q)?),
                8 => (4, PhysicsQuery2D::polygon_and_polygon(a, p, b, q)?),
                _ => continue,
            };
            counts[i] += 1;
            assert_eq!(m.point_count, v[6] as usize);
            assert!(m.normal.abs_diff_eq(Vec2::new(v[7], v[8]), 1e-4));
            for (j, h) in m.points[..m.point_count].iter().enumerate() {
                let at = 9 + j * 8;
                assert_eq!(h.id, v[at + 7] as u16);
                assert!(
                    h.anchor_a
                        .abs_diff_eq(Vec2::new(v[at + 2], v[at + 3]), 1e-4)
                );
                assert!(
                    h.anchor_b
                        .abs_diff_eq(Vec2::new(v[at + 4], v[at + 5]), 1e-4)
                );
            }
        }
        assert_eq!(counts, [240; 5]);
        Ok(())
    }
}

use crate::physics::chain_segment::ChainSegment2D;
impl ChainSegment2D {
    pub fn intersect_at(
        self,
        pa: PhysicsPose2D,
        y: &PhysicsGeometry2D,
        pb: PhysicsPose2D,
    ) -> Result<GeometryManifold2D> {
        ensure!(
            pa.position.is_finite()
                && pb.position.is_finite()
                && pa.radians.is_finite()
                && pb.radians.is_finite(),
            "Invalid pose"
        );
        match core(y) {
            Core::Circle => return self.intersect_circle(pa, y, pb),
            Core::Segment => return Ok(Default::default()),
            _ => {}
        }
        let [before, start, end, after] = *self.vertices();
        let x = PhysicsGeometry2D::segment(start, end)?;
        let relative = pb.position - pa.position;
        let a = x
            .transformed(PhysicsPose2D {
                position: Vec2::ZERO,
                ..pa
            })
            .convex();
        let b = y
            .transformed(PhysicsPose2D {
                position: relative,
                ..pb
            })
            .convex();
        let mut m = GeometryManifold2D::chain_faces(
            [&a, &b],
            [Vec2::ZERO, relative],
            [pa.vector(before), pa.vector(after)],
        );
        for point in &mut m.points[..m.point_count] {
            point.point += pa.position;
        }
        Ok(m)
    }
}
impl PhysicsQuery2D {
    pub fn chain_segment_and_capsule(
        a: ChainSegment2D,
        pa: PhysicsPose2D,
        b: &PhysicsGeometry2D,
        pb: PhysicsPose2D,
    ) -> Result<GeometryManifold2D> {
        ensure!(core(b) == Core::Capsule, "Expected capsule");
        a.intersect_at(pa, b, pb)
    }
    pub fn chain_segment_and_polygon(
        a: ChainSegment2D,
        pa: PhysicsPose2D,
        b: &PhysicsGeometry2D,
        pb: PhysicsPose2D,
    ) -> Result<GeometryManifold2D> {
        ensure!(core(b) == Core::Polygon, "Expected polygon");
        a.intersect_at(pa, b, pb)
    }
}
