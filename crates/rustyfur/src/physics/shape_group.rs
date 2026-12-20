//! Ordered shape descriptors with contiguous local-space vertices for bulk access and editing.
use super::{
    geometry::PhysicsGeometry2D,
    world::{PhysicsBodyHandle, PhysicsShapeHandle, PhysicsWorld2D},
};
use anyhow::{Context, Result, ensure};
use glam::Vec2;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ShapeKind2D {
    Circle,
    Capsule,
    Polygon,
    Edges,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ShapeDescriptor2D {
    pub kind: ShapeKind2D,
    pub first_vertex: usize,
    pub vertex_count: usize,
    pub radius: f32,
    pub adjacent_start: Option<Vec2>,
    pub adjacent_end: Option<Vec2>,
    /// Authored positions remain readable even when their adjacency flags are off.
    pub disabled_adjacent_positions: [Vec2; 2],
}

impl ShapeDescriptor2D {
    fn assign_adjacent(&mut self, enabled: [bool; 2], points: [Vec2; 2]) {
        self.adjacent_start = enabled[0].then_some(points[0]);
        self.adjacent_end = enabled[1].then_some(points[1]);
        self.disabled_adjacent_positions =
            std::array::from_fn(|i| if enabled[i] { Vec2::ZERO } else { points[i] });
    }
    pub fn adjacent_positions(&self) -> [Vec2; 2] {
        [
            self.adjacent_start
                .unwrap_or(self.disabled_adjacent_positions[0]),
            self.adjacent_end
                .unwrap_or(self.disabled_adjacent_positions[1]),
        ]
    }
}

fn group_radius(kind: ShapeKind2D, radius: f32) -> Result<f32> {
    let radius = match kind {
        ShapeKind2D::Circle => {
            ensure!(radius > 0., "Circle radius must be positive");
            radius
        }
        ShapeKind2D::Capsule => {
            ensure!(radius > 0.00001, "Capsule radius too small");
            radius
        }
        _ if radius < 0. => 0.,
        _ => radius,
    };
    ensure!(radius.is_finite(), "Invalid radius");
    Ok(radius)
}

/// Construct the legacy collider's hull without changing the authored group.
fn cooked_polygon(points: &[Vec2], radius: f32) -> Result<PhysicsGeometry2D> {
    let mut unique = Vec::<Vec2>::with_capacity(points.len());
    for &p in points {
        if unique
            .iter()
            .all(|&q| q.distance_squared(p) >= 0.0025_f32.powi(2))
        {
            unique.push(p);
        }
    }
    let mut hull = super::paths::convex_hull(unique);
    if hull.len() < 3 {
        // Unity installs its regular triangle when the input hull collapses.
        return PhysicsGeometry2D::new(
            vec![
                Vec2::new(0.4330127, -0.25000003),
                Vec2::new(0., 0.5),
                Vec2::new(-0.433012724, -0.249999955),
            ],
            radius,
        );
    }
    let first = (0..hull.len())
        .max_by(|&a, &b| {
            hull[a]
                .x
                .total_cmp(&hull[b].x)
                .then(hull[b].y.total_cmp(&hull[a].y))
        })
        .unwrap();
    hull.rotate_left(first);
    loop {
        let nearly_flat = (0..hull.len()).find(|&i| {
            let a = hull[(i + hull.len() - 1) % hull.len()];
            let b = hull[i];
            let c = hull[(i + 1) % hull.len()];
            (b - a).dot(c - b) / ((b - a).length() * (c - b).length()) > 0.99999
                && (b - a).perp_dot((c - a).normalize()).abs() <= 0.01
        });
        let Some(i) = nearly_flat else { break };
        if hull.len() == 3 {
            // A hull that collapses during corner removal uses a square.
            hull = vec![
                -Vec2::ONE,
                Vec2::new(1., -1.),
                Vec2::ONE,
                Vec2::new(-1., 1.),
            ];
            break;
        }
        hull.remove(i);
    }
    PhysicsGeometry2D::new(hull, radius)
}

#[derive(Clone, Default)]
pub struct ShapeGroup2D {
    shapes: Vec<ShapeDescriptor2D>,
    vertices: Vec<Vec2>,
}
impl ShapeGroup2D {
    pub fn with_capacity(shapes: usize, vertices: usize) -> Self {
        Self {
            shapes: Vec::with_capacity(shapes),
            vertices: Vec::with_capacity(vertices),
        }
    }
    pub fn data(&self) -> (&[ShapeDescriptor2D], &[Vec2]) {
        (&self.shapes, &self.vertices)
    }
    pub fn copy_data(&self, shapes: &mut [ShapeDescriptor2D], vertices: &mut [Vec2]) -> Result<()> {
        ensure!(
            shapes.len() == self.shapes.len() && vertices.len() == self.vertices.len(),
            "Output buffer size mismatch"
        );
        shapes.copy_from_slice(&self.shapes);
        vertices.copy_from_slice(&self.vertices);
        Ok(())
    }
    pub fn shape(&self, i: usize) -> Option<ShapeDescriptor2D> {
        self.shapes.get(i).copied()
    }
    pub fn vertices(&self, i: usize) -> Option<&[Vec2]> {
        let s = self.shape(i)?;
        Some(&self.vertices[s.first_vertex..s.first_vertex + s.vertex_count])
    }
    fn group_vertex_index(&self, shape: usize, index: impl TryInto<isize>) -> Option<usize> {
        self.shape(shape)?
            .first_vertex
            .checked_add_signed(index.try_into().ok()?)
    }

    /// The index is relative to the shape's starting vertex in the shared buffer.
    pub fn vertex(&self, shape: usize, index: impl TryInto<isize>) -> Option<Vec2> {
        self.vertices
            .get(self.group_vertex_index(shape, index)?)
            .copied()
    }
    pub(super) fn push(&mut self, kind: ShapeKind2D, points: &[Vec2], radius: f32) -> usize {
        let i = self.shapes.len();
        self.shapes.push(ShapeDescriptor2D {
            kind,
            first_vertex: self.vertices.len(),
            vertex_count: points.len(),
            radius,
            adjacent_start: None,
            adjacent_end: None,
            disabled_adjacent_positions: [Vec2::ZERO; 2],
        });
        self.vertices.extend_from_slice(points);
        i
    }
    pub fn add_circle(&mut self, center: Vec2, radius: f32) -> Result<usize> {
        let radius = group_radius(ShapeKind2D::Circle, radius)?;
        Ok(self.push(ShapeKind2D::Circle, &[center], radius))
    }

    pub fn add_capsule(&mut self, a: Vec2, b: Vec2, radius: f32) -> Result<usize> {
        let radius = group_radius(ShapeKind2D::Capsule, radius)?;
        Ok(self.push(ShapeKind2D::Capsule, &[a, b], radius))
    }

    pub fn add_polygon(&mut self, points: Vec<Vec2>) -> Result<usize> {
        ensure!(
            (3..=8).contains(&points.len()),
            "A polygon requires three to eight vertices"
        );
        // The managed group checks consecutive inputs, without testing hull winding
        // or the implicit closing edge. Hull construction is deferred to the collider.
        for pair in points.windows(2) {
            ensure!(
                !(pair[0].distance_squared(pair[1]) <= 0.0025_f32.powi(2)),
                "Polygon vertices too close"
            );
        }
        Ok(self.push(ShapeKind2D::Polygon, &points, 0.))
    }

    pub fn add_box(
        &mut self,
        center: Vec2,
        size: Vec2,
        degrees: f32,
        radius: f32,
    ) -> Result<usize> {
        ensure!(
            !(size.x <= 0.0025 || size.y <= 0.0025),
            "Box size too small"
        );
        let radius = group_radius(ShapeKind2D::Polygon, radius)?;
        let half = size * 0.5;
        let rotation = Vec2::from_angle(degrees.to_radians());
        let points = [
            -half,
            Vec2::new(half.x, -half.y),
            half,
            Vec2::new(-half.x, half.y),
        ]
        .map(|p| center + rotation.rotate(p));
        Ok(self.push(ShapeKind2D::Polygon, &points, radius))
    }

    pub fn add_edges(&mut self, points: &[Vec2], radius: f32) -> Result<usize> {
        self.add_edges_with_adjacent(points, radius, [false; 2], [Vec2::ZERO; 2])
    }

    pub fn add_edges_with_adjacent(
        &mut self,
        points: &[Vec2],
        radius: f32,
        enabled: [bool; 2],
        adjacent: [Vec2; 2],
    ) -> Result<usize> {
        ensure!(points.len() >= 2, "Edge chain requires two points");
        ensure!(
            adjacent.iter().all(|v| v.is_finite()),
            "Invalid adjacent vertex"
        );
        let radius = group_radius(ShapeKind2D::Edges, radius)?;
        let i = self.push(ShapeKind2D::Edges, points, radius);
        self.shapes[i].assign_adjacent(enabled, adjacent);
        Ok(i)
    }
    pub fn append(&mut self, other: &Self) {
        let offset = self.vertices.len();
        self.vertices.extend_from_slice(&other.vertices);
        self.shapes
            .extend(other.shapes.iter().copied().map(|mut s| {
                s.first_vertex += offset;
                s
            }));
    }
    pub fn clear(&mut self) {
        self.shapes.clear();
        self.vertices.clear();
    }
    pub fn remove(&mut self, i: usize) -> Result<()> {
        let s = self.shape(i).context("Unknown shape")?;
        self.shapes.remove(i);
        self.vertices
            .drain(s.first_vertex..s.first_vertex + s.vertex_count);
        for next in &mut self.shapes[i..] {
            next.first_vertex -= s.vertex_count;
        }
        Ok(())
    }
    pub fn set_vertex(&mut self, shape: usize, index: impl TryInto<isize>, p: Vec2) -> Result<()> {
        let absolute = self
            .group_vertex_index(shape, index)
            .context("Invalid shape or vertex index")?;
        *self.vertices.get_mut(absolute).context("Unknown vertex")? = p;
        Ok(())
    }
    pub fn set_radius(&mut self, i: usize, r: f32) -> Result<()> {
        let shape = self.shapes.get_mut(i).context("Unknown shape")?;
        shape.radius = group_radius(shape.kind, r)?;
        Ok(())
    }
    pub fn set_adjacent(&mut self, i: usize, start: Option<Vec2>, end: Option<Vec2>) -> Result<()> {
        self.set_adjacent_vertices(
            i,
            [start.is_some(), end.is_some()],
            [start.unwrap_or_default(), end.unwrap_or_default()],
        )
    }

    pub fn set_adjacent_vertices(
        &mut self,
        i: usize,
        enabled: [bool; 2],
        points: [Vec2; 2],
    ) -> Result<()> {
        let shape = self.shapes.get_mut(i).context("Unknown shape")?;
        ensure!(
            shape.kind == ShapeKind2D::Edges && points.iter().all(|p| p.is_finite()),
            "Invalid adjacent vertices"
        );
        shape.assign_adjacent(enabled, points);
        Ok(())
    }

    fn geometries(shape: ShapeDescriptor2D, points: &[Vec2]) -> Result<Vec<PhysicsGeometry2D>> {
        ensure!(
            points.iter().all(|p| p.is_finite()),
            "Nonfinite fixture vertex"
        );
        match shape.kind {
            ShapeKind2D::Edges => {
                let invalid = points
                    .windows(2)
                    .any(|p| p[0].distance_squared(p[1]) <= 0.005_f32.powi(2));
                let point = |i: usize| {
                    if invalid {
                        Vec2::new(if i % 2 == 0 { -0.5 } else { 0.5 }, 0.)
                    } else {
                        points[i]
                    }
                };
                (0..points.len() - 1)
                    .map(|i| {
                        let mut edge =
                            PhysicsGeometry2D::capsule(point(i), point(i + 1), shape.radius)?;
                        edge.legacy_edge = Some([
                            if i > 0 {
                                Some(point(i - 1))
                            } else {
                                shape.adjacent_start
                            },
                            if i + 2 < points.len() {
                                Some(point(i + 2))
                            } else {
                                shape.adjacent_end
                            },
                        ]);
                        Ok(edge)
                    })
                    .collect()
            }
            ShapeKind2D::Polygon => Ok(vec![cooked_polygon(points, shape.radius)?]),
            ShapeKind2D::Capsule if points[0] == points[1] => {
                Ok(vec![PhysicsGeometry2D::circle(points[0], shape.radius)?])
            }
            _ => Ok(vec![PhysicsGeometry2D::new(points.to_vec(), shape.radius)?]),
        }
    }
    pub fn attach(
        &self,
        world: &mut PhysicsWorld2D,
        body: PhysicsBodyHandle,
        density: f32,
    ) -> Result<Vec<PhysicsShapeHandle>> {
        let mut defs = Vec::new();
        for (i, &shape) in self.shapes.iter().enumerate() {
            defs.extend(
                Self::geometries(shape, self.vertices(i).unwrap())?
                    .into_iter()
                    .map(|g| (g, density)),
            );
        }
        world.create_shapes(body, &defs)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn authored_limits_and_unrestricted_vertex_edits_match_unity() -> Result<()> {
        let mut g = ShapeGroup2D::default();
        assert!(g.add_circle(Vec2::ZERO, 0.).is_err());
        assert!(g.add_capsule(Vec2::ZERO, Vec2::X, 0.00001).is_err());
        let c = g.add_capsule(Vec2::X, Vec2::X, 0.0000101)?;
        assert!(g.set_radius(c, 0.00001).is_err());
        assert_eq!(g.shape(c).unwrap().radius, 0.0000101);
        assert!(g.add_box(Vec2::ZERO, Vec2::splat(0.0025), 0., 0.).is_err());
        let b = g.add_box(Vec2::new(2., 3.), Vec2::new(4., 2.), 90., -1.)?;
        let expected = [
            Vec2::new(3., 1.),
            Vec2::new(3., 5.),
            Vec2::new(1., 5.),
            Vec2::new(1., 1.),
        ];
        assert!(
            g.vertices(b)
                .unwrap()
                .iter()
                .zip(expected)
                .all(|(a, b)| a.abs_diff_eq(b, 1e-6))
        );
        assert_eq!(g.shape(b).unwrap().radius, 0.);
        g.set_radius(b, 100.)?;
        assert!(g.set_radius(b, f32::NAN).is_err());
        assert_eq!(g.shape(b).unwrap().radius, 100.);
        g.set_radius(b, f32::NEG_INFINITY)?;
        assert_eq!(g.shape(b).unwrap().radius, 0.);
        assert!(
            g.add_polygon(vec![Vec2::ZERO, 0.0025 * Vec2::X, Vec2::Y])
                .is_err()
        );
        let repeated = vec![Vec2::ZERO, Vec2::Y, Vec2::X, Vec2::ZERO];
        let p = g.add_polygon(repeated.clone())?;
        assert_eq!(g.vertices(p), Some(repeated.as_slice()));
        assert!(g.add_polygon(vec![Vec2::ZERO; 9]).is_err());
        g.set_vertex(p, 1, Vec2::splat(f32::NAN))?;
        assert!(g.subset(p..p + 1)?.vertex(0, 1).unwrap().is_nan());
        assert!(g.set_vertex(p, 4, Vec2::ZERO).is_err());
        Ok(())
    }

    #[test]
    fn fixture_construction_preserves_authored_shapes_and_cooks_separate_geometry() -> Result<()> {
        let mut g = ShapeGroup2D::default();
        let o = Vec2::ZERO;
        let x = Vec2::X;
        let y = Vec2::Y;
        let concave = vec![o, 2. * x, (x + y) * 0.5, 2. * y];
        g.add_polygon(concave.clone())?;
        g.add_polygon(vec![5. * x, 6. * x, 7. * x])?;
        g.add_polygon(vec![o, x, 2. * x + y * 0.00001])?;
        g.add_edges(&[2. * x, 2. * x, 3. * x], 0.2)?;
        let shallow = vec![o, x - 0.001 * y, 2. * x, 2. * x + y, y];
        g.add_polygon(shallow)?;
        let mut w = PhysicsWorld2D::new();
        let b = w.create_default_body()?;
        let mut c = CustomCollider2D::new(&w, b, 1.)?;
        c.set_shapes(&mut w, &g)?;
        assert_eq!(c.shapes().vertices(0), Some(concave.as_slice()));
        let shapes: Vec<_> = c
            .handles
            .iter()
            .flatten()
            .map(|&h| w.shape_geometry(h))
            .collect::<Result<_>>()?;
        assert_eq!(shapes[0].vertices(), &[2. * x, 2. * y, o]);
        assert_eq!(shapes[1].vertices()[1], 0.5 * y);
        assert_eq!(shapes[2].vertices(), &[-Vec2::ONE, x - y, Vec2::ONE, y - x]);
        assert_eq!(shapes[3].vertices(), &[-0.5 * x, 0.5 * x]);
        assert_eq!(shapes[4].vertices(), &[0.5 * x, -0.5 * x]);
        assert_eq!(shapes[5].vertices(), &[2. * x, 2. * x + y, y, o]);
        Ok(())
    }

    #[test]
    fn shared_indices_and_inactive_adjacent_positions_survive_copy_and_range_edits() -> Result<()> {
        let mut g = ShapeGroup2D::default();
        g.add_circle(Vec2::ZERO, 1.)?;
        g.add_circle(Vec2::X, 1.)?;
        g.set_vertex(1, -1, Vec2::Y)?;
        g.set_vertex(0, 1, Vec2::NEG_X)?;
        assert_eq!(
            (g.vertex(0, 0), g.vertex(1, 0)),
            (Some(Vec2::Y), Some(Vec2::NEG_X))
        );
        assert!(g.set_vertex(0, -1, Vec2::ZERO).is_err());
        assert!(g.set_vertex(1, usize::MAX, Vec2::ZERO).is_err());
        let adj = [Vec2::new(4., 2.), Vec2::new(1., 8.)];
        let e = g.add_edges_with_adjacent(&[Vec2::ZERO, Vec2::X], -1., [false, true], adj)?;
        let raw = g.shape(e).unwrap();
        assert_eq!(raw.adjacent_positions(), adj);
        assert_eq!((raw.adjacent_start, raw.adjacent_end), (None, Some(adj[1])));
        assert!(
            g.set_adjacent_vertices(e, [false; 2], [Vec2::NAN, Vec2::ZERO])
                .is_err()
        );
        assert_eq!(g.shape(e).unwrap(), raw);
        assert!(g.set_adjacent_vertices(0, [false; 2], adj).is_err());
        let (s, v) = g.data();
        let copied = ShapeGroup2D::from_data(s, v)?;
        assert_eq!(
            copied
                .subset(e..e + 1)?
                .shape(0)
                .unwrap()
                .adjacent_positions(),
            adj
        );
        Ok(())
    }

    #[test]
    fn disk_contacts_use_adjacent_endpoint_regions_and_legacy_edge_skin() -> Result<()> {
        let mut w = PhysicsWorld2D::new();
        let owner = w.create_default_body()?;
        for enabled in [false, true] {
            for ghost_y in [0., 1., -1.] {
                let mut g = ShapeGroup2D::default();
                g.add_edges_with_adjacent(
                    &[Vec2::ZERO, Vec2::X],
                    0.05,
                    [enabled, false],
                    [Vec2::new(-1., ghost_y), Vec2::ZERO],
                )?;
                let handle = g.attach(&mut w, owner, 1.)?[0];
                let edge = w.shape_geometry(handle)?;
                for x in [-0.1, 0., 0.1] {
                    for y in [0.1, -0.1] {
                        let p = Vec2::new(x, y);
                        let disk = PhysicsGeometry2D::circle(p, 0.2)?;
                        let hit = edge.manifold(&disk);
                        let expected = !(enabled && x <= 0. && -x + ghost_y * y > 0.);
                        assert_eq!(hit.is_some(), expected, "{enabled} {ghost_y} {p}");
                        assert_eq!(disk.manifold(&edge).is_some(), expected);
                        if let Some(hit) = hit {
                            let nearest = Vec2::new(x.max(0.), 0.);
                            let normal = (p - nearest).normalize();
                            let point = (nearest + normal * 0.06 + p - normal * 0.2) * 0.5;
                            assert!(
                                hit.normal.abs_diff_eq(normal, 1e-5),
                                "{:?} vs {normal}",
                                hit.normal
                            );
                            assert!((hit.depth - (0.26 - p.distance(nearest))).abs() < 1e-5);
                            assert!(hit.points()[0].abs_diff_eq(point, 1e-5));
                        }
                    }
                }
                w.destroy_shape(handle)?;
            }
        }
        Ok(())
    }

    #[test]
    fn legacy_edge_face_contacts_include_separate_polygon_and_capsule_skin() -> Result<()> {
        let mut w = PhysicsWorld2D::new();
        let b = w.create_default_body()?;
        let mut g = ShapeGroup2D::default();
        g.add_edges(&[Vec2::ZERO, Vec2::X], 0.05)?;
        let handle = g.attach(&mut w, b, 0.)?[0];
        let edge = w.shape_geometry(handle)?;
        let square = PhysicsGeometry2D::rectangle(Vec2::splat(0.15))?
            .transformed(super::super::geometry::PhysicsPose2D::at(Vec2::splat(0.1)));
        let capsule = PhysicsGeometry2D::capsule(Vec2::new(0., 0.1), Vec2::new(0.2, 0.1), 0.1)?;
        for (target, depth, height) in [(square, 0.12, 0.), (capsule, 0.06, 0.03)] {
            let hit = edge.manifold(&target).unwrap();
            assert!(hit.normal.abs_diff_eq(Vec2::Y, 1e-5));
            assert!((hit.depth - depth).abs() < 1e-5);
            assert_eq!(hit.points().len(), 2);
            assert!(hit.points().iter().all(|p| (p.y - height).abs() < 1e-5));
        }
        Ok(())
    }

    #[test]
    fn legacy_edge_clips_tilted_box_to_segment_and_contact_skin() -> Result<()> {
        use super::super::geometry::PhysicsPose2D;
        let mut world = PhysicsWorld2D::new();
        let body = world.create_default_body()?;
        let mut group = ShapeGroup2D::default();
        group.add_edges(&[Vec2::ZERO, Vec2::X], 0.)?;
        let handle = group.attach(&mut world, body, 0.)?[0];
        let edge = world.shape_geometry(handle)?;
        let rectangle = PhysicsGeometry2D::rectangle(Vec2::new(0.135, 0.09))?;
        // Unity 6000.5.11f1, frozen body, one 0.001 s simulation step.
        for (x, y, angle, expected) in [
            (0.5, 0.06, 0.08, &[[0.3726, -0.0203], [0.6418, -0.0095]][..]),
            (
                0.5,
                0.095,
                -0.08,
                &[[0.3582, 0.0080], [0.6274, -0.0028]][..],
            ),
            (0.5, 0.117, 0.08, &[[0.3726, 0.0082]][..]),
            (0.94, 0.06, 0.08, &[[0.8126, -0.0203], [1., -0.0127]][..]),
            (0.94, 0.095, -0.08, &[[1., 0.], [0.7976, 0.0080]][..]),
        ] {
            let target = rectangle.transformed(PhysicsPose2D {
                position: Vec2::new(x, y),
                radians: angle,
            });
            for hit in [edge.manifold(&target), target.manifold(&edge)] {
                let hit = hit.unwrap();
                assert_eq!(
                    hit.points().len(),
                    expected.len(),
                    "{x} {y} {angle} {hit:?}"
                );
                for &point in expected {
                    assert!(
                        hit.points()
                            .iter()
                            .any(|p| p.abs_diff_eq(Vec2::from_array(point), 0.0001)),
                        "{x} {y} {angle} {hit:?}"
                    );
                }
            }
        }
        Ok(())
    }

    #[test]
    fn adjacent_edge_selects_or_excludes_box_contact_at_shared_vertex() -> Result<()> {
        use super::super::geometry::PhysicsPose2D;
        let mut world = PhysicsWorld2D::new();
        let body = world.create_default_body()?;
        let rectangle = PhysicsGeometry2D::rectangle(Vec2::new(0.135, 0.09))?;
        for (center, angle, neighbor, expected_count, expected_depth) in [
            (
                Vec2::new(0.02165947, 0.007217837),
                4.753928,
                2.0056274,
                2,
                0.1488,
            ),
            (
                Vec2::new(-0.14123265, 0.06924925),
                5.454172,
                3.3101583,
                1,
                0.0044,
            ),
            (
                Vec2::new(-0.025260117, -0.018878222),
                2.2052503,
                3.0766726,
                0,
                0.,
            ),
        ] {
            let mut group = ShapeGroup2D::default();
            group.add_edges_with_adjacent(
                &[Vec2::ZERO, Vec2::X],
                0.,
                [true, false],
                [Vec2::from_angle(neighbor), Vec2::ZERO],
            )?;
            let handle = group.attach(&mut world, body, 0.)?[0];
            let edge = world.shape_geometry(handle)?;
            let target = rectangle.transformed(PhysicsPose2D {
                position: center,
                radians: angle,
            });
            for (hit, sign) in [(edge.manifold(&target), 1.), (target.manifold(&edge), -1.)] {
                assert_eq!(hit.as_ref().map_or(0, |h| h.points().len()), expected_count);
                if let Some(hit) = hit {
                    assert!(hit.normal.abs_diff_eq(sign * Vec2::Y, 1e-5));
                    assert!((hit.depth - expected_depth).abs() < 0.0001);
                }
            }
            world.destroy_shape(handle)?;
        }
        Ok(())
    }

    #[test]
    fn changing_geometry_preserves_indices_and_attaches_segments() -> Result<()> {
        let mut group = ShapeGroup2D::with_capacity(2, 8);
        group.add_circle(Vec2::ZERO, 0.5)?;
        group.add_edges(&[Vec2::ZERO, Vec2::X, Vec2::Y], 0.1)?;
        group.set_adjacent(1, Some(Vec2::NEG_X), None)?;
        group.set_vertex(1, 1, Vec2::ZERO)?;
        assert_eq!(group.vertex(1, 1), Some(Vec2::ZERO));
        group.set_vertex(1, 1, Vec2::X)?;
        let copy = group.clone();
        group.append(&copy);
        group.remove(0)?;
        assert_eq!(group.shape(2).unwrap().first_vertex, 4);
        assert_eq!(group.vertex(0, 1), Some(Vec2::X));
        let mut world = PhysicsWorld2D::new();
        let body = world.create_body(Default::default(), Default::default())?;
        assert_eq!(group.attach(&mut world, body, 1.)?.len(), 5);
        assert_eq!(copy.data().0.len(), 2);
        Ok(())
    }
}

impl ShapeGroup2D {
    fn descriptor_vertices(shape: ShapeDescriptor2D, vertices: &[Vec2]) -> Result<&[Vec2]> {
        let count_ok = match shape.kind {
            ShapeKind2D::Circle => shape.vertex_count == 1,
            ShapeKind2D::Capsule => shape.vertex_count == 2,
            ShapeKind2D::Polygon => (3..=8).contains(&shape.vertex_count),
            ShapeKind2D::Edges => shape.vertex_count >= 2,
        };
        ensure!(count_ok, "Invalid shape vertex count");
        ensure!(
            shape.radius.is_finite() && shape.radius >= 0.,
            "Invalid descriptor radius"
        );
        ensure!(
            shape.adjacent_positions().iter().all(|p| p.is_finite()),
            "Invalid adjacent vertices"
        );
        let end = shape
            .first_vertex
            .checked_add(shape.vertex_count)
            .context("Vertex range overflow")?;
        vertices
            .get(shape.first_vertex..end)
            .context("Invalid source vertex range")
    }

    pub fn from_data(shapes: &[ShapeDescriptor2D], vertices: &[Vec2]) -> Result<Self> {
        let mut group = Self::with_capacity(shapes.len(), vertices.len());
        for &shape in shapes {
            let points = Self::descriptor_vertices(shape, vertices)?;
            let first_vertex = group.vertices.len();
            group.vertices.extend_from_slice(points);
            group.shapes.push(ShapeDescriptor2D {
                first_vertex,
                ..shape
            });
        }
        Ok(group)
    }

    pub fn subset(&self, range: std::ops::Range<usize>) -> Result<Self> {
        let shapes = self.shapes.get(range).context("Invalid shape range")?;
        let mut group = Self::default();
        for shape in shapes {
            let first_vertex = group.vertices.len();
            group.vertices.extend_from_slice(
                &self.vertices[shape.first_vertex..shape.first_vertex + shape.vertex_count],
            );
            group.shapes.push(ShapeDescriptor2D {
                first_vertex,
                ..*shape
            });
        }
        Ok(group)
    }
}

/// A range-editable set of fixtures on a body. Other fixtures on the same body stay independent.
pub struct CustomCollider2D {
    body: PhysicsBodyHandle,
    density: f32,
    shapes: ShapeGroup2D,
    handles: Vec<Vec<PhysicsShapeHandle>>,
}
impl CustomCollider2D {
    pub fn new(world: &PhysicsWorld2D, body: PhysicsBodyHandle, density: f32) -> Result<Self> {
        ensure!(
            world.contains(body) && density.is_finite() && density >= 0.0,
            "Invalid custom collider body or density"
        );
        Ok(Self {
            body,
            density,
            shapes: ShapeGroup2D::default(),
            handles: Vec::new(),
        })
    }
    pub fn shapes(&self) -> &ShapeGroup2D {
        &self.shapes
    }
    /// Descriptor and vertex buffers as returned by the group overload of GetCustomShapes.
    /// The buffer includes padding through the beginning of the next descriptor.
    pub fn custom_shape_data(
        &self,
        range: std::ops::Range<usize>,
    ) -> Result<(Vec<ShapeDescriptor2D>, Vec<Vec2>)> {
        let descriptors = self
            .shapes
            .shapes
            .get(range.clone())
            .context("Invalid shape range")?;
        let Some(first) = descriptors.first() else {
            return Ok((Vec::new(), Vec::new()));
        };
        let start = first.first_vertex;
        let end = self.vertex_boundary(range.end);
        let rebase = if range.start == 0 { 0 } else { start };
        let descriptors = descriptors
            .iter()
            .map(|s| ShapeDescriptor2D {
                first_vertex: s.first_vertex - rebase,
                ..*s
            })
            .collect();
        // Keep the original prefix when indices are absolute. A subrange
        // starts at its first live vertex and uses relative indices.
        Ok((descriptors, self.shapes.vertices[rebase..end].to_vec()))
    }

    fn vertex_boundary(&self, shape: usize) -> usize {
        self.shapes
            .shape(shape)
            .map_or(self.shapes.vertices.len(), |s| s.first_vertex)
    }

    pub fn replace_range(
        &mut self,
        world: &mut PhysicsWorld2D,
        range: std::ops::Range<usize>,
        replacement: &ShapeGroup2D,
    ) -> Result<()> {
        ensure!(world.contains(self.body), "Stale or foreign body");
        let removed = self
            .handles
            .get(range.clone())
            .context("Invalid shape range")?
            .iter()
            .flatten()
            .copied()
            .collect::<Vec<_>>();
        let merged = if range.start == 0 && range.end == self.handles.len() {
            replacement.clone()
        } else {
            let mut merged = self.shapes.clone();
            let start = self.vertex_boundary(range.start);
            let end = self.vertex_boundary(range.end);
            merged
                .vertices
                .splice(start..end, replacement.vertices.iter().copied());
            for s in &mut merged.shapes[range.end..] {
                s.first_vertex = s.first_vertex - (end - start) + replacement.vertices.len();
            }
            merged.shapes.splice(
                range.clone(),
                replacement.shapes.iter().map(|s| ShapeDescriptor2D {
                    first_vertex: start + s.first_vertex,
                    ..*s
                }),
            );
            merged
        };
        self.install_range(world, range, replacement, &removed, merged)
    }

    fn install_range(
        &mut self,
        world: &mut PhysicsWorld2D,
        range: std::ops::Range<usize>,
        replacement: &ShapeGroup2D,
        removed: &[PhysicsShapeHandle],
        merged: ShapeGroup2D,
    ) -> Result<()> {
        let fresh = replacement.attach(world, self.body, self.density)?;
        if let Err(error) = world.destroy_shapes(removed) {
            world.destroy_shapes(&fresh)?;
            return Err(error);
        }
        let mut flat = fresh.into_iter();
        let grouped = replacement.shapes.iter().map(|s| {
            let count = if s.kind == ShapeKind2D::Edges {
                s.vertex_count - 1
            } else {
                1
            };
            flat.by_ref().take(count).collect()
        });
        self.handles.splice(range, grouped);
        self.shapes = merged;
        Ok(())
    }
    pub fn set_shapes(&mut self, world: &mut PhysicsWorld2D, group: &ShapeGroup2D) -> Result<()> {
        Self::validate_source(&group.shapes, &group.vertices)?;
        self.replace_range(world, 0..self.handles.len(), group)
    }
    fn group_from_buffers(shapes: &[ShapeDescriptor2D], vertices: &[Vec2]) -> Result<ShapeGroup2D> {
        ensure!(
            !shapes.is_empty() && !vertices.is_empty(),
            "Empty custom collider input buffer"
        );
        Self::validate_source(shapes, vertices)?;
        Ok(ShapeGroup2D {
            shapes: shapes.to_vec(),
            vertices: vertices.to_vec(),
        })
    }

    fn validate_source(shapes: &[ShapeDescriptor2D], vertices: &[Vec2]) -> Result<()> {
        let mut previous_end = 0;
        for &shape in shapes {
            ensure!(
                shape.first_vertex >= previous_end,
                "Overlapping or unordered shape vertices"
            );
            let points = ShapeGroup2D::descriptor_vertices(shape, vertices)?;
            previous_end = shape.first_vertex + points.len();
            ensure!(
                points.iter().all(|v| v.is_finite()),
                "Nonfinite fixture vertex"
            );
            group_radius(shape.kind, shape.radius)?;
        }
        Ok(())
    }

    pub fn set_shapes_from_data(
        &mut self,
        world: &mut PhysicsWorld2D,
        shapes: &[ShapeDescriptor2D],
        vertices: &[Vec2],
    ) -> Result<()> {
        self.set_shapes(world, &Self::group_from_buffers(shapes, vertices)?)
    }

    pub fn set_shape_from_data(
        &mut self,
        world: &mut PhysicsWorld2D,
        shapes: &[ShapeDescriptor2D],
        vertices: &[Vec2],
        source: usize,
        destination: usize,
    ) -> Result<()> {
        ensure!(world.contains(self.body), "Stale or foreign body");
        Self::validate_source(shapes, vertices)?;
        let &input = shapes.get(source).context("Invalid source index")?;
        let old = self
            .shapes
            .shape(destination)
            .context("Invalid destination index")?;
        let replacement = ShapeGroup2D::from_data(&[input], vertices)?;
        let mut merged = self.shapes.clone();
        // Only the destination slot and its trailing padding may be overwritten.
        let capacity = self.vertex_boundary(destination + 1) - old.first_vertex;
        let overwritten = capacity.min(input.vertex_count);
        merged.vertices.splice(
            old.first_vertex..old.first_vertex + overwritten,
            replacement.vertices.iter().copied(),
        );
        merged.shapes[destination] = ShapeDescriptor2D {
            first_vertex: old.first_vertex,
            ..input
        };
        for s in &mut merged.shapes[destination + 1..] {
            s.first_vertex += input.vertex_count - overwritten;
        }
        let removed = self.handles[destination].clone();
        self.install_range(
            world,
            destination..destination + 1,
            &replacement,
            &removed,
            merged,
        )
    }

    pub fn clear_range(
        &mut self,
        world: &mut PhysicsWorld2D,
        range: std::ops::Range<usize>,
    ) -> Result<()> {
        self.replace_range(world, range, &ShapeGroup2D::default())
    }
    pub fn set_shape(
        &mut self,
        world: &mut PhysicsWorld2D,
        destination: usize,
        group: &ShapeGroup2D,
        source: usize,
    ) -> Result<()> {
        self.set_shape_from_data(world, &group.shapes, &group.vertices, source, destination)
    }
}
#[cfg(test)]
mod custom_tests {
    use super::*;
    #[test]
    fn both_replacement_overloads_match_unity_padded_buffers() -> Result<()> {
        let mut world = PhysicsWorld2D::new();
        let body = world.create_default_body()?;
        let mut collider = CustomCollider2D::new(&world, body, 1.)?;
        let mut base = ShapeGroup2D::default();
        base.add_circle(Vec2::new(1., 2.), 1.)?;
        base.add_box(Vec2::new(5., 6.), Vec2::new(2., 4.), 0., 0.)?;
        base.add_edges_with_adjacent(
            &[Vec2::ZERO, Vec2::X, Vec2::Y],
            0.1,
            [true, false],
            [Vec2::NEG_X, Vec2::new(8., 9.)],
        )?;
        let mut source = base.clone();
        for point in &mut source.vertices {
            *point += Vec2::new(30., -15.);
        }
        // Unity 6000.5.11f1: prefix, gap, source, destination, three (start,count)
        // pairs, total capacity, then only coordinates referenced by descriptors.
        let rows = include_str!("world/testdata/unity_custom_replacements.txt");
        assert_eq!(rows.lines().count(), 252);
        for row in rows.lines() {
            let mut fields = row.split_whitespace();
            let mut index = || fields.next().unwrap().parse::<usize>().unwrap();
            let [lead, gap, src, dst] = std::array::from_fn(|_| index());
            let expected = [(); 3].map(|_| (index(), index()));
            let capacity = index();
            let coords: Vec<_> = fields.map(|v| v.parse::<f32>().unwrap()).collect();
            let mut shapes = base.shapes.clone();
            let mut points = vec![Vec2::splat(99.); lead + gap * 3 + base.vertices.len()];
            for (i, d) in shapes.iter_mut().enumerate() {
                let old = d.first_vertex;
                d.first_vertex += lead + i * gap;
                points[d.first_vertex..d.first_vertex + d.vertex_count]
                    .copy_from_slice(&base.vertices[old..old + d.vertex_count]);
            }
            for buffers in [true, false] {
                collider.set_shapes_from_data(&mut world, &shapes, &points)?;
                if buffers {
                    collider.set_shape_from_data(
                        &mut world,
                        &source.shapes,
                        &source.vertices,
                        src,
                        dst,
                    )?;
                } else {
                    collider.set_shape(&mut world, dst, &source, src)?;
                }
                let (actual, vertices) = collider.custom_shape_data(0..3)?;
                assert_eq!(vertices.len(), capacity, "{row}");
                let mut live = Vec::new();
                for (d, (start, count)) in actual.iter().zip(expected) {
                    assert_eq!((d.first_vertex, d.vertex_count), (start, count), "{row}");
                    for point in &vertices[start..start + count] {
                        live.extend(point.to_array());
                    }
                }
                assert_eq!(live, coords, "{row}");
            }
        }
        Ok(())
    }

    #[test]
    fn replacement_round_trips_absolute_indices_with_leading_padding() -> Result<()> {
        let mut world = PhysicsWorld2D::new();
        let body = world.create_default_body()?;
        let mut collider = CustomCollider2D::new(&world, body, 1.)?;
        let mut group = ShapeGroup2D::default();
        group.add_circle(Vec2::ZERO, 1.)?;
        group.add_circle(Vec2::X, 0.5)?;
        let mut desc = group.data().0.to_vec();
        for shape in &mut desc {
            shape.first_vertex += 2;
        }
        let points = [Vec2::splat(7.), Vec2::splat(9.), Vec2::ZERO, Vec2::X];
        let mut source = ShapeGroup2D::default();
        source.add_circle(Vec2::Y, 1.)?;
        source.add_capsule(Vec2::ZERO, Vec2::Y, 0.5)?;
        for buffers in [false, true] {
            collider.set_shapes_from_data(&mut world, &desc, &points)?;
            if buffers {
                let (s, v) = source.data();
                collider.set_shape_from_data(&mut world, s, v, 1, 0)?;
            } else {
                collider.set_shape(&mut world, 0, &source, 1)?;
            }
            let (s, v) = collider.custom_shape_data(0..2)?;
            assert_eq!(s[0].first_vertex, 2);
            assert_eq!(s[1].first_vertex, 4);
            assert_eq!(v, [points[0], points[1], Vec2::ZERO, Vec2::Y, Vec2::X]);
            collider.set_shapes_from_data(&mut world, &s, &v)?;
            assert_eq!(collider.custom_shape_data(0..2)?, (s, v));
            assert_eq!(collider.custom_shape_data(1..2)?.1, [Vec2::X]);
        }
        Ok(())
    }
    #[test]
    fn collider_buffer_replacement_validates_the_whole_source_and_retains_unused_metadata()
    -> Result<()> {
        let mut world = PhysicsWorld2D::new();
        let body = world.create_default_body()?;
        let mut collider = CustomCollider2D::new(&world, body, 1.)?;
        let mut group = ShapeGroup2D::default();
        group.add_circle(Vec2::ZERO, 1.)?;
        group.add_circle(Vec2::X, 0.5)?;
        let (descriptors, _) = group.data();
        let mut desc = descriptors.to_vec();
        desc[1].first_vertex = 2;
        desc[1].assign_adjacent([true, false], [Vec2::X, Vec2::Y]);
        let points = [Vec2::ZERO, Vec2::splat(8.), Vec2::Y, Vec2::splat(f32::NAN)];
        collider.set_shapes_from_data(&mut world, &desc, &points)?;
        assert_eq!(collider.shapes().data().1.len(), 4);
        assert_eq!(collider.shapes().shape(1), Some(desc[1]));
        assert_eq!(collider.shapes().vertex(1, 0), Some(Vec2::Y));
        collider.set_shape_from_data(&mut world, &desc, &points, 1, 0)?;
        assert_eq!(collider.shapes().vertex(0, 0), Some(Vec2::Y));
        assert_eq!(collider.shapes().data().1.len(), 4);
        assert_eq!(collider.shapes().shape(1).unwrap().first_vertex, 2);
        assert_eq!(collider.shapes().data().1[1], Vec2::splat(8.));
        let (read_shapes, read_vertices) = collider.custom_shape_data(1..2)?;
        assert_eq!(read_shapes[0].first_vertex, 0);
        assert_eq!(read_vertices[0], Vec2::Y);
        assert!(read_vertices[1].is_nan());
        let prior = world.shapes(body)?;
        desc.swap(0, 1);
        assert!(
            collider
                .set_shapes_from_data(&mut world, &desc, &points)
                .is_err()
        );
        desc.swap(0, 1);
        desc[1].radius = 0.;
        assert!(
            collider
                .set_shape_from_data(&mut world, &desc, &points, 0, 0)
                .is_err()
        );
        assert!(
            collider
                .set_shapes_from_data(&mut world, &[], &points)
                .is_err()
        );
        assert_eq!(world.shapes(body)?, prior);
        collider.clear_range(&mut world, 0..1)?;
        assert_eq!(collider.shapes().data().1.len(), 2);
        assert_eq!(collider.shapes().shape(0).unwrap().first_vertex, 0);
        collider.set_shapes(&mut world, &ShapeGroup2D::default())?;
        assert!(world.shapes(body)?.is_empty());
        Ok(())
    }

    #[test]
    fn single_shape_reuses_reserved_vertices_before_shifting_later_descriptors() -> Result<()> {
        let mut world = PhysicsWorld2D::new();
        let body = world.create_default_body()?;
        let mut collider = CustomCollider2D::new(&world, body, 1.)?;
        let mut group = ShapeGroup2D::default();
        group.add_circle(Vec2::ZERO, 1.)?;
        group.add_box(Vec2::ZERO, Vec2::splat(2.), 0., 0.)?;
        group.add_circle(Vec2::Y, 0.5)?;
        collider.set_shapes(&mut world, &group)?;
        let original = group.data().1.to_vec();
        collider.set_shape(&mut world, 1, &group, 0)?;
        assert_eq!(&collider.shapes().data().1[2..], &original[2..]);
        assert_eq!(collider.shapes().shape(2).unwrap().first_vertex, 5);
        collider.set_shape(&mut world, 1, &group, 1)?;
        assert_eq!(collider.shapes().data(), group.data());
        collider.set_shape(&mut world, 0, &group, 1)?;
        assert_eq!(collider.shapes().shape(1).unwrap().first_vertex, 4);
        assert_eq!(collider.shapes().shape(2).unwrap().first_vertex, 8);
        Ok(())
    }

    #[test]
    fn range_edits_preserve_unrelated_fixtures_and_foreign_world_rejected() -> Result<()> {
        let mut w = PhysicsWorld2D::new();
        let body = w.create_body(Default::default(), Default::default())?;
        let other = w.create_shape(body, PhysicsGeometry2D::circle(Vec2::Y, 1.)?, 1.)?;
        let mut c = CustomCollider2D::new(&w, body, 2.)?;
        let mut shapes = ShapeGroup2D::default();
        shapes.add_edges(&[Vec2::ZERO, Vec2::X, Vec2::Y], 0.)?;
        shapes.add_circle(Vec2::ONE, 0.5)?;
        c.set_shapes(&mut w, &shapes)?;
        assert_eq!(w.shapes(body)?.len(), 4);
        c.set_shape(&mut w, 0, &shapes, 1)?;
        assert_eq!(w.shapes(body)?.len(), 3);
        assert!(c.clear_range(&mut PhysicsWorld2D::new(), 0..1).is_err());
        assert!(c.clear_range(&mut w, 1..3).is_err());
        assert_eq!(c.shapes().data().0.len(), 2);
        c.clear_range(&mut w, 0..2)?;
        assert_eq!(w.shapes(body)?, [other]);
        Ok(())
    }
}
