use super::*;
use crate::physics::geometry::{PhysicsPose2D, ShapeDistanceProxy2D};

fn margin(s: &ConvexShape) -> f32 {
    let (vertices, radius) = s.core();
    if vertices.len() >= 3 || s.legacy_edge.is_some() || (vertices.len() == 2 && radius == 0.) {
        radius + 0.01
    } else {
        radius
    }
}

/// The public legacy normal follows point A minus point B, including when
/// the witnesses have crossed. The signed distance retains the overlap sign.
pub(super) fn measure(a: &ConvexShape, b: &ConvexShape) -> Option<ColliderDistance2D> {
    let (left, ra) = a.core();
    let (right, rb) = b.core();
    let ar = margin(a);
    let br = margin(b);
    let mut hull_a = left.to_vec();
    let mut hull_b = right.to_vec();
    for hull in [&mut hull_a, &mut hull_b] {
        // Negative scene scale reverses winding. Face clipping expects CCW.
        if hull.len() >= 3 && (hull[1] - hull[0]).perp_dot(hull[2] - hull[0]) < 0. {
            hull.reverse();
        }
        if hull.len() >= 3 {
            let first = first_vertex(hull);
            hull.rotate_left(first);
        }
    }
    let (left, right) = (hull_a.as_slice(), hull_b.as_slice());
    let result = ShapeDistanceProxy2D {
        vertices: &hull_a,
        radius: ar,
    }
    .distance_at(
        PhysicsPose2D::default(),
        ShapeDistanceProxy2D {
            vertices: &hull_b,
            radius: br,
        },
        PhysicsPose2D::default(),
        false,
    )
    .ok()?;
    if result.distance > ar + br {
        let n = (result.point_b - result.point_a).normalize_or_zero();
        return Some(ColliderDistance2D {
            distance: result.distance - (ar + br),
            normal: -n,
            point_a: result.point_a + n * ar,
            point_b: result.point_b - n * br,
        });
    }
    if left.len() == 2 && right.len() == 2 && ra == 0. && rb == 0. {
        let axis = (result.point_b - result.point_a).normalize_or_zero();
        return Some(ColliderDistance2D {
            distance: result.distance - ar - br,
            normal: -axis,
            point_a: result.point_a + axis * ar,
            point_b: result.point_b - axis * br,
        });
    }
    if left.len() == 2 && right.len() == 2 && ra > 0. && rb > 0. {
        if let Some(&v) = left.iter().find(|p| right.contains(p)) {
            let n = (right[1] + right[0] - left[0] - left[1]).normalize_or_zero();
            if n != Vec2::ZERO && (left[1] - left[0]).perp_dot(right[1] - right[0]).abs() < 1e-6 {
                return Some(ColliderDistance2D {
                    point_a: v + n * ar,
                    point_b: v - n * br,
                    normal: n,
                    distance: -ar - br,
                });
            }
        }
    }
    if left.len() >= 2 && right.len() >= 2 {
        if let Some(pair) = polygon_pair(left, right, ar, br) {
            return Some(pair);
        }
    }
    let (mut n, signed) = a.separation_axis(b, true);
    if left.len() == 1 && right.len() == 1 && left[0] == right[0] {
        n = Vec2::X;
    }
    if left.len() == 1 && right.len() >= 2 {
        let (_, axis, d) = face(right, left);
        if d <= 1e-6 && (right.len() != 2 || (left[0] - right[0]).dot(left[0] - right[1]) <= 0.) {
            n = if right.len() == 2 && d.abs() < 1e-6 {
                axis
            } else {
                -axis
            };
        }
        if right.len() == 2 && right.contains(&left[0]) {
            n = (2. * left[0] - right[0] - right[1]).normalize_or_zero();
            return Some(ColliderDistance2D {
                point_a: left[0] + n * ar,
                point_b: left[0] - n * br,
                normal: n,
                distance: -ar - br,
            });
        }
    } else if right.len() == 1 && left.len() >= 2 {
        let (_, axis, d) = face(left, right);
        if d <= 1e-6 && (left.len() != 2 || (right[0] - left[0]).dot(right[0] - left[1]) <= 0.) {
            n = if left.len() == 2 && d.abs() < 1e-6 {
                -axis
            } else {
                axis
            };
        }
        if left.len() == 2 && left.contains(&right[0]) {
            n = (2. * right[0] - left[0] - left[1]).normalize_or_zero();
        }
    }
    let tangent = n.perp();
    let (pa, lo_a, hi_a) = a.feature(n, tangent, Vec2::ZERO);
    let (pb, lo_b, hi_b) = b.feature(-n, tangent, Vec2::ZERO);
    let along = (lo_a.max(lo_b) + hi_a.min(hi_b)) * 0.5;
    let distance = (signed + ra + rb) - (ar + br);
    Some(ColliderDistance2D {
        distance,
        normal: if distance > 0. { -n } else { n },
        point_a: n * (pa + (ar - ra)) + tangent * along.clamp(lo_a, hi_a),
        point_b: -n * (pb + (br - rb)) + tangent * along.clamp(lo_b, hi_b),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    fn spawn(world: &mut World, kind: u8, deg: f32, offset: Vec2) -> ColliderKey2D {
        let entity = world.spawn((
            Rigidbody2D::default(),
            Transform {
                position: offset.extend(0.),
                rotation: Quat::from_rotation_z(deg.to_radians()),
                ..Default::default()
            },
            CollisionSettings2D {
                follow_rotation: true,
                ..Default::default()
            },
        ));
        let kind = match kind {
            0 => {
                world
                    .insert_one(
                        entity,
                        Collider2D {
                            half_extents: Vec2::new(1., 0.5),
                        },
                    )
                    .unwrap();
                ColliderKind2D::Box
            }
            1 => {
                world
                    .insert_one(
                        entity,
                        CircleCollider2D {
                            radius: 0.5,
                            offset: Vec2::ZERO,
                        },
                    )
                    .unwrap();
                ColliderKind2D::Circle
            }
            2 => {
                world
                    .insert_one(
                        entity,
                        CapsuleCollider2D {
                            direction: crate::components::CapsuleDirection2D::Horizontal,
                            radius: 0.5,
                            half_segment: 0.5,
                            offset: Vec2::ZERO,
                        },
                    )
                    .unwrap();
                ColliderKind2D::Capsule
            }
            3 => {
                world
                    .insert_one(
                        entity,
                        PolygonCollider2D {
                            points: vec![
                                Vec2::new(-1., -0.5),
                                Vec2::new(1., -0.5),
                                Vec2::new(0.5, 0.5),
                            ],
                            ..Default::default()
                        },
                    )
                    .unwrap();
                ColliderKind2D::Polygon
            }
            _ => {
                world
                    .insert_one(
                        entity,
                        EdgeCollider2D {
                            radius: 0.,
                            points: vec![Vec2::NEG_X, Vec2::X],
                        },
                    )
                    .unwrap();
                ColliderKind2D::Edge
            }
        };
        ColliderKey2D { entity, kind }
    }
    #[test]
    fn native_distance_pairs() {
        let mut distances = 0;
        let mut witnesses = 0;
        for row in include_str!("legacy_distances.tsv").lines() {
            let v: Vec<f32> = row.split_whitespace().map(|s| s.parse().unwrap()).collect();
            let mut world = World::new();
            let a = spawn(&mut world, v[0] as u8, v[2], Vec2::ZERO);
            let b = spawn(&mut world, v[1] as u8, v[3], Vec2::new(v[4], v[5]));
            let query = ColliderInspection2D::new(&world);
            let actual = query
                .distance(TouchingSelection2D::Collider(a), None, b, None)
                .unwrap()
                .unwrap();
            let body = query
                .distance(TouchingSelection2D::Body(a.entity), None, b, None)
                .unwrap()
                .unwrap();
            assert_eq!(actual, body);
            let origin = PhysicsPose2D {
                position: Vec2::ZERO,
                radians: v[2].to_radians(),
            };
            let destination = PhysicsPose2D {
                position: Vec2::new(v[4], v[5]),
                radians: v[3].to_radians(),
            };
            for own in [
                TouchingSelection2D::Collider(a),
                TouchingSelection2D::Body(a.entity),
            ] {
                let posed = query
                    .distance(own, Some(origin), b, Some(destination))
                    .unwrap()
                    .unwrap();
                assert!(
                    (actual.distance - posed.distance).abs() < 0.0001,
                    "{row} {posed:?}"
                );
            }
            let matches = (actual.distance - v[6]).abs() < 0.0001;
            let full = matches
                && actual.normal.distance(Vec2::new(v[7], v[8])) < 0.0001
                && actual.point_a.distance(Vec2::new(v[9], v[10])) < 0.0001
                && actual.point_b.distance(Vec2::new(v[11], v[12])) < 0.0001;
            distances += usize::from(matches);
            witnesses += usize::from(full);
            if !full && witnesses + 8 >= distances {
                println!("MISMATCH {row} {actual:?}");
            }
            if v[0] == 1. && v[1] == 1. {
                assert!(full, "{row} {actual:?}");
            }
        }
        println!("distance totals {distances} {witnesses}");
        assert_eq!((distances, witnesses), (4200, 4200));
    }
}

pub(super) fn first_vertex(points: &[Vec2]) -> usize {
    if points.len() < 3 {
        return 0;
    }
    (0..points.len())
        .max_by(|&i, &j| {
            points[i]
                .x
                .total_cmp(&points[j].x)
                .then(points[j].y.total_cmp(&points[i].y))
        })
        .unwrap()
}

// Choose the reference face by maximum separation, then clip the most
// opposed incident edge against both side planes of that face.
fn face(points: &[Vec2], other: &[Vec2]) -> (usize, Vec2, f32) {
    let mut best = (0, Vec2::ZERO, f32::NEG_INFINITY);
    // Start at the lowest rightmost vertex, as for a legacy polygon hull.
    let start = first_vertex(points);
    for step in 0..points.len() {
        let i = (start + step) % points.len();
        let n = -(points[(i + 1) % points.len()] - points[i])
            .perp()
            .normalize_or_zero();
        let sep = other
            .iter()
            .map(|p| n.dot(*p - points[i]))
            .fold(f32::INFINITY, f32::min);
        if sep > best.2 + 1e-6 {
            best = (i, n, sep);
        }
    }
    best
}
fn polygon_pair(left: &[Vec2], right: &[Vec2], ar: f32, br: f32) -> Option<ColliderDistance2D> {
    let a = face(left, right);
    let b = face(right, left);
    let edge_face = |edge: &[Vec2], poly: &[Vec2], best: (usize, Vec2, f32)| {
        let centroid = poly.iter().copied().sum::<Vec2>() / (poly.len() as f32);
        if best.1.dot(centroid - edge[0]) < -1e-6 {
            let n = -best.1;
            (
                1 - best.0,
                n,
                poly.iter()
                    .map(|p| n.dot(*p - edge[0]))
                    .fold(f32::INFINITY, f32::min),
            )
        } else {
            best
        }
    };
    let a = if left.len() == 2 && ar == 0.01 && right.len() >= 3 {
        edge_face(left, right, a)
    } else {
        a
    };
    let b = if right.len() == 2 && br == 0.01 && left.len() >= 3 {
        edge_face(right, left, b)
    } else {
        b
    };
    let flip = if left.len() == 2 && ar > 0.01 && right.len() >= 3 {
        b.2 >= a.2 - 0.00125
    } else if right.len() == 2 && br == 0.01 {
        a.2 - ar - br <= 0.98 * (b.2 - ar - br) + 0.001
    } else if left.len() == 2 && ar == 0.01 {
        b.2 - ar - br > 0.98 * (a.2 - ar - br) + 0.001
    } else if left.len() >= 3 && right.len() >= 3 {
        b.2 > a.2 + 0.001
    } else {
        b.2 > a.2 + 0.00125
    };
    let (reference, incident, (i, n, _), ra, rb) = if flip {
        (right, left, b, br, ar)
    } else {
        (left, right, a, ar, br)
    };
    let from = reference[i];
    let to = reference[(i + 1) % reference.len()];
    let tangent = n.perp();
    let index = (0..incident.len()).max_by(|&i, &j| {
        let score = |k: usize| {
            (incident[(k + 1) % incident.len()] - incident[k])
                .perp()
                .normalize_or_zero()
                .dot(n)
        };
        score(i).total_cmp(&score(j))
    })?;
    let p = incident[index];
    let q = incident[(index + 1) % incident.len()];
    let x = (p - from).dot(tangent);
    let y = (q - from).dot(tangent);
    let pad = if reference.len() == 2 || incident.len() == 2 {
        0.
    } else {
        ra + rb
    };
    let lo = x.min(y).max(-pad);
    let hi = x.max(y).min((to - from).dot(tangent) + pad);
    if lo > hi {
        return None;
    }
    if (y - x).abs() < 1e-8 {
        if incident.len() != 2 {
            return None;
        }
        let v = if rb > 0.01 && ((p + q) * 0.5 - from).dot(n).abs() < 1e-6 {
            (p + q) * 0.5
        } else if n.dot(p) < n.dot(q) {
            p
        } else {
            q
        };
        let distance = (v - from).dot(n) - ra - rb;
        let pb = v - rb * n;
        let pa = pb - distance * n;
        let (point_a, point_b, normal) = if flip { (pb, pa, -n) } else { (pa, pb, n) };
        return Some(ColliderDistance2D {
            point_a,
            point_b,
            normal,
            distance,
        });
    }
    let mut sum = Vec2::ZERO;
    let mut count = 0.;
    for u in [lo, hi] {
        let v = p + (q - p) * ((u - x) / (y - x));
        if (v - from).dot(n) <= ra + rb {
            sum += v;
            count += 1.;
        }
    }
    if count == 0. {
        return None;
    }
    let v = sum / count;
    let distance = (v - from).dot(n) - (ra + rb);
    let pb = v - rb * n;
    let pa = pb - distance * n;
    let (point_a, point_b, normal) = if flip { (pb, pa, -n) } else { (pa, pb, n) };
    Some(ColliderDistance2D {
        point_a,
        point_b,
        normal,
        distance,
    })
}
