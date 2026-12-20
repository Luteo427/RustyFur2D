use super::*;
use crate::physics::composition::{intersect, subtract};

impl PhysicsQuery2D {
    /// Default angular resolution for rounded Collider2D meshes is six degrees.
    pub fn create_mesh(
        &self,
        key: ColliderKey2D,
        position: bool,
        rotation: bool,
    ) -> Option<ColliderMesh2D> {
        self.create_mesh_with_triangulation(key, position, rotation, true)
    }

    pub fn create_mesh_with_triangulation(
        &self,
        key: ColliderKey2D,
        position: bool,
        rotation: bool,
        delaunay: bool,
    ) -> Option<ColliderMesh2D> {
        self.component_mesh_with_triangulation(key, position, rotation, 60, delaunay)
    }
}

impl ColliderMesh2D {
    /// Triangulate each region only once. The existing surface is disjoint,
    /// so only the incoming polygon needs clipping against earlier pieces.
    pub(super) fn append_union(&mut self, parts: &[ConvexShape], segments: usize, delaunay: bool) {
        let mut filled = Vec::<(Vec<Vec2>, Vec2, Vec2)>::new();
        let mut chain = Vec::new();
        for part in parts {
            let (core, radius) = part.core();
            let outline = if core.len() == 2 && radius == 0. {
                if chain.last() != Some(&core[0]) {
                    chain.clear();
                    chain.push(core[0]);
                }
                chain.push(core[1]);
                if chain.len() < 4 || chain.first() != chain.last() {
                    continue;
                }
                crate::physics::paths::convex_hull(std::mem::take(&mut chain))
            } else {
                chain.clear();
                part.mesh_outline(segments)
            };
            if outline.len() < 3 {
                continue;
            }
            let bounds = |points: &[Vec2]| {
                points.iter().fold(
                    (Vec2::splat(f32::INFINITY), Vec2::splat(f32::NEG_INFINITY)),
                    |(lo, hi), &p| (lo.min(p), hi.max(p)),
                )
            };
            let (lo, hi) = bounds(&outline);
            let mut pieces = vec![outline];
            for (prev, a, b) in &filled {
                if hi.cmple(*a).any() || lo.cmpge(*b).any() {
                    continue;
                }
                let mut remainder = Vec::new();
                for piece in pieces {
                    if intersect(piece.clone(), prev).is_empty() {
                        remainder.push(piece);
                    } else {
                        remainder.extend(subtract(piece, prev));
                    }
                }
                pieces = remainder;
                if pieces.is_empty() {
                    break;
                }
            }
            for p in pieces {
                let (a, b) = bounds(&p);
                filled.push((p, a, b));
            }
        }
        let mut triangles = Vec::new();
        for (points, _, _) in filled {
            let points = crate::physics::paths::convex_hull(points);
            if points.len() < 3 {
                continue;
            }
            triangles.extend(points[1..].windows(2).map(|p| [points[0], p[0], p[1]]));
        }
        if delaunay {
            crate::polygon::refine_delaunay(&mut triangles);
        }
        let mut indices = HashMap::new();
        for t in triangles {
            let ids = t.map(|p| {
                let key = p.to_array().map(|x| if x == 0. { 0 } else { x.to_bits() });
                *indices.entry(key).or_insert_with(|| {
                    let i = self.vertices.len();
                    self.vertices.push(p);
                    i
                })
            });
            self.triangles.push(ids);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn rect(x: f32, y: f32, size: f32) -> PolygonCollider2D {
        let a = Vec2::new(x, y);
        PolygonCollider2D {
            points: vec![
                a,
                a + Vec2::X * size,
                a + Vec2::splat(size),
                a + Vec2::Y * size,
            ],
            ..Default::default()
        }
    }
    fn area(mesh: &ColliderMesh2D) -> f32 {
        mesh.triangles
            .iter()
            .map(|&ids| {
                let [a, b, c] = ids.map(|i| mesh.vertices[i]);
                let signed = (b - a).perp_dot(c - a);
                assert!(signed < 0.);
                -0.5 * signed
            })
            .sum()
    }
    #[test]
    fn meshes_merge_compound_overlaps_and_keep_polygon_holes() {
        for (x, y, size, union, xor) in [
            (0., 0., 2., 4., 0.),
            (1., 0., 2., 6., 4.),
            (0.5, 0.5, 1., 4., 3.),
            (2., 0., 2., 8., 8.),
            (3., 0., 2., 8., 8.),
        ] {
            let mut world = World::new();
            let mut a = rect(0., 0., 2.);
            let b = rect(x, y, size);
            let compound = world.spawn((
                Transform::default(),
                CompoundCollider2D {
                    polygons: vec![a.clone(), b.clone()],
                    ..Default::default()
                },
            ));
            a.extra_paths.push(b.points);
            let polygon = world.spawn((Transform::default(), a));
            let q = PhysicsQuery2D::new(&world);
            for (kind, entity, expected) in [
                (ColliderKind2D::Compound, compound, union),
                (ColliderKind2D::Polygon, polygon, xor),
            ] {
                for d in [false, true] {
                    let mesh = q.create_mesh_with_triangulation(
                        ColliderKey2D { kind, entity },
                        true,
                        true,
                        d,
                    );
                    assert_eq!(
                        mesh.as_ref().map_or(0., area),
                        expected,
                        "{kind:?} {x} {y} {size}"
                    );
                }
            }
        }
    }
    #[test]
    fn rounded_edge_areas_match_native_meshes() {
        for (points, expected) in [
            (vec![Vec2::ZERO, Vec2::X], [0.23135854, 0.43135834]),
            (
                vec![Vec2::ZERO, Vec2::X, Vec2::ONE],
                [0.42919797, 1.02919877],
            ),
            (
                vec![Vec2::ZERO, Vec2::X, Vec2::ONE, Vec2::Y, Vec2::ZERO],
                [1.43135846, 7.03135846],
            ),
        ] {
            for (scale, target) in [Vec2::ONE, Vec2::new(2., 3.)].into_iter().zip(expected) {
                let mut w = World::new();
                let entity = w.spawn((
                    Transform {
                        scale: scale.extend(1.),
                        ..Default::default()
                    },
                    EdgeCollider2D {
                        points: points.clone(),
                        radius: 0.1,
                    },
                ));
                for delaunay in [true, false] {
                    let mesh = PhysicsQuery2D::new(&w)
                        .create_mesh_with_triangulation(
                            ColliderKey2D {
                                entity,
                                kind: ColliderKind2D::Edge,
                            },
                            true,
                            true,
                            delaunay,
                        )
                        .unwrap();
                    let actual = area(&mesh);
                    assert!((actual - target).abs() < 0.00002, "{actual} vs {target}");
                }
            }
        }
    }
    #[test]
    fn default_circle_mesh_matches_native_signed_area() {
        let mut w = World::new();
        let e = w.spawn((
            Transform::default(),
            CircleCollider2D {
                radius: 1.,
                offset: Vec2::ZERO,
            },
        ));
        let q = PhysicsQuery2D::new(&w);
        let mesh = q
            .create_mesh(
                ColliderKey2D {
                    entity: e,
                    kind: ColliderKind2D::Circle,
                },
                true,
                true,
            )
            .unwrap();
        assert_eq!((mesh.vertices.len(), mesh.triangles.len()), (61, 59));
        assert!((area(&mesh) - 3.1358538).abs() < 2e-6);
    }
}
