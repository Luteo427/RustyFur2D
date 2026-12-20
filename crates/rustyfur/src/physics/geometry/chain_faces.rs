use super::*;

impl GeometryManifold2D {
    pub(in crate::physics) fn chain_faces(
        shapes: [&ConvexShape; 2],
        origins: [Vec2; 2],
        ghosts: [Vec2; 2],
    ) -> Self {
        let [a, b] = shapes;
        let (v, radius) = b.core();
        let points = a.core().0;
        let [p, q] = [points[0], points[1]];
        let edge = (q - p).normalize();
        let front = -edge.perp();
        let left = (p - ghosts[0]).normalize_or_zero();
        let right = (ghosts[1] - q).normalize_or_zero();
        // Only convex joins can expose a contact beyond the central edge.
        let convex = [left.perp_dot(edge) > 0.01, edge.perp_dot(right) > 0.01];
        let center = b.center_probe().core().0[0];
        if (center - p).dot(front) < 0.
            && (!convex[0] || left.perp_dot(center - p) > 0.)
            && (!convex[1] || right.perp_dot(center - q) > 0.)
        {
            return Self::default();
        }
        let (axis, gap) = a.separation_axis(b, true);
        if gap > 0.02 {
            return Self::default();
        }
        let allowed = |n: Vec2| {
            if n.dot(edge) < 0. {
                convex[0] && n.dot(left) >= -0.01
            } else {
                convex[1] && n.dot(right) <= 0.01
            }
        };
        let project = |origin: Vec2, n: Vec2| {
            v.iter()
                .map(|&x| (x - origin).dot(n))
                .fold(f32::INFINITY, f32::min)
        };
        let mut depth = project(p, front);
        let mut normal = Some(front);
        // Use the nearest feature for separated cores on the front side.
        // For penetrating cores compare the separating axes of all three edges.
        if gap + radius > 0.0005 && (center - p).dot(front) >= 0. {
            if axis.dot(front) < 0. {
                return Self::default();
            } else if allowed(axis) {
                normal = Some(axis);
            } else if convex[usize::from(axis.dot(edge) >= 0.)] {
                return Self::default();
            }
        } else {
            for (i, base, n) in [(0, p, -left.perp()), (1, q, -right.perp())] {
                let d = project(base, n);
                if convex[i] && d > depth {
                    depth = d;
                    normal = None;
                }
            }
            for (&x, &y) in v.iter().zip(v.iter().cycle().skip(1)) {
                let n = (y - x).normalize().perp();
                let d = (x - p).dot(n).min((x - q).dot(n));
                if allowed(n) && d > depth {
                    normal = Some(n);
                    depth = d;
                }
            }
        }
        let Some(n) = normal else {
            return Self::default();
        };
        if (n - front).length() > 1e-5
            && v.iter()
                .zip(v.iter().cycle().skip(1))
                .any(|(&x, &y)| (y - x).normalize().dot(n).abs() < 1e-5)
            && n.dot(front)
                < n.dot(if n.dot(edge) < 0. {
                    -left.perp()
                } else {
                    -right.perp()
                })
        {
            return Self::default();
        }
        // A snapped normal still clips the original incident edge.
        let incident =
            if gap + radius > 0.0005 && (n - front).length() < 1e-5 && axis.dot(front) > 0. {
                v.iter().zip(v.iter().cycle().skip(1)).position(|(&x, &y)| {
                    let direction = (y - x).normalize();
                    direction.dot(axis).abs() < 1e-5 && direction.perp().dot(axis) > 0.
                })
            } else {
                None
            };
        // With parallel cores the first support pair determines which
        // feature owns the manifold. A coincident projection is a vertex pair.
        let parallel_start = (center - p).dot(front) >= 0.
            && v.len() == 2
            && convex[0]
            && gap + radius > 0.0005
            && (n - front).length() < 1e-5
            && (v[1] - v[0]).normalize().dot(edge) > 0.
            && (v[1] - v[0]).normalize().dot(front).abs() < 1e-6;
        let start = (v[0] - p).dot(edge);
        if parallel_start && start.abs() < 1e-6 {
            let hit = GeometryManifoldPoint2D {
                point: p,
                anchor_a: p - origins[0],
                anchor_b: p - origins[1],
                separation: gap,
                ..Default::default()
            };
            return Self {
                normal: n,
                point_count: 1,
                points: [hit, Default::default()],
                ..Default::default()
            };
        }
        if let Some(mut m) = Self::clip_with_incident(shapes, origins, n, [Vec2::ZERO; 2], incident)
        {
            if (n - front).length() > 1e-5 {
                // The polygon is the reference shape in this branch.
                m.points.swap(0, 1);
                for point in &mut m.points {
                    point.id = point.id.swap_bytes();
                }
            } else if parallel_start && start < 0. {
                m.points.swap(0, 1);
            }
            return m;
        }
        if (n - front).length() < 1e-5 {
            return Self::default();
        }
        // A vertex-only contact is anchored to the chain endpoint.
        let ia = usize::from(n.dot(edge) > 0.);
        let point = points[ia];
        let ib = v
            .iter()
            .enumerate()
            .min_by(|(_, x), (_, y)| {
                x.distance_squared(point)
                    .total_cmp(&y.distance_squared(point))
            })
            .unwrap()
            .0;
        let hit = GeometryManifoldPoint2D {
            point,
            anchor_a: point - origins[0],
            anchor_b: point - origins[1],
            id: ((ia << 8) | ib) as u16,
            separation: gap,
            ..Default::default()
        };
        return Self {
            normal: n,
            point_count: 1,
            points: [hit, Default::default()],
            ..Default::default()
        };
    }
}
