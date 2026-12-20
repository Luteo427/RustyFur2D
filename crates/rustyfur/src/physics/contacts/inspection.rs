mod body_casts;
pub use body_casts::BodyCast2D;
use super::*;
use crate::{
    components::SceneParent,
    physics::{
        geometry::PhysicsPose2D,
        shape_group::{ShapeGroup2D, ShapeKind2D},
    },
};
use anyhow::{ensure, Context, Result};
use glam::Vec3;
use std::collections::{BTreeMap, HashSet};
use std::ops::Range;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ShapeBounds3 {
    pub min: Vec3,
    pub max: Vec3,
}

#[derive(Clone, Default)]
pub struct ColliderShapeSet2D {
    pub group: ShapeGroup2D,
    pub local_to_world: PhysicsPose2D,
}

/// Snapshot of the collider components and the nearest rigid body above each component.
pub struct ColliderInspection2D {
    query: PhysicsQuery2D,
    owners: BTreeMap<Entity, Entity>,
    compound_chains: BTreeMap<Entity, BTreeMap<usize, usize>>,
    poses: BTreeMap<Entity, PhysicsPose2D>,
}

impl ColliderInspection2D {
    pub fn new(world: &World) -> Self {
        let query = PhysicsQuery2D::new(world);
        let poses: BTreeMap<_, _> = world
            .query::<(&Rigidbody2D, &Transform)>()
            .iter()
            .map(|(e, (_, t))| {
                (
                    e,
                    PhysicsPose2D {
                        position: t.position.truncate(),
                        radians: t.rotation.to_euler(glam::EulerRot::XYZ).2,
                    },
                )
            })
            .collect();
        let mut owners = BTreeMap::new();
        for object in &query.objects {
            let mut cursor = object.entity;
            let mut seen = HashSet::new();
            while seen.insert(cursor) {
                if poses.contains_key(&cursor) {
                    owners.insert(object.entity, cursor);
                    break;
                }
                let Ok(parent) = world.get::<&SceneParent>(cursor) else {
                    break;
                };
                cursor = parent.0;
            }
        }
        let mut compound_chains = BTreeMap::new();
        for (entity, (compound, transform)) in world.query::<(&CompoundCollider2D, &Transform)>().iter() {
            if let Some((_, parts)) = query.object(entity).and_then(|o| {
                o.components()
                    .find(|(k, _)| k.kind == ColliderKind2D::Compound)
            }) {
                let segments: usize = compound
                    .edges
                    .iter()
                    .map(|edge| edge.segments(transform.scale.truncate()).count())
                    .sum();
                let mut start = parts.len() - compound.fixtures.len() - segments;
                let mut chains = BTreeMap::new();
                for edge in &compound.edges {
                    let count = edge.segments(transform.scale.truncate()).count();
                    if count > 0 {
                        chains.insert(start, count);
                        start += count;
                    }
                }
                compound_chains.insert(entity, chains);
            }
        }
        Self {
            query,
            compound_chains,
            owners,
            poses,
        }
    }
    pub fn attached_colliders(
        &self,
        body: Entity,
        triggers: bool,
    ) -> impl Iterator<Item = ColliderKey2D> + '_ {
        self.query
            .objects
            .iter()
            .filter(move |o| self.owners.get(&o.entity) == Some(&body) && (triggers || !o.trigger))
            .flat_map(|o| o.components().map(|(key, _)| key))
    }
    pub fn attached_into(
        &self,
        body: Entity,
        triggers: bool,
        results: &mut [ColliderKey2D],
    ) -> usize {
        let iter = self.attached_colliders(body, triggers);
        results
            .iter_mut()
            .zip(iter)
            .map(|(out, key)| *out = key)
            .count()
    }
    pub fn attached_in<A: allocator_api2::alloc::Allocator>(
        &self,
        body: Entity,
        triggers: bool,
        allocator: A,
    ) -> allocator_api2::vec::Vec<ColliderKey2D, A> {
        let mut out = allocator_api2::vec::Vec::new_in(allocator);
        out.extend(self.attached_colliders(body, triggers));
        out
    }
    pub fn shapes(
        &self,
        key: ColliderKey2D,
        range: Option<Range<usize>>,
    ) -> Result<ColliderShapeSet2D> {
        let object = self
            .query
            .object(key.entity)
            .context("Unknown collider entity")?;
        let (_, parts) = object
            .components()
            .find(|(k, _)| *k == key)
            .context("Unknown collider component")?;
        let pose = self
            .owners
            .get(&key.entity)
            .and_then(|b| self.poses.get(b))
            .copied()
            .unwrap_or_default();
        let inv = pose.inverse();
        let mut group = ShapeGroup2D::default();
        let chains = self
            .compound_chains
            .get(&key.entity)
            .filter(|_| key.kind == ColliderKind2D::Compound);
        let mut start = 0;
        while start < parts.len() {
            let chain_len = if key.kind == ColliderKind2D::Edge {
                Some(parts.len())
            } else {
                chains.and_then(|m| m.get(&start).copied())
            };
            if let Some(count) = chain_len {
                let mut points = vec![inv.point(parts[start].core().0[0])];
                points.extend(
                    parts[start..start + count]
                        .iter()
                        .map(|p| inv.point(p.core().0[1])),
                );
                group.push(ShapeKind2D::Edges, &points, parts[start].core().1);
                start += count;
            } else {
                let p = &parts[start];
                start += 1;
                let (core, r) = p.core();
                let mut vertices: Vec<_> = core.iter().map(|v| inv.point(*v)).collect();
                let kind = match vertices.len() {
                    1 => ShapeKind2D::Circle,
                    2 if r > 0. => ShapeKind2D::Capsule,
                    2 => ShapeKind2D::Edges,
                    _ => ShapeKind2D::Polygon,
                };
                if key.kind == ColliderKind2D::Box {
                    vertices.rotate_left(1);
                } else if key.kind==ColliderKind2D::Polygon && vertices.len()>=3 {
                    if (vertices[1]-vertices[0]).perp_dot(vertices[2]-vertices[0])<0. {
                        vertices.reverse();
                    }
                    let start=super::legacy_distance::first_vertex(&vertices);
                    vertices.rotate_left(start);
                }
                group.push(kind, &vertices, r);
            }
        }
        if let Some(range) = range {
            ensure!(
                range.start <= range.end && range.end <= group.data().0.len(),
                "Invalid collider shape range"
            );
            group = group.subset(range)?;
        }
        Ok(ColliderShapeSet2D {
            group,
            local_to_world: pose,
        })
    }
    pub fn body_shapes(&self, body: Entity) -> Result<ColliderShapeSet2D> {
        let pose = *self.poses.get(&body).context("Unknown rigid body")?;
        let mut group = ShapeGroup2D::default();
        for key in self.attached_colliders(body, true) {
            group.append(&self.shapes(key, None)?.group);
        }
        Ok(ColliderShapeSet2D {
            group,
            local_to_world: pose,
        })
    }
    pub fn shape_bounds(
        &self,
        key: ColliderKey2D,
        use_radii: bool,
        world_space: bool,
        out: &mut Vec<ShapeBounds3>,
    ) -> Result<Option<ShapeBounds3>> {
        let data = self.shapes(key, None)?;
        let z = self.query.object(key.entity).unwrap().depth;
        out.clear();
        for (i, s) in data.group.data().0.iter().enumerate() {
            let r = match s.kind {
                ShapeKind2D::Circle | ShapeKind2D::Capsule => s.radius,
                _ if use_radii => s.radius.max(0.01),
                _ => 0.,
            };
            let mut min = Vec2::splat(f32::INFINITY);
            let mut max = -min;
            for &vertex in data.group.vertices(i).unwrap() {
                let p = if world_space {
                    data.local_to_world.point(vertex)
                } else {
                    vertex
                };
                min = min.min(p);
                max = max.max(p);
            }
            out.push(ShapeBounds3 {
                min: (min - Vec2::splat(r)).extend(z),
                max: (max + Vec2::splat(r)).extend(z),
            });
        }
        Ok(out.iter().copied().reduce(|a, b| ShapeBounds3 {
            min: a.min.min(b.min),
            max: a.max.max(b.max),
        }))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn native_concave_indices_vertices_and_bounds() -> Result<()> {
        let mut count = 0;
        for line in include_str!("../testdata/unity_concave_variants.txt").lines() {
            let mut paths = line.split(" / ").map(|part| {
                part.split_whitespace().map(|point| {
                    let (x, y) = point.split_once(',').unwrap();
                    Vec2::new(x.parse().unwrap(), y.parse().unwrap())
                }).collect::<Vec<_>>()
            });
            let mut world = World::new();
            let entity = world.spawn((Transform::default(), crate::components::PolygonCollider2D {
                points: paths.next().unwrap(),
                ..Default::default()
            }));
            let key = ColliderKey2D { entity, kind: ColliderKind2D::Polygon };
            let query = ColliderInspection2D::new(&world);
            let expected_count = line.matches(" / ").count();
            let shapes = query.shapes(key, None)?;
            let mut bounds = vec![];
            query.shape_bounds(key, false, true, &mut bounds)?;
            assert_eq!(bounds.len(), expected_count, "{line}");
            assert_eq!(shapes.group.data().0.len(), expected_count);
            for (i, face) in paths.enumerate() {
                let single = query.shapes(key, Some(i..i + 1))?;
                assert_eq!(single.group.data().0.len(), 1);
                assert_eq!(single.group.data().1, face, "{line}");
                assert_eq!(shapes.group.vertices(i).unwrap(), face, "{line}");
                assert_eq!(bounds[i].min.truncate(), face.iter().copied().reduce(Vec2::min).unwrap());
                assert_eq!(bounds[i].max.truncate(), face.iter().copied().reduce(Vec2::max).unwrap());
            }
            count += 1;
        }
        assert_eq!(count, 196);
        Ok(())
    }
    #[test]
    fn body_point_includes_edges_and_child_triggers_and_excludes_nested_bodies() -> Result<()> {
        let mut world = World::new();
        let body = world.spawn((Transform::default(), Rigidbody2D::default(), EdgeCollider2D {
            radius: 0.,
            points: vec![Vec2::ZERO, Vec2::new(2., 0.)],
        }));
        world.spawn((Transform::at(Vec3::X * 4.), SceneParent(body), TriggerZone2D,
            CircleCollider2D { offset: Vec2::ZERO, radius: 0.5 }));
        world.spawn((Transform::at(Vec3::X * -4.), SceneParent(body), Rigidbody2D::default(),
            Collider2D { half_extents: Vec2::ONE }));
        let empty = world.spawn((Transform::default(), Rigidbody2D::default()));
        let snapshot = ColliderInspection2D::new(&world);
        for (x, native) in [(-4., false), (0., true), (1., true), (2., true),
            (3.5, true), (4., true), (4.5, true), (4.5001, false)] {
            assert_eq!(snapshot.body_overlaps_point(body, Vec2::new(x, 0.))?, native, "x={x}");
        }
        assert!(!snapshot.body_overlaps_point(empty, Vec2::ZERO)?);
        Ok(())
    }

    #[test]
    fn child_colliders_use_nearest_body_and_export_local_shape_bounds() -> Result<()> {
        let mut world = World::new();
        let body = world.spawn((
            Transform {
                position: Vec3::new(3., 5., 7.),
                rotation: glam::Quat::from_rotation_z(std::f32::consts::FRAC_PI_2),
                ..Default::default()
            },
            Rigidbody2D::default(),
        ));
        let child = world.spawn((
            Transform {
                position: Vec3::new(3., 8., 7.),
                ..Default::default()
            },
            SceneParent(body),
            CircleCollider2D {
                offset: Vec2::ZERO,
                radius: 0.5,
            },
            EdgeCollider2D {
                radius: 0.,
                points: vec![Vec2::ZERO, Vec2::splat(0.001), Vec2::X, Vec2::X, Vec2::Y],
            },
            TriggerZone2D,
        ));
        let nested = world.spawn((
            Transform::default(),
            Rigidbody2D::default(),
            SceneParent(child),
            Collider2D {
                half_extents: Vec2::ONE,
            },
        ));
        let target = world.spawn((
            Transform {
                position: Vec3::new(0., 2.8, 0.),
                ..Default::default()
            },
            CircleCollider2D {
                offset: Vec2::ZERO,
                radius: 0.25,
            },
        ));
        let empty = world.spawn((Rigidbody2D::default(), Transform::default()));
        let target = ColliderKey2D {
            entity: target,
            kind: ColliderKind2D::Circle,
        };
        let q = ColliderInspection2D::new(&world);
        assert_eq!(q.attached_colliders(body, false).count(), 0);
        assert_eq!(q.attached_colliders(body, true).count(), 2);
        assert_eq!(q.attached_colliders(nested, false).count(), 1);
        let edge = ColliderKey2D {
            entity: child,
            kind: ColliderKind2D::Edge,
        };
        let group = q.shapes(edge, None)?;
        assert_eq!(group.group.data().0.len(), 1);
        assert_eq!(group.group.vertices(0).unwrap().len(), 3);
        assert!(q.shapes(edge, Some(0..2)).is_err());
        let circle = ColliderKey2D {
            entity: child,
            kind: ColliderKind2D::Circle,
        };
        let mut bounds = vec![];
        let local = q.shape_bounds(circle, false, false, &mut bounds)?.unwrap();
        assert!(local.min.abs_diff_eq(Vec3::new(2.5, -0.5, 7.), 0.00001));
        let global = q.shape_bounds(circle, false, true, &mut bounds)?.unwrap();
        assert!(global.max.abs_diff_eq(Vec3::new(3.5, 8.5, 7.), 0.00001));
        let expanded = q.shape_bounds(edge, true, true, &mut bounds)?.unwrap();
        assert!(expanded.min.abs_diff_eq(Vec3::new(2.99, 7.99, 7.), 0.00001));
        let filter = PhysicsFilter2D {
            include_triggers: true,
            ..Default::default()
        };
        let pose = PhysicsPose2D {
            position: Vec2::ZERO,
            radians: std::f32::consts::FRAC_PI_2,
        };
        assert_eq!(
            q.overlap(TouchingSelection2D::Body(body), Some(pose), filter)?,
            [target]
        );
        for key in [circle, edge] {
            for requested in [None, Some(pose)] {
                let selection = TouchingSelection2D::Collider(key);
                let expected = q.overlap(selection, requested, filter)?;
                let allocated = q.collider_overlap_in(key, requested, filter, allocator_api2::alloc::Global)?;
                assert_eq!(allocated.as_slice(), expected);
                assert!(!allocated.contains(&circle) && !allocated.contains(&edge));
                for capacity in 0..=2 {
                    let mut out = [key; 2];
                    let n = q.overlap_into(selection, requested, filter, &mut out[..capacity])?;
                    assert_eq!(n, expected.len().min(capacity));
                    assert_eq!(&out[..n], &expected[..n]);
                    assert!(out[n..].iter().all(|slot| *slot == key));
                }
            }
        }
        assert!(q
            .overlap(TouchingSelection2D::Collider(target), Some(pose), filter)
            .is_err());
        assert_eq!(
            q.closest_point(TouchingSelection2D::Body(empty), Vec2::splat(21.))?,
            Vec2::splat(21.)
        );
        assert!(q
            .distance(TouchingSelection2D::Body(empty), None, target, None)?
            .is_none());
        assert!(q
            .distance(TouchingSelection2D::Body(body), None, circle, None)
            .is_err());
        assert_eq!(q.body_shapes(body)?.group.data().0.len(), 2);
        Ok(())
    }
}

impl ColliderInspection2D {
    pub fn ranges_mut(&mut self) -> &mut ContactRanges2D {
        &mut self.query.ranges
    }

    fn selected(&self, source: TouchingSelection2D) -> Result<Vec<ColliderKey2D>> {
        match source {
            TouchingSelection2D::Body(b) => {
                ensure!(self.poses.contains_key(&b), "Unknown rigid body");
                Ok(self.attached_colliders(b, true).collect())
            }
            TouchingSelection2D::Collider(c) => {
                ensure!(
                    self.query
                        .object(c.entity)
                        .is_some_and(|o| o.components().any(|(k, _)| k == c)),
                    "Unknown collider"
                );
                Ok(vec![c])
            }
        }
    }

    fn component_pose(
        &self,
        key: ColliderKey2D,
        pose: Option<PhysicsPose2D>,
    ) -> Option<(Vec2, f32)> {
        let target = pose?;
        let o = self.query.object(key.entity)?;
        let Some(base) = self.owners.get(&key.entity).and_then(|b| self.poses.get(b)) else {
            return Some((target.position, target.radians));
        };
        Some((
            target.point(base.inverse().point(o.position)),
            o.rotation + target.radians - base.radians,
        ))
    }

    pub fn closest_point(&self, source: TouchingSelection2D, point: Vec2) -> Result<Vec2> {
        ensure!(point.is_finite(), "Invalid point");
        Ok(self
            .selected(source)?
            .into_iter()
            .filter_map(|k| self.query.component_closest_point(k, point))
            .min_by(|a, b| {
                a.distance_squared(point)
                    .total_cmp(&b.distance_squared(point))
            })
            .unwrap_or(point))
    }

    /// Tests the colliders owned by this rigid body, including triggers on children.
    pub fn body_overlaps_point(&self, body: Entity, point: Vec2) -> Result<bool> {
        ensure!(self.poses.contains_key(&body), "Unknown rigid body");
        ensure!(point.is_finite(), "Invalid point");
        Ok(self.attached_colliders(body, true)
            .any(|key| self.query.component_overlaps_point(key, point)))
    }

    pub fn distance(
        &self,
        source: TouchingSelection2D,
        pose: Option<PhysicsPose2D>,
        target: ColliderKey2D,
        target_pose: Option<PhysicsPose2D>,
    ) -> Result<Option<ColliderDistance2D>> {
        ensure!(
            [pose, target_pose]
                .into_iter()
                .flatten()
                .all(|p| p.position.is_finite() && p.radians.is_finite()),
            "Invalid pose"
        );
        ensure!(
            !matches!(source,TouchingSelection2D::Body(body) if self.owners.get(&target.entity)==Some(&body)),
            "Target is attached to the queried body"
        );
        ensure!(
            target_pose.is_none() || self.owners.contains_key(&target.entity),
            "A posed target must be attached to a rigid body"
        );
        if let TouchingSelection2D::Collider(c) = source {
            ensure!(
                pose.is_none() || self.owners.contains_key(&c.entity),
                "A posed source must be attached to a rigid body"
            );
            ensure!(c != target, "Cannot measure distance to the same collider");
        }
        let target_pose = self.component_pose(target, target_pose);
        Ok(self
            .selected(source)?
            .into_iter()
            .filter_map(|k| {
                self.query
                    .component_distance(k, self.component_pose(k, pose), target, target_pose)
            })
            .min_by(|a, b| a.distance.total_cmp(&b.distance)))
    }

    pub fn overlap(
        &self,
        source: TouchingSelection2D,
        pose: Option<PhysicsPose2D>,
        filter: PhysicsFilter2D,
    ) -> Result<Vec<ColliderKey2D>> {
        ensure!(
            pose.is_none_or(|p| p.position.is_finite() && p.radians.is_finite()),
            "Invalid pose"
        );
        let owner = match source {
            TouchingSelection2D::Body(body) => Some(body),
            TouchingSelection2D::Collider(c) => self.owners.get(&c.entity).copied(),
        };
        ensure!(
            pose.is_none() || owner.is_some(),
            "A posed overlap requires a rigid body"
        );
        let mut keys = BTreeSet::new();
        for k in self.selected(source)? {
            for other in self
                .query
                .overlap_component_at(k, self.component_pose(k, pose), filter)
            {
                if owner.is_none() || self.owners.get(&other.entity).copied() != owner {
                    keys.insert(other);
                }
            }
        }
        let mut hits: Vec<_> = keys.into_iter().collect();
        hits.sort_by(|a, b| {
            self.query
                .object(a.entity)
                .unwrap()
                .depth
                .total_cmp(&self.query.object(b.entity).unwrap().depth)
        });
        Ok(hits)
    }

    fn visit_collider_overlaps(
        &self,
        key: ColliderKey2D,
        pose: Option<PhysicsPose2D>,
        filter: PhysicsFilter2D,
        mut visit: impl FnMut(ColliderKey2D) -> bool,
    ) -> Result<()> {
        let owner = self.owners.get(&key.entity);
        ensure!(pose.is_none() || owner.is_some(), "A posed overlap requires a rigid body");
        ensure!(pose.is_none_or(|p| p.position.is_finite() && p.radians.is_finite()), "Invalid pose");
        ensure!(self.query.object(key.entity).is_some_and(|o| o.components().any(|(k, _)| k == key)), "Unknown collider");
        self.query.visit_overlapping_component(key, self.component_pose(key, pose), filter, |hit| {
            (owner.is_some() && self.owners.get(&hit.entity) == owner) || visit(hit)
        });
        Ok(())
    }

    pub fn collider_overlap_in<A: allocator_api2::alloc::Allocator>(
        &self,
        source: ColliderKey2D,
        pose: Option<PhysicsPose2D>,
        filter: PhysicsFilter2D,
        allocator: A,
    ) -> Result<allocator_api2::vec::Vec<ColliderKey2D, A>> {
        let mut hits = allocator_api2::vec::Vec::new_in(allocator);
        self.visit_collider_overlaps(source, pose, filter, |key| {
            hits.push(key);
            true
        })?;
        Ok(hits)
    }

    pub fn overlap_into(
        &self,
        source: TouchingSelection2D,
        pose: Option<PhysicsPose2D>,
        filter: PhysicsFilter2D,
        results: &mut [ColliderKey2D],
    ) -> Result<usize> {
        if let TouchingSelection2D::Collider(key) = source {
            let mut written = 0;
            self.visit_collider_overlaps(key, pose, filter, |hit| {
                if let Some(slot) = results.get_mut(written) {
                    *slot = hit;
                    written += 1;
                }
                written < results.len()
            })?;
            return Ok(written);
        }
        let hits = self.overlap(source, pose, filter)?;
        let count = hits.len().min(results.len());
        results[..count].copy_from_slice(&hits[..count]);
        Ok(count)
    }
}
