use super::*;

pub(in crate::physics) struct RecyclingOverride(pub(in crate::physics) bool);

pub(in crate::physics) fn body_allows(world: &World, body: Entity) -> bool {
    world.get::<&RecyclingOverride>(body).map_or_else(
        |_| {
            world
                .get::<&crate::physics::world::BodyIntegration2D>(body)
                .map_or(true, |s| s.contact_recycling_allowed)
        },
        |s| s.0,
    )
}

type Key = (Entity, Entity, usize, usize);

#[derive(Clone, Copy)]
struct Entry {
    positions: [Vec2; 2],
    angles: [f32; 2],
    extents: [f32; 2],
    patch: ContactManifold2D,
    settings: [CollisionSettings2D; 2],
    allowed: bool,
}

impl Entry {
    fn projected(&self, pair: [&Geometry; 2], distance: f32) -> Option<ContactManifold2D> {
        let translations = [0, 1].map(|i| pair[i].position - self.positions[i]);
        let rotation = [0, 1].map(|i| Vec2::from_angle(pair[i].rotation - self.angles[i]));
        let angular_travel: f32 = (0..2)
            .map(|i| self.extents[i] * rotation[i].distance(Vec2::X))
            .sum();
        if (translations[1] - translations[0]).length() + angular_travel >= distance {
            return None;
        }
        let mut patch = self.patch;
        let mut depth = f32::NEG_INFINITY;
        for i in 0..patch.count {
            let anchors = [0, 1].map(|k| {
                pair[k].position + rotation[k].rotate(self.patch.points[i] - self.positions[k])
            });
            patch.points[i] = (anchors[0] + anchors[1]) * 0.5;
            depth = depth.max(self.patch.depth - (anchors[1] - anchors[0]).dot(patch.normal));
        }
        patch.depth = depth;
        Some(patch)
    }
}

pub(in crate::physics) struct ContactCache {
    pub(super) constraints: Vec<super::soft::Pair>,
    pub(in crate::physics) distance: f32,
    prior: HashMap<Key, Entry>,
    active: HashMap<Key, Entry>,
    recycled: std::collections::HashSet<Key>,
}

impl Default for ContactCache {
    fn default() -> Self {
        Self {
            constraints: Vec::new(),
            distance: 0.05,
            prior: Default::default(),
            active: Default::default(),
            recycled: Default::default(),
        }
    }
}

impl ContactCache {
    pub(in crate::physics) fn reserve(&mut self, count: usize) -> anyhow::Result<()> {
        self.prior.try_reserve(count)?;
        self.active.try_reserve(count)?;
        Ok(())
    }
    pub(in crate::physics) fn begin(&mut self) {
        std::mem::swap(&mut self.prior, &mut self.active);
        self.active.clear();
        self.recycled.clear();
        self.constraints.clear();
    }

    pub(in crate::physics) fn forget(&mut self, body: Entity) {
        self.prior.retain(|k, _| k.0 != body && k.1 != body);
        self.active.retain(|k, _| k.0 != body && k.1 != body);
    }

    pub(super) fn reject(&mut self, a: Entity, b: Entity) {
        let pair = (a.min(b), a.max(b));
        self.active.retain(|k, _| (k.0, k.1) != pair);
        self.prior.retain(|k, _| (k.0, k.1) != pair);
        self.recycled.retain(|k| (k.0, k.1) != pair);
    }

    pub(in crate::physics) fn count(&self) -> usize {
        self.recycled.len()
    }

    pub(super) fn contact(
        &mut self,
        world: &World,
        a: &Geometry,
        b: &Geometry,
    ) -> Option<(ContactManifold2D, bool, [CollisionSettings2D; 2])> {
        let reverse = a.entity > b.entity;
        let pair = if reverse { [b, a] } else { [a, b] };
        let mut deepest = None;
        for (i, first) in pair[0].pieces.iter().enumerate() {
            for (j, second) in pair[1].pieces.iter().enumerate() {
                let key = (pair[0].entity, pair[1].entity, i, j);
                if !first.simulation_allows(second) || !first.accepts_edge_contact(second,Vec2::ZERO) || !second.accepts_edge_contact(first,Vec2::ZERO) {
                    self.active.remove(&key);
                    self.prior.remove(&key);
                    self.recycled.remove(&key);
                    continue;
                }
                let current = self.active.get(&key);
                let old = current.or_else(|| self.prior.get(&key)).copied();
                // At a chain joint the admissible face can change within the recycle distance.
                let chain_pair = first.legacy_edge.is_some() || second.legacy_edge.is_some();
                let projected = old.filter(|old| old.allowed && !chain_pair).and_then(|entry| {
                    let patch = entry.projected(pair, self.distance)?;
                    Some((entry, patch))
                });
                let (entry, mut patch, recycled) = if let Some((entry, patch)) = projected {
                    if patch.depth < -0.02 {
                        self.active.remove(&key);
                        self.recycled.remove(&key);
                        continue;
                    }
                    let recycled = if current.is_some() {
                        self.recycled.contains(&key)
                    } else {
                        true
                    };
                    (entry, patch, recycled)
                } else {
                    let Some((normal, depth)) = first.contact(second) else {
                        self.active.remove(&key);
                        self.recycled.remove(&key);
                        continue;
                    };
                    let patch =
                        ContactManifold2D::new(first, second, normal, depth, [Vec2::ZERO; 2]);
                    let allowed = old.map_or_else(
                        || pair.iter().all(|body| body_allows(world, body.entity)),
                        |old| old.allowed,
                    );
                    let entry = Entry {
                        positions: pair.map(|g| g.position),
                        angles: pair.map(|g| g.rotation),
                        extents: [
                            first.max_distance_from(pair[0].position),
                            second.max_distance_from(pair[1].position),
                        ],
                        patch,
                        settings: pair.map(|g| g.settings),
                        allowed,
                    };
                    (entry, patch, false)
                };
                self.active.insert(key, entry);
                if recycled {
                    self.recycled.insert(key);
                } else {
                    self.recycled.remove(&key);
                }
                if patch.depth < -1e-5 {
                    continue;
                }
                patch.depth = patch.depth.max(0.);
                let mut settings = entry.settings;
                if reverse {
                    patch.normal = -patch.normal;
                    settings.swap(0, 1);
                }
                if deepest
                    .as_ref()
                    .is_none_or(|(p, _, _): &(ContactManifold2D, bool, _)| p.depth <= patch.depth)
                {
                    deepest = Some((patch, recycled, settings));
                }
            }
        }
        deepest
    }
}
#[cfg(test)]
mod tests {
    use crate::physics::{
        geometry::PhysicsPose2D,
        world::{PhysicsBodyDefinition2D, PhysicsWorld2D},
        BodyType2D, Rigidbody2D,
    };
    use anyhow::Result;
    use glam::Vec2;
    use std::sync::{
        atomic::{AtomicUsize, Ordering},
        Arc,
    };

    #[test]
    fn changing_body_flag_only_affects_new_contacts() -> Result<()> {
        for initial in [false, true] {
            let mut world = PhysicsWorld2D::new();
            let mut def = PhysicsBodyDefinition2D::default();
            def.body.body_type = BodyType2D::Dynamic;
            def.pose.position = Vec2::Y;
            def.sleeping_allowed = false;
            def.integration.contact_recycling_allowed = initial;
            let a = world.create_defined_body(def)?;
            let b = world.create_default_body()?;
            world.set_circle(a, Vec2::ZERO, 0.5)?;
            world.set_box(b, Vec2::new(5., 0.5))?;
            for i in 0..9 {
                if i == 2 {
                    world.set_body_contact_recycling_allowed(a, !initial)?;
                }
                if i == 4 || i == 6 {
                    world.set_pose(
                        a,
                        PhysicsPose2D {
                            position: Vec2::Y * if i == 4 { 3. } else { 1. },
                            radians: 0.,
                        },
                    )?;
                }
                world.step(1. / 60.);
                let recycled = match i {
                    1..=3 => initial,
                    7..=8 => !initial,
                    _ => false,
                };
                assert_eq!(
                    world.counters().recycled_contacts,
                    usize::from(recycled),
                    "step {i}"
                );
                assert_eq!(
                    world.body_contact_recycling_allowed(a)?,
                    if i < 2 { initial } else { !initial }
                );
            }
        }
        Ok(())
    }

    #[test]
    fn resting_contact_matches_native_eight_step_recycling_trace() -> Result<()> {
        for first in [false, true] {
            for second in [false, true] {
                for distance in [0., 0.05] {
                    let mut w = PhysicsWorld2D::new();
                    w.set_contact_recycle_distance(distance)?;
                    w.set_gravity(-Vec2::Y * 10.)?;
                    let mut d = PhysicsBodyDefinition2D::default();
                    d.body = Rigidbody2D {
                        body_type: BodyType2D::Dynamic,
                        ..Default::default()
                    };
                    d.pose.position = Vec2::Y;
                    d.sleeping_allowed = false;
                    d.integration.contact_recycling_allowed = first;
                    let a = w.create_defined_body(d)?;
                    d.body.body_type = BodyType2D::Static;
                    d.pose.position = Vec2::ZERO;
                    d.integration.contact_recycling_allowed = second;
                    let b = w.create_defined_body(d)?;
                    w.set_circle(a, Vec2::ZERO, 0.5)?;
                    w.set_box(b, Vec2::new(5., 0.5))?;
                    let callbacks = Arc::new(AtomicUsize::new(0));
                    let calls = callbacks.clone();
                    w.set_pre_solve_callback(a, move |_| {
                        calls.fetch_add(1, Ordering::Relaxed);
                        true
                    })?;
                    for i in 0..8 {
                        let before = callbacks.load(Ordering::Relaxed);
                        w.step(1. / 60.);
                        let expected = i > 0 && distance > 0. && first && second;
                        assert_eq!(w.counters().recycled_contacts, usize::from(expected));
                        assert_eq!(callbacks.load(Ordering::Relaxed) == before, expected);
                        assert!((w.pose(a)?.position.y - 1.).abs() < 1e-4);
                    }
                    w.set_pose(
                        a,
                        PhysicsPose2D {
                            position: Vec2::Y * 3.,
                            radians: 0.,
                        },
                    )?;
                    w.step(1. / 60.);
                    assert_eq!(w.counters().recycled_contacts, 0);
                }
            }
        }
        Ok(())
    }
}
