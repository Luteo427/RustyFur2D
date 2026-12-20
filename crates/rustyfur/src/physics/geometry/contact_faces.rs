use super::*;

impl GeometryManifold2D {
    pub(in crate::physics) fn pair_faces(shapes: [&ConvexShape; 2], origins: [Vec2; 2]) -> Self {
        let [a, b] = shapes;
        let (axis, gap) = a.separation_axis(b, true);
        if gap > 0.02 {
            return Self::default();
        }
        if a.core().0.len() == 2 && b.core().0.len() == 2 {
            return Self::segment_pair(shapes, origins, axis, gap);
        }
        let core_gap = gap + a.core().1 + b.core().1;
        let normal = if core_gap <= 0. {
            Self::penetration_axis(shapes)
        } else {
            axis
        };
        if let Some(result) = Self::clipped_faces(shapes, origins, normal) {
            return result;
        }
        let support = |s: &ConvexShape, n: Vec2| {
            let (i, &p) = s
                .core()
                .0
                .iter()
                .enumerate()
                .max_by(|(_, x), (_, y)| x.dot(n).total_cmp(&y.dot(n)))
                .unwrap();
            (i, p + n * s.core().1)
        };
        let (ia, pa) = support(a, normal);
        let (ib, pb) = support(b, -normal);
        let point = (pa + pb) * 0.5;
        let entry = GeometryManifoldPoint2D {
            point,
            anchor_a: point - origins[0],
            anchor_b: point - origins[1],
            separation: gap,
            id: ((ia << 8) | ib) as u16,
            ..Default::default()
        };
        Self {
            normal,
            point_count: 1,
            points: [entry, Default::default()],
            ..Default::default()
        }
    }

    pub(in crate::physics) fn segment_pair(shapes: [&ConvexShape; 2], origins: [Vec2; 2], axis: Vec2, gap: f32) -> Self {
        let [(a, ra), (b, rb)] = shapes.map(|s| s.core());
        let delta = [a[1] - a[0], b[1] - b[0]];
        let project =
            |i: usize, p: Vec2| (p - [a, b][i][0]).dot(delta[i]) / delta[i].length_squared();
        let intervals = [0, 1].map(|i| {
            [a, b][1 - i]
                .iter()
                .map(|&v| project(i, v))
                .fold((f32::INFINITY, f32::NEG_INFINITY), |(lo, hi), t| {
                    (lo.min(t), hi.max(t))
                })
        });
        let mut result = Self::default();
        let mut add = |normal: Vec2, pa: Vec2, pb: Vec2, id: u16| {
            let point = (pa + pb + normal * (ra - rb)) * 0.5;
            result.normal = normal;
            result.points[result.point_count] = GeometryManifoldPoint2D {
                point,
                anchor_a: point - origins[0],
                anchor_b: point - origins[1],
                separation: (pb - pa).dot(normal) - ra - rb,
                id,
                ..Default::default()
            };
            result.point_count += 1;
        };
        let face = Self::penetration_axis(shapes);
        // Prefer a stable face while penetrating, but use the closest tips for separated cores beyond the contact margin.
        let tolerance = if gap > 0. { 0. } else { 0.00125 };
        let end_to_end = (gap + ra + rb) * (1. - axis.dot(face)) > tolerance
            && delta.iter().all(|d| d.normalize().dot(axis).abs() > 1e-5);
        if intervals
            .iter()
            .all(|&(lo, hi)| hi > 1e-7 && lo < 1. - 1e-7)
            && !end_to_end
        {
            let normal = if a == b {
                let n = -delta[0].normalize().perp();
                if n.as_dvec2().dot(delta[0].as_dvec2()) < 0. {
                    -n
                } else {
                    n
                }
            } else {
                face
            };
            let r = usize::from(normal.dot(delta[0].normalize()).abs() > 1e-5);
            let reference = [a, b][r];
            let incident = [a, b][1 - r];
            let u = project(r, incident[0]);
            let v = project(r, incident[1]);
            for i in 0..2 {
                let t = [u, v][i].clamp(0., 1.);
                let offset = if (v - u).abs() > 1e-6 {
                    ((t - u) / (v - u)).clamp(0., 1.)
                } else {
                    i as f32
                };
                let p = reference[0] + delta[r] * t;
                let q = incident[0] + delta[1 - r] * offset;
                if r == 0 {
                    add(normal, p, q, i as u16);
                } else {
                    add(normal, q, p, (i as u16) << 8);
                }
            }
        } else {
            let mut best = f32::INFINITY;
            let mut pair = [0.; 2];
            for i in 0..2 {
                for j in 0..2 {
                    let p = [a, b][i][j];
                    let t = project(1 - i, p).clamp(0., 1.);
                    let q = [a, b][1 - i][0] + delta[1 - i] * t;
                    if p.distance_squared(q) < best {
                        best = p.distance_squared(q);
                        pair[i] = j as f32;
                        pair[1 - i] = t;
                    }
                }
            }
            let id = (u16::from(pair[0] > 0.) << 8) | u16::from(pair[1] > 0.);
            let axis = if (gap + ra + rb).abs() < 1e-6 {
                delta[0].normalize().perp()
            } else {
                axis
            };
            add(
                axis,
                a[0] + delta[0] * pair[0],
                b[0] + delta[1] * pair[1],
                id,
            );
        }
        result
    }

    /// For overlapping cores, resolve equal-depth axes in authored edge
    /// order, starting with the reference shape. This preserves the face
    /// orientation even when the centre lies exactly on a symmetry axis.
    pub(in crate::physics) fn penetration_axis(shapes: [&ConvexShape; 2]) -> Vec2 {
        let [(a, _), (b, _)] = shapes.map(|s| s.core());
        if let ([p, q], [center]) = (a, b) {
            let d = *q - *p;
            let closest = *p + d * ((*center - *p).dot(d) / d.length_squared()).clamp(0., 1.);
            return (*center - closest)
                .try_normalize()
                .unwrap_or(-d.normalize());
        }
        let mut best = f32::NEG_INFINITY;
        let mut normal = Vec2::ZERO;
        for (r, s, sign) in [(a, b, 1.), (b, a, -1.)] {
            if r.len() < 2 {
                continue;
            }
            for (&p, &q) in r.iter().zip(r.iter().cycle().skip(1)) {
                let outward = -(q - p).normalize().perp();
                let separation = s
                    .iter()
                    .map(|&v| (v - p).dot(outward))
                    .fold(f32::INFINITY, f32::min);
                if separation > best {
                    best = separation;
                    normal = outward * sign;
                }
            }
        }
        normal
    }

    pub(in crate::physics) fn clipped_faces(
        shapes: [&ConvexShape; 2],
        origins: [Vec2; 2],
        normal: Vec2,
    ) -> Option<Self> {
        Self::clipped_faces_at(shapes, origins, normal, [Vec2::ZERO; 2])
    }

    pub(in crate::physics) fn clipped_faces_at(
        shapes: [&ConvexShape; 2],
        origins: [Vec2; 2],
        normal: Vec2,
        offsets: [Vec2; 2],
    ) -> Option<Self> {
        Self::clip_with_incident(shapes, origins, normal, offsets, None)
    }

    pub(super) fn clip_with_incident(
        shapes: [&ConvexShape; 2],
        origins: [Vec2; 2],
        normal: Vec2,
        offsets: [Vec2; 2],
        incident_override: Option<usize>,
    ) -> Option<Self> {
        let cores = shapes.map(|s| s.core().0);
        let legacy = shapes.iter().any(|s| s.legacy_edge.is_some());
        if cores.iter().any(|c| c.len() < 2) || (legacy && cores.iter().all(|c| c.len() == 2)) {
            return None;
        }
        let edge = |v: &[Vec2], i: usize| (v[(i + 1) % v.len()] - v[i]).normalize_or_zero();
        let best_face = |v: &[Vec2], direction: Vec2| {
            (0..v.len())
                .map(|i| (i, -edge(v, i).perp().dot(direction)))
                .max_by(|a, b| a.1.total_cmp(&b.1))
        };
        let faces = [best_face(cores[0], normal)?, best_face(cores[1], -normal)?];
        let alignment = |i: usize| edge(cores[i], faces[i].0).dot(normal).abs();
        let reference = usize::from(alignment(1) + 1e-6 < alignment(0));
        if faces[reference].1 < 0.99999 {
            return None;
        }
        let incident = 1 - reference;
        let r = cores[reference];
        let s = cores[incident];
        let ir = faces[reference].0;
        let end = (ir + 1) % r.len();
        let tangent = edge(r, ir);
        let outward = -tangent.perp();
        let is = incident_override.unwrap_or(best_face(s, -outward)?.0);
        let next = (is + 1) % s.len();
        let reference_start = r[ir] + offsets[reference];
        let lower = (s[next] + offsets[incident] - reference_start).dot(tangent);
        let upper = (s[is] + offsets[incident] - reference_start).dot(tangent);
        let lo = lower.max(0.);
        let hi = upper.min(r[ir].distance(r[end]));
        let perpendicular = s.len() == 2 && (upper - lower).abs() <= 1e-6 && hi >= lo;
        if !perpendicular && (hi - lo <= 1e-5 || upper - lower <= 1e-5) {
            return None;
        }
        let radii =
            [0, 1].map(|i| shapes[i].core().1 + shapes[i].legacy_contact_skin(shapes[1 - i]));
        let mut result = Self {
            normal,
            point_count: 0,
            ..Default::default()
        };
        for (along, reference_id, incident_id) in [(lo, ir, next), (hi, end, is)] {
            let surface = if perpendicular {
                // Both endpoints project to the same point on the reference edge.
                s[1 - result.point_count]
            } else {
                s[next].lerp(s[is], (along - lower) / (upper - lower))
            } + offsets[incident];
            let separation = (surface - reference_start).dot(outward) - radii[0] - radii[1];
            if legacy && separation > 1e-5 {
                continue;
            }
            let point = surface - outward * (radii[incident] + 0.5 * separation);
            let indices = if reference == 0 {
                [reference_id, incident_id]
            } else {
                [incident_id, reference_id]
            };
            result.points[result.point_count] = GeometryManifoldPoint2D {
                point,
                anchor_a: point - origins[0],
                anchor_b: point - origins[1],
                separation,
                id: ((indices[0] as u16) << 8) | indices[1] as u16,
                ..Default::default()
            };
            result.point_count += 1;
        }
        if result.point_count == 2 && (reference == 1) != legacy {
            result.points.swap(0, 1);
        }
        (result.point_count > 0).then_some(result)
    }
}
impl PhysicsGeometry2D {
    /// Intersect two low-level geometries, including speculative contacts up to 0.02 units.
    /// Anchor A belongs to the segment before a polygon, and to either before a capsule.
    /// Capsule pairs use the argument as A. Polygon pairs use the receiver as A.
    pub fn intersect_at(
        &self,
        pose: PhysicsPose2D,
        other: &Self,
        other_pose: PhysicsPose2D,
    ) -> Result<GeometryManifold2D> {
        let rank = |s: &Self| match s.points.len() {
            1 => 3,
            2 if s.radius == 0. => 0,
            2 => 2,
            _ => 1,
        };
        let (a, b) = (rank(self), rank(other));
        if a == 3 || b == 3 {
            return self.circle_pair_manifold_at(pose, other, other_pose);
        }
        if a == 0 && b == 0 {
            return Ok(GeometryManifold2D::default());
        }
        if a == 2
            && b == 2
            && pose == other_pose
            && self.points == other.points
            && self.points[0] != self.points[1]
        {
            return Ok(coincident_capsules(other, self, pose));
        }
        let swap = a > b || (a == 2 && b == 2);
        let (first, second, p, q) = if swap {
            (other, self, other_pose, pose)
        } else {
            (self, other, pose, other_pose)
        };
        // Work relative to A so a large world translation cannot collapse short edges.
        let relative = PhysicsPose2D {
            position: q.position - p.position,
            ..q
        };
        let left = first
            .transformed(PhysicsPose2D {
                position: Vec2::ZERO,
                ..p
            })
            .convex();
        let right = second.transformed(relative).convex();
        let mut m =
            GeometryManifold2D::pair_faces([&left, &right], [Vec2::ZERO, relative.position]);
        for point in &mut m.points[..m.point_count] {
            point.point += p.position;
        }
        Ok(m)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn native_intersections() -> Result<()> {
        let mut failures = Vec::new();
        for (offset, data, expected) in [
            (false, include_str!("unity_intersections.txt"), 1920),
            (true, include_str!("unity_intersections_offset.txt"), 2800),
        ] {
            let mut rect = PhysicsGeometry2D::rectangle(if offset {
                Vec2::new(0.7, 0.6)
            } else {
                Vec2::new(1., 0.3)
            })?;
            if offset {
                rect.radius = 0.15;
            }
            let shapes = if offset {
                [
                    PhysicsGeometry2D::segment(Vec2::new(-0.35, 0.2), Vec2::new(0.8, -0.5))?,
                    PhysicsGeometry2D::capsule(Vec2::new(-0.6, -0.4), Vec2::new(0.3, 0.6), 0.35)?,
                    rect,
                ]
            } else {
                [
                    PhysicsGeometry2D::segment(-Vec2::X, Vec2::X)?,
                    PhysicsGeometry2D::capsule(-Vec2::X, Vec2::X, 0.25)?,
                    rect,
                ]
            };
            assert_eq!(data.lines().count(), expected);
            for row in data.lines() {
                let f: Vec<f32> = row.split_whitespace().map(|s| s.parse().unwrap()).collect();
                let k = f[1] as usize;
                let v = |j: usize| Vec2::new(f[j], f[j + 1]);
                let a = PhysicsPose2D {
                    position: Vec2::new(1., -2.),
                    radians: f[4],
                };
                let b = PhysicsPose2D {
                    position: v(2),
                    radians: f[5],
                };
                let m = shapes[k / 3].intersect_at(a, &shapes[k % 3], b)?;
                if m.point_count != f[6] as usize
                    || !m.normal.abs_diff_eq(v(7), 1e-4)
                    || !m.points[..m.point_count].iter().enumerate().all(|(i, h)| {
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
        Ok(())
    }
}
// For coincident cores the two faces are equally valid. Shift the frame to
// the first endpoint before comparing signed projections. Rounding in that
// translation decides which normal Unity returns, even for equal poses.
fn coincident_capsules(
    a: &PhysicsGeometry2D,
    b: &PhysicsGeometry2D,
    p: PhysicsPose2D,
) -> GeometryManifold2D {
    let rot = PhysicsRotation2D::from_radians(p.radians);
    let axis = rot.components();
    let n = -(a.points[1] - a.points[0]).normalize().perp();
    let origin = p.position + axis.rotate(a.points[0]);
    let shift = rot.inverse().components().rotate(p.position - origin);
    let relative = axis.length_squared();
    let signed = |v: Vec2| n.dot(shift + relative * v);
    let flip = signed(a.points[0]) + signed(a.points[1]) < 0.;
    let normal = axis.rotate(if flip { -n } else { n });
    let points = std::array::from_fn(|i| {
        let anchor = axis.rotate(a.points[i]) + 0.5 * (a.radius - b.radius) * normal;
        GeometryManifoldPoint2D {
            point: p.position + anchor,
            anchor_a: anchor,
            anchor_b: anchor,
            separation: -a.radius - b.radius,
            id: i as u16,
            ..Default::default()
        }
    });
    GeometryManifold2D {
        normal,
        point_count: 2,
        points,
        ..Default::default()
    }
}

#[cfg(test)]
#[test]
fn coincident_capsule_directions() -> Result<()> {
    let mut failures = Vec::new();
    for (index, row) in include_str!("unity_capsule_sides.txt").lines().enumerate() {
        let (a, b) = if index < 2 {
            (Vec2::new(-0.6, -0.4), Vec2::new(0.3, 0.6))
        } else {
            (-Vec2::X, Vec2::X)
        };
        let cap = PhysicsGeometry2D::capsule(a, b, 0.35)?;
        assert_eq!(row.len(), 720);
        for (i, c) in row.bytes().enumerate() {
            let pose = PhysicsPose2D {
                position: if index % 2 == 0 {
                    Vec2::new(1., -2.)
                } else {
                    Vec2::ZERO
                },
                radians: (i as f32 * 0.5).to_radians(),
            };
            let m = cap.intersect_at(pose, &cap, pose)?;
            assert_eq!(m.point_count, 2);
            if (m.normal.dot(pose.vector((b - a).perp())) > 0.) != (c == b'1') {
                failures.push((index, i));
            }
        }
    }
    assert!(
        failures.is_empty(),
        "{} mismatches {:?}",
        failures.len(),
        &failures[..failures.len().min(10)]
    );
    Ok(())
}
