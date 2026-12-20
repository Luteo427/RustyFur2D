use super::{
    composition::{ComposeOperation, PhysicsComposer2D},
    geometry::PhysicsGeometry2D,
    ColliderKey2D, ColliderKind2D,
};
use crate::{
    components::{Collider2D, EdgeCollider2D, PolygonCollider2D, Transform},
    object_components::CompoundCollider2D,
};
use anyhow::{ensure, Context, Result};
use glam::Vec2;
use hecs::{Entity, World};

/// Editable source data retained when a child collider is folded into its parent.
#[derive(Clone)]
pub struct CompositeSource2D {
    pub owner: Entity,
    pub box_collider: Option<Collider2D>,
    pub polygon: Option<PolygonCollider2D>,
    pub edge: Option<EdgeCollider2D>,
}
#[derive(Clone, Default)]
pub struct CompositePaths2D {
    paths: Vec<Vec<Vec2>>,
    polygons: Vec<(usize, PolygonCollider2D)>,
    edges: Vec<(usize, EdgeCollider2D)>,
}
impl CompositePaths2D {
    pub fn path_count(&self) -> usize {
        self.paths.len()
    }
    pub fn path(&self, index: usize) -> Option<&[Vec2]> {
        self.paths.get(index).map(Vec::as_slice)
    }
    pub fn path_point_count(&self, index: usize) -> Option<usize> {
        Some(self.path(index)?.len())
    }
    pub fn copy_path(&self, index: usize, out: &mut [Vec2]) -> Option<usize> {
        let path = self.path(index)?;
        let n = path.len().min(out.len());
        out[..n].copy_from_slice(&path[..n]);
        Some(n)
    }
    pub fn path_in<A: allocator_api2::alloc::Allocator>(
        &self,
        index: usize,
        allocator: A,
    ) -> Option<allocator_api2::vec::Vec<Vec2, A>> {
        let mut out = allocator_api2::vec::Vec::new_in(allocator);
        out.extend_from_slice(self.path(index)?);
        Some(out)
    }
}
pub fn composited_colliders(world: &World, owner: Entity) -> Vec<ColliderKey2D> {
    let mut keys = vec![];
    for (entity, s) in world
        .query::<&CompositeSource2D>()
        .without::<&crate::motion::InactiveSceneObject>()
        .iter()
        .filter(|(_, s)| s.owner == owner)
    {
        for (kind, exists) in [
            (ColliderKind2D::Box, s.box_collider.is_some()),
            (ColliderKind2D::Polygon, s.polygon.is_some()),
            (ColliderKind2D::Edge, s.edge.is_some()),
        ] {
            if exists {
                keys.push(ColliderKey2D { entity, kind });
            }
        }
    }
    keys.sort_unstable();
    keys
}
pub fn composited_colliders_in<A: allocator_api2::alloc::Allocator>(
    world: &World,
    owner: Entity,
    allocator: A,
) -> allocator_api2::vec::Vec<ColliderKey2D, A> {
    let mut out = allocator_api2::vec::Vec::new_in(allocator);
    out.extend(composited_colliders(world, owner));
    out
}
fn retire<T: PartialEq>(current: &mut Vec<T>, owned: Vec<(usize, T)>) {
    for (index, value) in owned.into_iter().rev() {
        if current.get(index) == Some(&value) {
            current.remove(index);
        } else if let Some(i) = current.iter().rposition(|v| v == &value) {
            current.remove(i);
        }
    }
}
pub fn generate_composite_geometry(world: &mut World, owner: Entity) -> Result<()> {
    let owner_matrix = world.get::<&Transform>(owner)?.matrix();
    ensure!(
        owner_matrix.determinant().abs() > f32::EPSILON,
        "Degenerate composite transform"
    );
    let inverse = owner_matrix.inverse();
    let mut composer = PhysicsComposer2D::default();
    let mut edges = Vec::new();
    for key in composited_colliders(world, owner) {
        let source = world.get::<&CompositeSource2D>(key.entity)?;
        let t = *world.get::<&Transform>(key.entity)?;
        let matrix = inverse * t.matrix();
        let map = |v: Vec2| matrix.transform_point3(v.extend(0.)).truncate();
        let parts = match key.kind {
            ColliderKind2D::Box => {
                let h = source
                    .box_collider
                    .context("Missing composite box")?
                    .half_extents;
                let follow = world
                    .get::<&super::CollisionSettings2D>(key.entity)
                    .is_ok_and(|s| s.follow_rotation);
                let poly = [-h, Vec2::new(h.x, -h.y), h, Vec2::new(-h.x, h.y)].map(|v| {
                    if follow {
                        map(v)
                    } else {
                        inverse
                            .transform_point3(t.position + v.extend(0.))
                            .truncate()
                    }
                });
                vec![poly.to_vec()]
            }
            ColliderKind2D::Polygon => source
                .polygon
                .as_ref()
                .unwrap()
                .convex_paths()?
                .into_iter()
                .map(|p| p.into_iter().map(map).collect())
                .collect(),
            ColliderKind2D::Edge => {
                let edge = EdgeCollider2D {
                    radius: 0.,
                    points: source
                        .edge
                        .as_ref()
                        .unwrap()
                        .points
                        .iter()
                        .copied()
                        .map(map)
                        .collect(),
                };
                edge.validate()?;
                edges.push(edge);
                continue;
            }
            _ => continue,
        };
        for part in parts {
            let pieces =
                PhysicsGeometry2D::polygons_from_contour(&part, Default::default(), Vec2::ONE, 0.)?;
            composer.add_layer_group(ComposeOperation::Union, pieces);
        }
    }
    let contours = composer.chain_contours(8, Vec2::ONE)?;
    let mut paths: Vec<_> = contours
        .loops
        .iter()
        .map(|r| contours.vertices[r.clone()].to_vec())
        .collect();
    paths.extend(edges.iter().map(|e| e.points.clone()));
    let polygons: Vec<_> = composer
        .polygons(8)?
        .into_iter()
        .map(|g| PolygonCollider2D {
            points: g.vertices().to_vec(),
            ..Default::default()
        })
        .collect();
    let mut compound = world
        .get::<&CompoundCollider2D>(owner)
        .map(|c| (*c).clone())
        .unwrap_or_default();
    if let Ok(old) = world.get::<&CompositePaths2D>(owner) {
        retire(&mut compound.polygons, old.polygons.clone());
        retire(&mut compound.edges, old.edges.clone());
    }
    let mut publication = CompositePaths2D {
        paths,
        ..Default::default()
    };
    for p in polygons {
        publication
            .polygons
            .push((compound.polygons.len(), p.clone()));
        compound.polygons.push(p);
    }
    for e in edges {
        publication.edges.push((compound.edges.len(), e.clone()));
        compound.edges.push(e);
    }
    world.insert(owner, (compound, publication))?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn united_sources_regenerate_without_losing_authored_edges() -> Result<()> {
        let mut world = World::new();
        let authored = EdgeCollider2D {
            radius: 0.,
            points: vec![Vec2::ZERO, Vec2::X],
        };
        let owner = world.spawn((
            Transform::default(),
            CompoundCollider2D {
                edges: vec![authored.clone()],
                ..Default::default()
            },
        ));
        let source = || CompositeSource2D {
            owner,
            box_collider: Some(Collider2D {
                half_extents: Vec2::ONE,
            }),
            polygon: None,
            edge: None,
        };
        let a = world.spawn((Transform::default(), source()));
        let b = world.spawn((Transform::at(glam::Vec3::X), source()));
        generate_composite_geometry(&mut world, owner)?;
        assert_eq!(composited_colliders(&world, owner).len(), 2);
        assert_eq!(world.get::<&CompositePaths2D>(owner)?.path_count(), 1);
        world.despawn(a)?;
        world.get::<&mut Transform>(b)?.position.x = 5.;
        generate_composite_geometry(&mut world, owner)?;
        generate_composite_geometry(&mut world, owner)?;
        let c = world.get::<&CompoundCollider2D>(owner)?;
        assert_eq!(c.edges, [authored]);
        assert_eq!(c.polygons.len(), 1);
        assert!(c.polygons[0].points.iter().all(|p| p.x >= 4.));
        Ok(())
    }
}
