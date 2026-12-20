use super::*;
use crate::physics::PhysicsQuery2D;
#[derive(Clone, Copy, Default)]
pub struct CastShapePairInput2D<'a> {
    pub shape_proxy_a: ShapeDistanceProxy2D<'a>,
    pub shape_proxy_b: ShapeDistanceProxy2D<'a>,
    pub transform_a: PhysicsPose2D,
    pub transform_b: PhysicsPose2D,
    pub translation_b: Vec2,
    pub max_fraction: f32,
    pub can_encroach: bool,
}
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ShapePairCastResult2D {
    pub is_valid: bool,
    pub fraction: f32,
    pub normal: Vec2,
    pub point: Vec2,
    pub iterations: u32,
}
impl PhysicsQuery2D {
    /// Cast B relative to A, reporting world-space witnesses and iteration count even on a miss.
    pub fn cast_shapes(input: CastShapePairInput2D<'_>) -> Result<ShapePairCastResult2D> {
        let pa = input.transform_a;
        let pb = input.transform_b;
        ensure!(
            pa.position.is_finite()
                && pb.position.is_finite()
                && pa.radians.is_finite()
                && pb.radians.is_finite()
                && input.translation_b.is_finite()
                && input.max_fraction.is_finite()
                && input.max_fraction >= 0.,
            "Invalid pair cast"
        );
        let a = input.shape_proxy_a;
        let b = input.shape_proxy_b;
        if a.vertices.is_empty() || b.vertices.is_empty() {
            return Ok(Default::default());
        }
        let rotation = PhysicsRotation2D::from_radians(pa.radians);
        let inverse = rotation.inverse().components();
        let relative = inverse.rotate(PhysicsRotation2D::from_radians(pb.radians).components());
        let position = inverse.rotate(pb.position - pa.position);
        for proxy in [a, b] {
            ensure!(
                proxy.radius.is_finite()
                    && proxy.radius >= 0.
                    && proxy.vertices.iter().all(|v| v.is_finite()),
                "Invalid shape proxy"
            );
        }
        let target = PhysicsGeometry2D {
            points: a.vertices.to_vec(),
            radius: a.radius,
            legacy_edge: None,
        };
        let moving = PhysicsGeometry2D {
            points: b
                .vertices
                .iter()
                .map(|&v| position + relative.rotate(v))
                .collect(),
            radius: b.radius,
            legacy_edge: None,
        };
        let mut iterations = 0;
        let hit = target.cast_proxy_counted(
            &moving,
            inverse.rotate(input.translation_b),
            input.max_fraction,
            input.can_encroach,
            &mut iterations,
        );
        Ok(match hit {
            Some(h) => ShapePairCastResult2D {
                is_valid: true,
                normal: rotation.rotate_vector(h.normal),
                point: pa.position + rotation.rotate_vector(h.point),
                fraction: h.fraction,
                iterations,
            },
            None => ShapePairCastResult2D {
                iterations,
                ..Default::default()
            },
        })
    }
}

#[cfg(test)]
#[test]
fn pair_casts_agree_with_native_poses_and_overlap_policy() -> Result<()> {
    let shapes = [
        PhysicsGeometry2D::circle(Vec2::ZERO, 0.4)?,
        PhysicsGeometry2D::capsule(-Vec2::X, Vec2::X, 0.25)?,
        PhysicsGeometry2D::segment(-Vec2::X, Vec2::X)?,
        PhysicsGeometry2D::rectangle(Vec2::new(1., 0.4))?,
    ];
    let mut failures = Vec::new();
    let data = include_str!("unity_pair_casts.txt");
    assert_eq!(data.lines().count(), 640);
    for line in data.lines() {
        let v: Vec<f32> = line
            .split_whitespace()
            .map(|s| s.parse().unwrap())
            .collect();
        let out = PhysicsQuery2D::cast_shapes(CastShapePairInput2D {
            shape_proxy_a: (&shapes[v[0] as usize]).into(),
            shape_proxy_b: (&shapes[v[1] as usize]).into(),
            transform_a: PhysicsPose2D {
                position: Vec2::new(1., -2.),
                radians: (20. * v[5]).to_radians(),
            },
            transform_b: PhysicsPose2D {
                position: Vec2::new(1. + v[2], -2. + v[3]),
                radians: (-31. * v[5]).to_radians(),
            },
            translation_b: -2. * Vec2::Y,
            max_fraction: 1.,
            can_encroach: v[4] != 0.,
        })?;
        if out.is_valid != (v[6] != 0.)
            || (out.fraction - v[7]).abs() > 1e-4
            || !out.normal.abs_diff_eq(Vec2::new(v[8], v[9]), 1e-4)
            || !out.point.abs_diff_eq(Vec2::new(v[10], v[11]), 1e-4)
            || out.iterations != v[12] as u32
        {
            failures.push(format!("{line} => {out:?}"));
        }
    }
    assert!(
        failures.is_empty(),
        "{} mismatches {:?}",
        failures.len(),
        &failures[..failures.len().min(12)]
    );
    Ok(())
}
