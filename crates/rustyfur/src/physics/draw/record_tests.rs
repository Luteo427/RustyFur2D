use super::{elements::DrawElementBuffers2D, *};
use crate::physics::{
    geometry::{GeometryCastHit2D, GeometryRayResult2D},
    world::{PhysicsWorld2D, queries::WorldCastHit2D},
};
use anyhow::Result;
#[test]
fn query_records_match_geometry_and_world_cast_probes() -> Result<()> {
    let mut w = PhysicsWorld2D::new();
    let body = w.create_body(Default::default(), Default::default())?;
    let shape = w.create_shape(body, PhysicsGeometry2D::circle(Vec2::ZERO, 1.)?, 1.)?;
    let world = WorldCastHit2D {
        shape,
        point: Vec2::Y,
        normal: Vec2::Y,
        fraction: 0.375,
    };
    let hit = GeometryRayResult2D {
        hit: Some(GeometryCastHit2D {
            point: -Vec2::X,
            normal: -Vec2::X,
            fraction: 0.375,
        }),
        iterations: 1,
    };
    let overlap = GeometryRayResult2D {
        hit: Some(GeometryCastHit2D {
            point: Vec2::ZERO,
            normal: Vec2::ZERO,
            fraction: 0.,
        }),
        iterations: 1,
    };
    for scale in [0.5, 1., 2.] {
        let sizes = QueryDrawScale2D {
            point: scale,
            normal: scale * 0.02,
        };
        for point in [true, false] {
            for normal in [true, false] {
                let mut out = DrawElementBuffers2D::default();
                out.draw_query_results(&[Some(world), None], 3., [1.; 4], sizes, point, normal)?;
                out.draw_query_results(
                    &[hit, overlap, Default::default()],
                    3.,
                    [1.; 4],
                    sizes,
                    point,
                    normal,
                )?;
                if point {
                    assert_eq!(out.points.len(), 3);
                    assert_eq!(out.lines.len(), 2);
                    for (i, p) in [Vec2::Y, -Vec2::X].into_iter().enumerate() {
                        assert_eq!(out.points[i].radius, 4. * scale);
                        assert_eq!(out.points[i].position, p.to_array());
                        assert_eq!(out.lines[i].depth, 3.);
                        assert!((out.lines[i].length - sizes.normal).abs() < 1e-6);
                        assert!(
                            Vec2::from_array(out.lines[i].transform.position)
                                .abs_diff_eq(p * (1. + sizes.normal * 0.5), 1e-6)
                        );
                    }
                } else {
                    assert!(out.points.is_empty() && out.lines.is_empty());
                }
            }
        }
    }
    Ok(())
}

#[test]
fn proxy_records_and_rounded_boxes_preserve_local_geometry() -> Result<()> {
    let mut out = DrawElementBuffers2D::default();
    let pose = PhysicsPose2D::at(Vec2::new(3., 5.));
    let fill = DrawFillOptions2D {
        outline: true,
        ..Default::default()
    };
    out.draw_shape_proxies(
        &[
            PhysicsGeometry2D::point(Vec2::new(1., 2.))?,
            PhysicsGeometry2D::circle(Vec2::ZERO, 1.)?,
            PhysicsGeometry2D::segment(Vec2::ZERO, Vec2::Y)?,
            PhysicsGeometry2D::capsule(Vec2::ZERO, Vec2::Y, 0.4)?,
        ],
        pose,
        0.,
        [1.; 4],
        fill,
    )?;
    assert_eq!(out.circles[0].transform.position, [4., 7.]);
    assert_eq!(out.circles[0].radius, 0.);
    assert_eq!(out.circles[1].fill, 2);
    assert_eq!(out.capsules[0].transform.position, [3., 5.5]);
    assert_eq!(out.lines[0].transform.position, [3., 5.5]);
    for r in [0., 0.3, 1.2] {
        out.draw_box(pose, Vec2::new(4., 2.), r, 0., [1.; 4], fill)?;
        let poly = out.polygons.last().unwrap();
        assert_eq!(poly.radius, r);
        assert_eq!(
            &poly.vertices[..4],
            &[[-2., -1.], [2., -1.], [2., 1.], [-2., 1.]]
        );
    }
    let mut d = PhysicsDraw2D::default();
    d.append_elements(&out, 32, 0.03)?;
    assert!(
        d.lines()
            .last()
            .unwrap()
            .points
            .iter()
            .any(|p| p.abs_diff_eq(Vec2::new(6.2, 6.), 1e-5))
    );
    let n = d.lines().len();
    out.polygons[0].count = 9;
    assert!(d.append_elements(&out, 32, 0.03).is_err());
    assert_eq!(d.lines().len(), n);
    Ok(())
}
