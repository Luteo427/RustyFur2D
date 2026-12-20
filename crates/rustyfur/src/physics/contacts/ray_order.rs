#[path = "ray_tree.rs"]
mod ray_tree;
use super::*;

/// Keep proxy history independently of ECS archetype order.
#[derive(Default)]
pub(super) struct RayOrder {
    indices: Vec<usize>,
    tree: ray_tree::ProxyTree,
    prior: std::collections::BTreeMap<Entity, Proxy>,
}
struct Proxy {
    leaf: Option<usize>,
    bounds: (Vec2, Vec2),
    depth: f32,
    rotation: f32,
    revisions: Option<Vec<ColliderRevision>>,
    kind: BodyType2D,
}

impl RayOrder {
    fn initial(objects: &[Geometry]) -> Self {
        Self::default().update(objects, None)
    }
    pub(super) fn refresh(self, objects: &[Geometry], world: &World) -> Self {
        self.update(objects, Some(world))
    }
    fn update(mut self, objects: &[Geometry], world: Option<&World>) -> Self {
        // Keep a disabled collider's identity only while its entity lives.
        // Removal order must not depend on a randomized hash seed.
        self.prior.retain(|e, p| {
            if objects.binary_search_by_key(e, |o| o.entity).is_ok() {
                return true;
            }
            if let Some(leaf) = p.leaf.take() {
                self.tree.remove(leaf);
            }
            world.is_some_and(|w| w.contains(*e))
        });
        for (index, o) in objects.iter().enumerate() {
            let bounds = Self::bounds(o);
            let revisions = Self::revisions(o);
            let kind = o.contact_body_type;
            if let Some(p) = self.prior.get(&o.entity) {
                if let Some(leaf) = p.leaf {
                    if p.bounds == bounds
                        && p.revisions == revisions
                        && p.kind == kind
                        && p.depth == o.depth
                        && p.rotation == o.rotation
                    {
                        self.tree.remap(leaf, index);
                        continue;
                    }
                    self.tree.remove(leaf);
                }
            }
            let initial_static = kind != BodyType2D::Dynamic && !self.prior.contains_key(&o.entity);
            let leaf = self.tree.add(index, bounds, initial_static);
            self.prior.insert(
                o.entity,
                Proxy {
                    leaf: Some(leaf),
                    bounds,
                    depth: o.depth,
                    rotation: o.rotation,
                    revisions,
                    kind,
                },
            );
        }
        self.tree.order(&mut self.indices);
        self
    }
    fn revisions(o: &Geometry) -> Option<Vec<ColliderRevision>> {
        o.revisions.as_ref().map(|_| {
            o.components()
                .map(|(key, _)| o.revision(key.kind))
                .collect()
        })
    }
    fn bounds(o: &Geometry) -> (Vec2, Vec2) {
        o.pieces
            .iter()
            .map(ConvexShape::bounds)
            .reduce(|(a, b), (c, d)| (a.min(c), b.max(d)))
            .unwrap_or((o.position, o.position))
    }
}
impl PhysicsQuery2D {
    pub(super) fn ray_objects(&self) -> impl Iterator<Item = &Geometry> {
        self.ray_order
            .get_or_init(|| RayOrder::initial(&self.objects))
            .indices
            .iter()
            .map(|&i| &self.objects[i])
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn mixed_body_tie_order_matches_native_rays() {
        let mut count = 0;
        for line in include_str!("../testdata/unity_mixed_ray_order.txt").lines() {
            let v: Vec<usize> = line
                .split_whitespace()
                .map(|n| n.parse().unwrap())
                .collect();
            let (suite, mode, n) = (v[0], v[1], v[2]);
            let mut world = World::new();
            let shape = Collider2D {
                half_extents: Vec2::splat(0.5),
            };
            let src = world.spawn((Transform::default(), shape));
            if mode >= 6 {
                world.insert_one(src, Rigidbody2D::default()).unwrap();
            }
            let targets: Vec<_> = (0..n)
                .map(|i| {
                    let t = if suite == 131 {
                        if (i * 19 + mode * 7 + i * i + mode * i) % 11 < 5 {
                            2
                        } else {
                            0
                        }
                    } else {
                        match mode % 6 {
                            3 => i % 2,
                            4 => i % 3,
                            5 => 2 - i % 3,
                            t => t,
                        }
                    };
                    let e = world.spawn((Transform::at(glam::vec3(3., 0., 0.)), shape));
                    if t != 0 {
                        world
                            .insert_one(
                                e,
                                Rigidbody2D {
                                    body_type: if t == 1 {
                                        BodyType2D::Kinematic
                                    } else {
                                        BodyType2D::Dynamic
                                    },
                                    ..Default::default()
                                },
                            )
                            .unwrap();
                    }
                    e
                })
                .collect();
            let q = PhysicsQuery2D::new(&world);
            let mut hits = Vec::new();
            q.raycast_from_component_list(
                ColliderKey2D {
                    entity: src,
                    kind: ColliderKind2D::Box,
                },
                Vec2::X,
                10.,
                Default::default(),
                &mut hits,
            );
            assert_eq!(
                hits.iter().map(|h| h.entity).collect::<Vec<_>>(),
                v[3..].iter().map(|&i| targets[i]).collect::<Vec<_>>(),
                "{line}"
            );
            count += 1;
        }
        assert_eq!(count, 264);
    }
    #[test]
    fn adding_static_colliders_updates_the_entire_ray_prefix() {
        let mut world = World::new();
        let shape = Collider2D {
            half_extents: Vec2::splat(0.5),
        };
        let src = world.spawn((Transform::default(), shape));
        let key = ColliderKey2D {
            entity: src,
            kind: ColliderKind2D::Box,
        };
        let mut query = PhysicsQuery2D::new(&world);
        let mut targets = Vec::new();
        let mut hits = Vec::new();
        for (i, y) in [2, 2, 2, 0, -2].into_iter().enumerate() {
            targets.push(world.spawn((Transform::at(glam::vec3(3., y as f32 * 0.125, 0.)), shape)));
            query.sync_transforms(&world);
            hits.clear();
            query.raycast_from_component_list(key, Vec2::X, 10., Default::default(), &mut hits);
            let order: Vec<_> = hits
                .iter()
                .map(|h| targets.iter().position(|&e| e == h.entity).unwrap())
                .collect();
            let expected: &[usize] = match i {
                0 => &[0],
                1 => &[1, 0],
                2 => &[2, 0, 1],
                3 => &[2, 0, 3, 1],
                _ => &[2, 0, 4, 1, 3],
            };
            assert_eq!(order, expected);
        }
    }

    #[test]
    fn component_ray_keeps_native_tie_prefix_and_reinserted_proxy() {
        for expected in [
            vec![1, 0],
            vec![2, 0, 1],
            vec![3, 2, 0, 1],
            vec![4, 2, 3, 0, 1],
            vec![5, 4, 2, 3, 0, 1],
            vec![6, 4, 5, 2, 3, 0, 1],
        ] {
            let mut world = World::new();
            let shape = Collider2D {
                half_extents: Vec2::splat(0.5),
            };
            let src = world.spawn((Transform::default(), shape));
            let key = ColliderKey2D {
                entity: src,
                kind: ColliderKind2D::Box,
            };
            let targets: Vec<_> = (0..expected.len())
                .map(|i| {
                    let z = if i % 2 == 0 { 3. } else { -3. };
                    world.spawn((
                        Transform::at(glam::vec3(3., 0., z)),
                        shape,
                        CollisionSettings2D::default(),
                    ))
                })
                .collect();
            let mut query = PhysicsQuery2D::new(&world);
            let check = |query: &PhysicsQuery2D, order: &[usize]| {
                let mut hits = Vec::new();
                query.raycast_from_component_list(key, Vec2::X, 10., Default::default(), &mut hits);
                assert_eq!(
                    hits.iter().map(|h| h.entity).collect::<Vec<_>>(),
                    order.iter().map(|&i| targets[i]).collect::<Vec<_>>()
                );
                let allocated = query.raycast_from_component_in(
                    key,
                    Vec2::X,
                    10.,
                    Default::default(),
                    allocator_api2::alloc::Global,
                );
                assert_eq!(&allocated[..], &hits[..]);
                for n in 1..=order.len() {
                    let mut short = vec![hits[0]; n];
                    assert_eq!(
                        query.raycast_from_component_into(
                            key,
                            Vec2::X,
                            10.,
                            Default::default(),
                            &mut short
                        ),
                        n
                    );
                    assert_eq!(short, hits[..n]);
                }
            };
            check(&query, &expected);
            for enabled in [false, true] {
                world
                    .get::<&mut CollisionSettings2D>(targets[1])
                    .unwrap()
                    .set_collider_enabled(ColliderKind2D::Box, enabled);
                query.sync_transforms(&world);
            }
            let mut order = expected;
            order.retain(|&i| i != 1);
            order.insert(0, 1);
            check(&query, &order);
        }
    }
    #[test]
    fn unity_ray_history() {
        let mut world = World::new();
        let shape = Collider2D {
            half_extents: Vec2::splat(0.5),
        };
        let src = world.spawn((Transform::default(), shape));
        let key = ColliderKey2D {
            entity: src,
            kind: ColliderKind2D::Box,
        };
        let mut query = PhysicsQuery2D::new(&world);
        let mut targets = Vec::new();
        let mut hits = Vec::new();
        let mut count = 0;
        for line in include_str!("../testdata/unity_ray_history.txt").lines() {
            let v: Vec<i32> = line
                .split_whitespace()
                .map(|n| n.parse().unwrap())
                .collect();
            let (mode, index, y) = (v[0], v[1] as usize, v[2] as f32 * 0.125);
            if mode == 0 && index == 0 {
                world = World::new();
                assert_eq!(src, world.spawn((Transform::default(), shape)));
                query = PhysicsQuery2D::new(&world);
                targets.clear();
            }
            if mode == 0 {
                let z = if index % 2 == 0 { 3. } else { -3. };
                targets.push(world.spawn((
                    Transform::at(glam::vec3(3., y, z)),
                    shape,
                    CollisionSettings2D::default(),
                )));
            } else if mode <= 2 {
                world
                    .get::<&mut CollisionSettings2D>(targets[index])
                    .unwrap()
                    .set_collider_enabled(ColliderKind2D::Box, mode == 2);
            } else {
                let x = if mode == 3 { 12. } else { 3. };
                *world.get::<&mut Transform>(targets[index]).unwrap() =
                    Transform::at(glam::vec3(x, y, 0.));
            }
            query.sync_transforms(&world);
            hits.clear();
            query.raycast_from_component_list(key, Vec2::X, 20., Default::default(), &mut hits);
            if v.len() > 3 {
                assert_eq!(
                    hits.iter().map(|h| h.entity).collect::<Vec<_>>(),
                    v[3..]
                        .iter()
                        .map(|&i| targets[i as usize])
                        .collect::<Vec<_>>(),
                    "{count} {line}"
                );
                count += 1;
            }
        }
        assert_eq!(count, 1344);
    }
}
