use glam::Vec2;

/// Sweep a convex CCW loop from one extreme to the opposite one. Adjacent
/// pieces share their cut, so the union keeps the exact input boundary.
pub(crate) fn split_convex(mut contour: Vec<Vec2>) -> Vec<Vec<Vec2>> {
    if contour.len() <= 8 {
        return vec![contour];
    }
    let mut min = contour[0];
    let mut max = min;
    for &p in &contour {
        min = min.min(p);
        max = max.max(p);
    }
    let extent = max - min;
    let axis = usize::from(extent.y > extent.x);
    let extreme = (0..contour.len())
        .max_by(|&a, &b| contour[a][axis].total_cmp(&contour[b][axis]))
        .unwrap();
    contour.rotate_left(extreme);
    let n = contour.len();
    contour.push(contour[0]);
    let mut parts = Vec::with_capacity((n - 2).div_ceil(6));
    let (mut left, mut right) = (0, n);
    while right - left > 1 {
        let start = left;
        let end = right;
        let first = parts.is_empty();
        for _ in 0..if first { 7 } else { 6 } {
            if right - left == 1 {
                break;
            }
            if contour[left + 1][axis] >= contour[right - 1][axis] {
                left += 1;
            } else {
                right -= 1;
            }
        }
        let mut piece = Vec::with_capacity(8);
        piece.extend_from_slice(&contour[start..=left]);
        piece.extend_from_slice(&contour[right..end + usize::from(!first)]);
        parts.push(piece);
    }
    parts
}

/// Merge along shared diagonals only. Reject a join at the first reflex
/// corner so no triangle can bridge a notch or fill a hole.
pub(crate) fn merge_fixtures(triangles: Vec<[Vec2; 3]>) -> Vec<Vec<Vec2>> {
    let mut parts: Vec<Vec<Vec2>> = triangles.into_iter().map(Vec::from).collect();
    for i in 0..parts.len() {
        loop {
            let Some((j, joined)) =
                (i + 1..parts.len()).find_map(|j| join(&parts[i], &parts[j]).map(|v| (j, v)))
            else {
                break;
            };
            parts[i] = joined;
            parts[j].clear();
        }
    }
    parts.retain(|p| !p.is_empty());
    for part in &mut parts {
        let first = (0..part.len())
            .max_by(|&a, &b| {
                part[a]
                    .x
                    .total_cmp(&part[b].x)
                    .then(part[b].y.total_cmp(&part[a].y))
            })
            .unwrap();
        part.rotate_left(first);
    }

    parts
}
fn join(a: &[Vec2], b: &[Vec2]) -> Option<Vec<Vec2>> {
    if a.is_empty() || b.is_empty() {
        return None;
    }
    for (i, (start, end)) in super::sides(a).enumerate() {
        let Some(j) = super::sides(b).position(|(p, q)| p == end && q == start) else {
            continue;
        };
        let mut v: Vec<_> = (1..a.len())
            .map(|k| a[(i + k) % a.len()])
            .chain((1..b.len()).map(|k| b[(j + k) % b.len()]))
            .collect();
        super::remove_collinear(&mut v)?;
        if v.len() > 8
            || (0..v.len()).any(|k| {
                let [x, y, z] = super::corner(&v, k);
                super::turn(x, y, z) <= 0.
            })
        {
            return None;
        }
        return Some(v);
    }
    None
}

// The sweep uses f64 internally. Restore a shared seam when the authored
// f32 orientation made a corner exactly straight. Keep the surviving face's
// index and avoid collapsing genuine notches through cancellation at large offsets.
fn repair_seam(a: &[Vec2], b: &[Vec2]) -> Option<Vec<Vec2>> {
    if a.len() + b.len() > 10 {
        return None;
    }
    for (i, (start, end)) in super::sides(a).enumerate() {
        let Some(j) = super::sides(b).position(|(p, q)| p == end && q == start) else {
            continue;
        };
        let mut v: Vec<_> = (1..a.len())
            .map(|k| a[(i + k) % a.len()])
            .chain((1..b.len()).map(|k| b[(j + k) % b.len()]))
            .collect();
        let k = (0..v.len()).find(|&k| {
            let [p, q, r] = super::corner(&v, k);
            let area = p.x * (q.y - r.y) + q.x * (r.y - p.y) + r.x * (p.y - q.y);
            (q == *start || q == *end)
                && area == 0.
                && super::turn(p, q, r) != 0.
                && super::turn(p, q, r).abs()
                    <= f32::EPSILON as f64 * p.distance(q) as f64 * p.distance(r) as f64
        })?;
        v.remove(k);
        let mut sign = 0.;
        for k in 0..v.len() {
            let [a, b, c] = super::corner(&v, k);
            let t = super::turn(a, b, c);
            if t * sign < 0. {
                return None;
            }
            if t != 0. {
                sign = t;
            }
        }
        return Some(v);
    }
    None
}
pub(crate) fn tess_parts(contour: &[Vec2], delaunay: bool) -> Vec<Vec<Vec2>> {
    use tess2_rust::*;
    if contour.len() < 3 {
        return vec![];
    }
    let mut t = Tessellator::new();
    t.set_option(TessOption::ConstrainedDelaunayTriangulation, delaunay);

    t.add_contour(
        2,
        &contour
            .iter()
            .flat_map(|p| [p.x as f64, p.y as f64])
            .collect::<Vec<_>>(),
    );
    if !t.tessellate(WindingRule::Odd, ElementType::Polygons, 8, 2, None) {
        return vec![];
    }
    let v = t.vertices();
    t.elements()
        .chunks_exact(8)
        .map(|indices| {
            indices
                .iter()
                .take_while(|&&i| i != u32::MAX)
                .map(|&i| {
                    let j = 2 * i as usize;
                    Vec2::new(v[j] as f32, v[j + 1] as f32)
                })
                .collect()
        })
        .collect()
}

/// Feed the original winding to the sweep. Reversing it before tessellation
/// changes the face list, hence the shape indices returned by ranged queries.
pub(crate) fn ordered_fixtures(points: &[Vec2]) -> Option<Vec<Vec<Vec2>>> {
    let triangles = match super::collider_parts(points)? {
        super::ConvexParts::Contour(p) => return Some(split_convex(p)),
        super::ConvexParts::Triangles(ts) => ts,
    };
    let mut faces = tess_parts(points, false);
    if faces.len() <= crate::components::COLLIDER_POINT_LIMIT {
        for i in 0..faces.len() {
            for j in i + 1..faces.len() {
                if let Some(joined) = repair_seam(&faces[i], &faces[j]) {
                    faces[i].clear();
                    faces[j] = joined;
                    break;
                }
            }
        }
        faces.retain(|p| !p.is_empty());
    }
    let valid = !faces.is_empty()
        && faces.iter_mut().all(|face| {
            if face.len() < 3 || super::remove_collinear(face).is_none() {
                return false;
            }
            if super::turn(face[0], face[1], face[2]) < 0. {
                face.reverse();
            }
            if !(0..face.len()).all(|i| {
                let [a, b, c] = super::corner(face, i);
                super::turn(a, b, c) > 0.
            }) {
                return false;
            }
            let first = (0..face.len())
                .max_by(|&a, &b| {
                    face[a]
                        .x
                        .total_cmp(&face[b].x)
                        .then(face[b].y.total_cmp(&face[a].y))
                })
                .unwrap();
            face.rotate_left(first);
            true
        });
    if valid {
        return Some(faces);
    }
    Some(merge_fixtures(triangles))
}

#[test]
fn concave_contours_keep_native_fixture_vertices() {
    for line in include_str!("../physics/testdata/unity_concave_shapes.txt").lines() {
        let mut paths = line.split(" / ").map(|part| {
            part.split_whitespace()
                .map(|point| {
                    let (x, y) = point.split_once(',').unwrap();
                    Vec2::new(x.parse().unwrap(), y.parse().unwrap())
                })
                .collect::<Vec<_>>()
        });
        let points = paths.next().unwrap();
        let Some(super::ConvexParts::Triangles(triangles)) = super::collider_parts(&points) else {
            panic!("{line}");
        };
        let mut actual = merge_fixtures(triangles);
        for expected in paths {
            let index = actual
                .iter()
                .position(|v| v == &expected)
                .unwrap_or_else(|| panic!("{line}: {actual:?}"));
            actual.swap_remove(index);
        }
        assert!(actual.is_empty());
    }
}

#[test]
fn convex_parts_preserve_winding_area_and_shared_edges() {
    use crate::components::PolygonCollider2D;
    let area = |p: &[Vec2]| {
        p.iter()
            .zip(p.iter().cycle().skip(1))
            .map(|(a, b)| a.as_dvec2().perp_dot(b.as_dvec2()))
            .sum::<f64>()
    };
    for n in (3..=72).chain([128, 512, 4096]) {
        for scale in [Vec2::ONE, Vec2::new(2., 3.), Vec2::new(3., 1.)] {
            let mut collider = PolygonCollider2D::default();
            collider.create_scaled_primitive(n, scale).unwrap();
            let parts = collider.convex_paths().unwrap();
            assert!(parts
                .iter()
                .all(|p| (3..=8).contains(&p.len()) && area(p) > 0.));
            assert_eq!(
                parts.iter().map(|p| p.len() - 2).sum::<usize>(),
                n as usize - 2
            );
            let sum = parts.iter().map(|p| area(p)).sum::<f64>();
            assert!((sum - area(&collider.points)).abs() < 1e-8, "{n} {scale:?}");
            for pair in parts.windows(2) {
                let b = &pair[1];
                assert!(pair[0].windows(2).any(|e| e == [b[0], *b.last().unwrap()]));
            }
        }
    }
}

#[test]
fn authored_paths_match_all_three_primitive_overloads() -> anyhow::Result<()> {
    use crate::components::PolygonCollider2D;
    for row in include_str!("unity_primitives.tsv").lines() {
        let mut values = row.split_whitespace();
        let mode = values.next().unwrap();
        let sides = values.next().unwrap().parse::<i32>()?;
        let mut collider = PolygonCollider2D {
            extra_paths: vec![vec![Vec2::ZERO; 3]],
            ..Default::default()
        };
        match mode {
            "0" => collider.create_primitive(sides)?,
            "1" => collider.create_scaled_primitive(sides, Vec2::new(2., 3.))?,
            "2" => collider.create_primitive_at(sides, Vec2::new(3., 1.), Vec2::new(0.1, 0.2))?,
            _ => unreachable!(),
        }
        assert_eq!(collider.path_count(), 1);
        assert_eq!(collider.points.len(), sides as usize);
        for &point in &collider.points {
            let expected = Vec2::new(
                values.next().unwrap().parse()?,
                values.next().unwrap().parse()?,
            );
            assert!(
                point.abs_diff_eq(expected, 0.00001),
                "{mode} {sides} {point:?} {expected:?}"
            );
        }
        assert!(values.next().is_none());
    }
    Ok(())
}
