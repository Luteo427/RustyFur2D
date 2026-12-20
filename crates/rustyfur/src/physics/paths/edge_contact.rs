use super::{ConvexShape, Vec2};

impl ConvexShape {
    /// Select a separating face for a polygon against a chain segment.
    /// Adjacent segments bound the admissible normals at their shared vertices.
    pub(super) fn edge_polygon_contact(&self, polygon: &Self) -> Option<(Vec2, f32)> {
        let [before, after] = self.legacy_edge?;
        let (a, b) = (self.vertices[0], self.vertices[1]);
        let direction = (b - a).try_normalize()?;
        let face = -direction.perp();
        let vertices = &polygon.vertices;
        let neighbor = |edge: Vec2| {
            edge.try_normalize()
                .filter(|e| self.radius == 0. && e.dot(direction) >= 0.)
        };
        let prev = before.and_then(|p| neighbor(a - p));
        let next = after.and_then(|p| neighbor(p - b));
        let center = vertices[0] + polygon.centroid_from_first_vertex()?;
        let facing = (center - a).dot(face) >= 0.;
        let mut any_convex = false;
        let mut all_concave = true;
        let prev_convex = prev.is_some_and(|e| e.perp_dot(direction) >= 0.);
        let next_convex = next.is_some_and(|e| direction.perp_dot(e) > 0.);
        for (neighbor, vertex, convex) in [(prev, a, prev_convex), (next, b, next_convex)] {
            if let Some(e) = neighbor {
                let visible = (center - vertex).dot(-e.perp()) >= 0.;
                if convex {
                    any_convex |= visible;
                } else {
                    all_concave &= visible;
                }
            }
        }
        // With two convex neighbors the front is the union of all three half-planes.
        // With two concave neighbors it is their intersection.
        let project = |n| {
            vertices
                .iter()
                .map(|&v| (v - a).dot(n))
                .fold(f32::INFINITY, f32::min)
        };
        let front = if self.radius > 0. {
            project(face) >= project(-face)
        } else {
            any_convex || facing && all_concave
        };
        let normal = if front { face } else { -face };
        let limit = |neighbor: Option<Vec2>, convex: bool| match neighbor {
            None => -normal,
            Some(e) if convex == front => {
                if front {
                    -e.perp()
                } else {
                    e.perp()
                }
            }
            _ => normal,
        };
        let prev_limit = limit(prev, prev_convex);
        let next_limit = limit(next, next_convex);
        let (lower, upper) = if front {
            (prev_limit, next_limit)
        } else {
            (next_limit, prev_limit)
        };
        let margin = self.radius + polygon.radius + 0.02;
        let edge_distance = project(normal);
        if edge_distance > margin {
            return None;
        }
        let mut best = (normal, f32::NEG_INFINITY);
        for (&v, &w) in vertices.iter().zip(vertices.iter().cycle().skip(1)) {
            let axis = (w - v).normalize_or_zero().perp();
            let distance = (v - a).dot(axis).min((v - b).dot(axis));
            if distance > margin {
                return None;
            }
            let bound = if axis.dot(normal.perp()) >= 0. {
                upper
            } else {
                lower
            };
            if (axis - bound).dot(normal) >= -2_f32.to_radians() && distance > best.1 {
                best = (axis, distance);
            }
        }
        let threshold = if self.radius > 0. {
            edge_distance + 0.0005
        } else {
            0.98 * edge_distance + 0.001
        };
        let axis = if best.1 > threshold { best.0 } else { normal };
        let patch = crate::physics::geometry::GeometryManifold2D::clipped_faces(
            [self, polygon],
            [Vec2::ZERO; 2],
            axis,
        )?;
        let depth = patch
            .active_points()
            .iter()
            .map(|p| -p.separation)
            .fold(0., f32::max);
        Some((axis, depth))
    }
}
