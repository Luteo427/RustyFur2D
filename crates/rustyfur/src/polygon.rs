mod fixtures;
pub(crate) use fixtures::{split_convex,merge_fixtures,ordered_fixtures,tess_parts};
use glam::Vec2;

pub(crate) enum ConvexParts {
    Contour(Vec<Vec2>),
    Triangles(Vec<[Vec2; 3]>),
}

/// Split an ordered, simple contour into convex pieces for the collision solver.
pub(crate) fn decompose(points: &[Vec2]) -> Option<ConvexParts> {
    split_path(points, false)
}

pub(crate) fn collider_parts(points: &[Vec2]) -> Option<ConvexParts> {
    split_path(points, true)
}

fn split_path(points: &[Vec2], fixtures: bool) -> Option<ConvexParts> {
    if points.len() < 3 || points.iter().any(|point| !point.is_finite()) {
        return None;
    }
    if points.len() > crate::components::COLLIDER_POINT_LIMIT {
        if let Some(counterclockwise) = convex_winding(points) {
            let mut contour = points.to_vec();
            if !counterclockwise { contour.reverse(); }
            return Some(ConvexParts::Contour(contour));
        }
    }
    for (i, (&a, &b)) in sides(points).enumerate() {
        if a.distance_squared(b) <= 1e-8 {
            return None;
        }
        for (j, (&c, &d)) in sides(points).enumerate().skip(i + 2) {
            if !(i == 0 && j == points.len() - 1) && intersect(a, b, c, d) {
                return None;
            }
        }
    }

    let mut contour = points.to_vec();
    remove_collinear(&mut contour)?;
    let area: f64 = contour[1..]
        .windows(2)
        .map(|pair| turn(contour[0], pair[0], pair[1]))
        .sum();
    if area.abs() <= EPSILON {
        return None;
    }
    if area < 0.0 {
        contour.reverse();
    }
    let is_convex = (0..contour.len()).all(|i| {
        let [a, b, c] = corner(&contour, i);
        turn(a, b, c) >= 0.0
    });
    if is_convex {
        return Some(ConvexParts::Contour(contour));
    }

    let mut triangles = Vec::with_capacity(contour.len() - 2);
    while contour.len() > 3 {
        let i = if fixtures && contour.len() <= crate::components::COLLIDER_POINT_LIMIT {
            // Prefer small tips before cutting across the broad interior.
            // Break equal-area ties from the end of the authored path.
            let size = |i| {
                let [a,b,c] = corner(&contour, i);
                turn(a,b,c)
            };
            (0..contour.len()).filter(|&i| is_ear(&contour, i))
                .min_by(|&a,&b| size(a).total_cmp(&size(b)).then_with(|| {
                    if area < 0. { a.cmp(&b) } else { b.cmp(&a) }
                }))?
        } else {
            (0..contour.len()).find(|&i| is_ear(&contour, i))?
        };
        triangles.push(corner(&contour, i));
        contour.remove(i);
        remove_collinear(&mut contour)?;
    }
    triangles.push(contour.try_into().ok()?);
    Some(ConvexParts::Triangles(triangles))
}

/// A convex boundary turns consistently and its edge direction makes one revolution.
fn convex_winding(points: &[Vec2]) -> Option<bool> {
    let mut sign = 0;
    let mut up = 0;
    let mut down = 0;
    for i in 0..points.len() {
        let [a, b, c] = corner(points, i);
        let incoming = b.as_dvec2() - a.as_dvec2();
        let outgoing = c.as_dvec2() - b.as_dvec2();
        if incoming.length_squared() <= 1e-8 { return None; }
        let cross = incoming.perp_dot(outgoing);
        if cross == 0. {
            if incoming.dot(outgoing) <= 0. { return None; }
        } else {
            let direction = if cross > 0. { 1 } else { -1 };
            if sign != 0 && direction != sign { return None; }
            sign = direction;
        }
        up += usize::from(incoming.y <= 0. && outgoing.y > 0.);
        down += usize::from(incoming.y >= 0. && outgoing.y < 0.);
    }
    (sign != 0 && up == 1 && down == 1).then_some(sign > 0)
}

const EPSILON: f64 = 1e-8;

/// Lawson flips on interior edges of a counterclockwise triangulation. Boundary
/// edges are visited once and cannot be flipped. Cocircular ties keep their diagonal.
pub(crate) fn refine_delaunay(triangles: &mut [[Vec2; 3]]) {
    use std::collections::HashMap;
    fn key(p: Vec2) -> [u32; 2] {
        p.to_array().map(|x| if x == 0. { 0 } else { x.to_bits() })
    }
    loop {
        let mut edges = HashMap::new();
        let mut replacement = None;
        'scan: for (i, triangle) in triangles.iter().enumerate() {
            for k in 0..3 {
                let [a, b, c] = [triangle[k], triangle[(k + 1) % 3], triangle[(k + 2) % 3]];
                if let Some(&(j, d)) = edges.get(&(key(b), key(a))) {
                    if turn(c, d, b) <= 0. || turn(d, c, a) <= 0. {
                        continue;
                    }
                    let [u, v, w] = [a, b, c].map(|p| p.as_dvec2() - d.as_dvec2());
                    let terms = [
                        u.length_squared() * v.perp_dot(w),
                        v.length_squared() * w.perp_dot(u),
                        w.length_squared() * u.perp_dot(v),
                    ];
                    let tolerance = 16. * f64::EPSILON * terms.iter().map(|t| t.abs()).sum::<f64>();
                    if terms.iter().sum::<f64>() > tolerance {
                        replacement = Some((i, j, [c, d, b], [d, c, a]));
                        break 'scan;
                    }
                } else {
                    edges.insert((key(a), key(b)), (i, c));
                }
            }
        }
        let Some((i, j, a, b)) = replacement else {
            break;
        };
        triangles[i] = a;
        triangles[j] = b;
    }
}

fn sides(points: &[Vec2]) -> impl Iterator<Item = (&Vec2, &Vec2)> {
    points.iter().zip(points.iter().cycle().skip(1))
}

fn turn(a: Vec2, b: Vec2, c: Vec2) -> f64 {
    let a = a.as_dvec2();
    (b.as_dvec2() - a).perp_dot(c.as_dvec2() - a)
}

fn intersect(a: Vec2, b: Vec2, c: Vec2, d: Vec2) -> bool {
    let ab_c = turn(a, b, c);
    let ab_d = turn(a, b, d);
    let cd_a = turn(c, d, a);
    let cd_b = turn(c, d, b);
    let opposite = |x: f64, y: f64| (x > EPSILON && y < -EPSILON) || (y > EPSILON && x < -EPSILON);
    let on_segment = |p: Vec2, low: Vec2, high: Vec2, cross: f64| {
        cross.abs() <= EPSILON && p.cmpge(low.min(high)).all() && p.cmple(low.max(high)).all()
    };
    (opposite(ab_c, ab_d) && opposite(cd_a, cd_b))
        || on_segment(c, a, b, ab_c)
        || on_segment(d, a, b, ab_d)
        || on_segment(a, c, d, cd_a)
        || on_segment(b, c, d, cd_b)
}

fn corner(contour: &[Vec2], i: usize) -> [Vec2; 3] {
    let len = contour.len();
    [
        contour[(i + len - 1) % len],
        contour[i],
        contour[(i + 1) % len],
    ]
}

fn remove_collinear(contour: &mut Vec<Vec2>) -> Option<()> {
    let mut i = 0;
    while i < contour.len() && contour.len() > 3 {
        let [a, b, c] = corner(contour, i);
        if turn(a, b, c).abs() <= EPSILON {
            if (b - a).dot(c - b) <= 0.0 {
                return None;
            }
            contour.remove(i);
            i = i.saturating_sub(1);
        } else {
            i += 1;
        }
    }
    Some(())
}

fn is_ear(contour: &[Vec2], i: usize) -> bool {
    let [a, b, c] = corner(contour, i);
    turn(a, b, c) > EPSILON
        && !contour.iter().any(|&p| {
            p != a
                && p != b
                && p != c
                && turn(a, b, p) >= -EPSILON
                && turn(b, c, p) >= -EPSILON
                && turn(c, a, p) >= -EPSILON
        })
}
