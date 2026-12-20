//! Reconstruct a conforming triangulation from the final boolean boundary.
//! Internal cuts from sequential subtraction must not become permanent seams.
use super::*;
use glam::DVec2;
use std::collections::BTreeSet;

fn inside(p: DVec2, rings: &[Polygon]) -> bool {
    let mut odd = false;
    for ring in rings {
        for (u, v) in ring.iter().zip(ring.iter().cycle().skip(1)) {
            let (a, b) = (u.as_dvec2(), v.as_dvec2());
            if (a.y > p.y) != (b.y > p.y) && a.x + (p.y - a.y) * (b.x - a.x) / (b.y - a.y) > p.x {
                odd = !odd;
            }
        }
    }
    odd
}
fn crosses(a: DVec2, b: DVec2, c: DVec2, d: DVec2) -> bool {
    let orient = |x: DVec2, y: DVec2, z: DVec2| (y - x).perp_dot(z - x);
    let opposite = |x: f64, y: f64| (x < 0. && y > 0.) || (x > 0. && y < 0.);
    opposite(orient(a, b, c), orient(a, b, d)) && opposite(orient(c, d, a), orient(c, d, b))
}

pub(super) fn triangulate(pieces: &[Polygon], delaunay: bool) -> Option<Vec<Polygon>> {
    // Visibility checks are cubic. Large or numerically ambiguous graphs
    // retain the original convex cover.
    if pieces.len() < 2 || pieces.iter().map(Vec::len).sum::<usize>() > 512 {
        return None;
    }
    let mut rings = Vec::new();
    PhysicsComposer2D::boundary_loops(pieces, false, |r| rings.push(r.to_vec())).ok()?;
    let count: usize = rings.iter().map(Vec::len).sum();
    if !(3..=128).contains(&count) {
        return None;
    }
    let mut points = Vec::with_capacity(count);
    let mut edges = BTreeSet::new();
    let mut holes = false;
    let key = |i: usize, j: usize| (i.min(j), i.max(j));
    for r in &rings {
        let first = points.len();
        let mut signed = 0.;
        for (i, p) in r.iter().enumerate() {
            let v = p.as_dvec2();
            if points.contains(&v) {
                return None;
            }
            points.push(v);
            signed += v.perp_dot(r[(i + 1) % r.len()].as_dvec2());
            edges.insert(key(first + i, first + (i + 1) % r.len()));
        }
        holes |= signed < 0.;
    }
    if !holes && !delaunay {
        return None;
    }
    let mut candidates = Vec::new();
    for i in 0..count {
        for j in i + 1..count {
            if !edges.contains(&(i, j)) {
                candidates.push((points[i].distance_squared(points[j]), i, j));
            }
        }
    }
    candidates.sort_by(|x, y| x.0.total_cmp(&y.0));
    for (_, i, j) in candidates {
        let (a, b) = (points[i], points[j]);
        if points
            .iter()
            .any(|&p| (b - a).perp_dot(p - a) == 0. && (p - a).dot(p - b) < 0.)
        {
            continue;
        }
        if edges
            .iter()
            .any(|&(k, l)| crosses(a, b, points[k], points[l]))
        {
            continue;
        }
        if inside((a + b) * 0.5, &rings) {
            edges.insert((i, j));
        }
    }
    let mut neighbours = vec![Vec::new(); count];
    for &(i, j) in &edges {
        neighbours[i].push(j);
        neighbours[j].push(i);
    }
    let mut triangles = Vec::new();
    for (i, adjacent) in neighbours.iter_mut().enumerate() {
        let a = points[i];
        let angle = |k: usize| {
            let v = points[k] - a;
            v.y.atan2(v.x)
        };
        adjacent.sort_by(|&j, &k| angle(j).total_cmp(&angle(k)));
        for (&j, &k) in adjacent.iter().zip(adjacent.iter().cycle().skip(1)) {
            if i >= j || i >= k || !edges.contains(&key(j, k)) {
                continue;
            }
            let (b, c) = (points[j], points[k]);
            if (b - a).perp_dot(c - a) > 0. && inside((a + b + c) / 3., &rings) {
                triangles.push([a.as_vec2(), b.as_vec2(), c.as_vec2()]);
            }
        }
    }
    let total: f64 = pieces.iter().map(|p| area(p)).sum();
    let actual: f64 = triangles.iter().map(|p| area(p)).sum();
    if (total - actual).abs() > 1e-8 * total || triangles.is_empty() {
        return None;
    }
    if delaunay {
        crate::polygon::refine_delaunay(&mut triangles);
    }
    Some(triangles.into_iter().map(Vec::from).collect())
}
#[test]
fn boolean_layers_keep_holes_islands_and_native_areas() -> Result<()> {
    use ComposeOperation::*;
    let rect = |x: i32, y: i32, w: i32, h: i32| {
        vec![(x, y), (x + w, y), (x + w, y + h), (x, y + h)]
            .into_iter()
            .map(|(x, y)| Vec2::new(x as f32, y as f32))
            .collect::<Vec<_>>()
    };
    let cuts = [
        rect(2, 2, 4, 4),
        rect(1, 1, 1, 5),
        rect(-2, 3, 12, 2),
        rect(4, 4, 8, 8),
        rect(3, 3, 2, 6),
        rect(8, 3, 4, 2),
        rect(8, 8, 4, 4),
        rect(2, 2, 4, 4),
        rect(1, 1, 2, 2),
        vec![
            Vec2::new(4., 1.),
            Vec2::new(7., 4.),
            Vec2::new(4., 7.),
            Vec2::new(1., 4.),
        ],
    ];
    let mut matched = [0; 2];
    let mut count = 0;
    for line in include_str!("unity_boolean_loops.txt").lines() {
        let mut fields = line.split(" / ");
        let mut head = fields.next().unwrap().split_whitespace();
        let raw = head.next() == Some("HUL");
        let index = head.next().unwrap().parse::<usize>()?;
        let op = match head.next().unwrap() {
            "OR" => Union,
            "AND" => Intersect,
            "NOT" => Subtract,
            "XOR" => Xor,
            _ => panic!(),
        };
        let mut composer = PhysicsComposer2D::default();
        composer.use_delaunay = head.next() == Some("True");
        composer.add_contour_layer(Union, &rect(0, 0, 8, 8))?;
        composer.add_contour_layer(op, &cuts[index])?;
        if index == 7 {
            composer.add_contour_layer(Union, &rect(3, 3, 2, 2))?;
        }
        if index == 8 {
            composer.add_contour_layer(op, &rect(4, 4, 3, 3))?;
        }
        let alloc = allocator_api2::alloc::Global;
        let pieces: Vec<Polygon> = if raw {
            composer
                .convex_hulls_in(16, Vec2::ONE, alloc)?
                .iter()
                .map(|p| p.as_slice().to_vec())
                .collect()
        } else {
            composer
                .polygon_geometry_in(16, Vec2::ONE, 0., alloc)?
                .iter()
                .map(|p| p.vertices().to_vec())
                .collect()
        };
        let expected: Vec<Polygon> = fields
            .map(|s| {
                s.split_whitespace()
                    .map(|word| {
                        let (x, y) = word.split_once(',').unwrap();
                        Vec2::new(x.parse().unwrap(), y.parse().unwrap())
                    })
                    .collect()
            })
            .collect();
        let sum = |ps: &[Polygon]| ps.iter().map(|v| area(v)).sum::<f64>();
        assert!(
            (sum(&pieces) - sum(&expected)).abs() < 1e-5,
            "{line}: {pieces:?}"
        );
        for x in 0..15 {
            for y in 0..15 {
                let p = DVec2::new(x as f64 - 1.752, y as f64 - 1.315);
                assert_eq!(inside(p, &pieces), inside(p, &expected), "{line} at {p}");
            }
        }
        let same = pieces.len() == expected.len()
            && expected.iter().all(|e| {
                pieces.iter().any(|p| {
                    p.len() == e.len()
                        && (0..p.len())
                            .any(|start| p.iter().cycle().skip(start).take(p.len()).eq(e.iter()))
                })
            });
        if same {
            matched[raw as usize] += 1;
        } else {
            println!("loop split differs {line}: {pieces:?}");
        }
        count += 1;
    }
    println!("boolean matches {matched:?}");
    assert_eq!(count, 160);
    assert!(matched.iter().all(|n| *n >= 71));
    Ok(())
}
