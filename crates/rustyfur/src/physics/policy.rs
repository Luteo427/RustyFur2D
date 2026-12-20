use super::{ColliderKey2D, CollisionSettings2D};
use anyhow::{ensure, Result};
use hecs::{Entity, World};
use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

#[derive(Clone)]
pub(super) struct CollisionPolicy {
    layers: [u32; 32],
    overrides: BTreeMap<ColliderKey2D, ColliderLayerOverride2D>,
    collider_pairs: BTreeSet<(ColliderKey2D, ColliderKey2D)>,
    pairs: BTreeSet<(Entity, Entity)>,
    filters: BTreeMap<Entity, Arc<dyn Fn(ContactFilterEvent2D) -> bool + Send + Sync>>,
    pre_solve: BTreeMap<Entity, Arc<dyn Fn(PreSolveEvent2D) -> bool + Send + Sync>>,
}
impl Default for CollisionPolicy {
    fn default() -> Self {
        Self {
            layers: [u32::MAX; 32],
            overrides: Default::default(),
            collider_pairs: Default::default(),
            pairs: BTreeSet::new(),
            filters: Default::default(),
            pre_solve: Default::default(),
        }
    }
}
struct Stored(Arc<CollisionPolicy>);
pub(crate) fn is_policy_resource(world: &World, entity: Entity) -> bool {
    world.entity(entity).is_ok_and(|e| e.has::<Stored>())
}

fn pair(a: Entity, b: Entity) -> (Entity, Entity) {
    (a.min(b), a.max(b))
}
pub(super) fn snapshot(w: &World) -> Option<Arc<CollisionPolicy>> {
    w.query::<&Stored>().iter().next().map(|(_, s)| s.0.clone())
}
pub(super) fn allows(
    p: Option<&CollisionPolicy>,
    a: Entity,
    fa: CollisionSettings2D,
    b: Entity,
    fb: CollisionSettings2D,
) -> bool {
    allows_with_layer(
        p,
        a,
        fa,
        b,
        fb,
        query_layer_mask(p, fa.layer) & (1 << fb.layer.min(31)) != 0,
    )
}

fn allows_with_layer(
    p: Option<&CollisionPolicy>,
    a: Entity,
    fa: CollisionSettings2D,
    b: Entity,
    fb: CollisionSettings2D,
    layers_allow: bool,
) -> bool {
    layers_allow
        && fa.allows(fb)
        && p.is_none_or(|p| {
            !p.pairs.contains(&pair(a, b))
                && [(a, b, fa, fb), (b, a, fb, fa)].into_iter().all(
                    |(receiver, other, settings, other_settings)| {
                        p.filters.get(&receiver).is_none_or(|filter| {
                            filter(ContactFilterEvent2D {
                                receiver,
                                other,
                                settings,
                                other_settings,
                            })
                        })
                    },
                )
        })
}
#[derive(Clone, Copy, Default, Debug, PartialEq, Eq)]
pub struct ColliderLayerOverride2D {
    pub include: u32,
    pub exclude: u32,
    pub priority: i32,
}

impl ColliderLayerOverride2D {
    fn decision(self, layer: u8, matrix_allows: bool) -> Option<(i32, bool)> {
        let bit = 1 << layer.min(31);
        let allowed = (matrix_allows || self.include & bit != 0) && self.exclude & bit == 0;
        (self.include | self.exclude != 0).then_some((self.priority, allowed))
    }
}

pub fn set_collider_layer_override(
    world: &mut World,
    key: ColliderKey2D,
    value: ColliderLayerOverride2D,
) -> Result<()> {
    ensure!(key.exists(world), "Unknown collider");
    edit(world, |p| {
        if value == Default::default() {
            p.overrides.remove(&key);
        } else {
            p.overrides.insert(key, value);
        }
    });
    Ok(())
}

pub fn ignore_collider_collision(
    world: &mut World,
    a: ColliderKey2D,
    b: ColliderKey2D,
    ignore: bool,
) -> Result<()> {
    ensure!(a.exists(world) && b.exists(world), "Unknown collider pair");
    let key = (a.min(b), a.max(b));
    edit(world, |p| {
        if ignore {
            p.collider_pairs.insert(key);
        } else {
            p.collider_pairs.remove(&key);
        }
    });
    Ok(())
}

pub(super) fn components_allow(
    p: Option<&CollisionPolicy>,
    a: ColliderKey2D,
    fa: CollisionSettings2D,
    b: ColliderKey2D,
    fb: CollisionSettings2D,
) -> bool {
    if p.is_some_and(|p| p.collider_pairs.contains(&(a.min(b), a.max(b)))) {
        return false;
    }
    let matrix_allows = query_layer_mask(p, fa.layer) & (1 << fb.layer.min(31)) != 0;
    let choice = |key, settings: CollisionSettings2D, layer| {
        let mut rule = p
            .and_then(|p| p.overrides.get(&key))
            .copied()
            .unwrap_or_default();
        rule.include |= settings.body_include_layers;
        rule.exclude |= settings.body_exclude_layers;
        rule.decision(layer, matrix_allows)
    };
    let allowed = match (choice(a, fa, fb.layer), choice(b, fb, fa.layer)) {
        (None, None) => matrix_allows,
        (Some((_, v)), None) | (None, Some((_, v))) => v,
        (Some((pa, va)), Some((pb, vb))) => match pa.cmp(&pb) {
            std::cmp::Ordering::Equal => va && vb,
            std::cmp::Ordering::Greater => va,
            std::cmp::Ordering::Less => vb,
        },
    };
    allows_with_layer(p, a.entity, fa, b.entity, fb, allowed)
}
fn edit(w: &mut World, change: impl FnOnce(&mut CollisionPolicy)) {
    let e = w.query::<&Stored>().iter().next().map(|(e, _)| e);
    let e = e.unwrap_or_else(|| w.spawn((Stored(Arc::new(Default::default())),)));
    let mut stored = w.get::<&mut Stored>(e).expect("collision policy exists");
    let policy = Arc::make_mut(&mut stored.0);
    policy
        .pairs
        .retain(|(a, b)| w.contains(*a) && w.contains(*b));
    policy.overrides.retain(|k, _| k.exists(w));
    policy
        .collider_pairs
        .retain(|(a, b)| a.exists(w) && b.exists(w));
    policy.filters.retain(|e, _| w.contains(*e));
    policy.pre_solve.retain(|e, _| w.contains(*e));
    change(policy);
}
#[derive(Clone, Copy, Debug)]
pub struct ContactFilterEvent2D {
    pub receiver: Entity,
    pub other: Entity,
    pub settings: CollisionSettings2D,
    pub other_settings: CollisionSettings2D,
}
#[derive(Clone, Copy, Debug)]
pub struct PreSolveEvent2D {
    pub receiver: Entity,
    pub first: Entity,
    pub second: Entity,
    pub manifold: super::ContactManifold2D,
}
pub fn set_contact_filter(
    w: &mut World,
    receiver: Entity,
    filter: impl Fn(ContactFilterEvent2D) -> bool + Send + Sync + 'static,
) -> Result<()> {
    ensure!(w.contains(receiver), "Unknown contact filter target");
    edit(w, |p| {
        p.filters.insert(receiver, Arc::new(filter));
    });
    Ok(())
}
pub fn set_pre_solve(
    w: &mut World,
    receiver: Entity,
    callback: impl Fn(PreSolveEvent2D) -> bool + Send + Sync + 'static,
) -> Result<()> {
    ensure!(w.contains(receiver), "Unknown pre-solve target");
    edit(w, |p| {
        p.pre_solve.insert(receiver, Arc::new(callback));
    });
    Ok(())
}
pub fn clear_contact_callbacks(w: &mut World, receiver: Entity) {
    if snapshot(w)
        .is_some_and(|p| p.filters.contains_key(&receiver) || p.pre_solve.contains_key(&receiver))
    {
        edit(w, |p| {
            p.filters.remove(&receiver);
            p.pre_solve.remove(&receiver);
        });
    }
}
pub(super) fn should_solve(
    policy: Option<&CollisionPolicy>,
    first: Entity,
    second: Entity,
    manifold: super::ContactManifold2D,
) -> bool {
    policy.is_none_or(|p| {
        [first, second].into_iter().all(|receiver| {
            p.pre_solve.get(&receiver).is_none_or(|f| {
                f(PreSolveEvent2D {
                    receiver,
                    first,
                    second,
                    manifold,
                })
            })
        })
    })
}

pub fn ignore_collision(w: &mut World, a: Entity, b: Entity, ignore: bool) -> Result<()> {
    ensure!(
        a != b && w.contains(a) && w.contains(b),
        "Invalid collision pair"
    );
    edit(w, |p| {
        if ignore {
            p.pairs.insert(pair(a, b));
        } else {
            p.pairs.remove(&pair(a, b));
        }
    });
    Ok(())
}
pub fn is_collision_ignored(w: &World, a: Entity, b: Entity) -> bool {
    snapshot(w).is_some_and(|p| p.pairs.contains(&pair(a, b)))
}
pub(super) fn query_layer_mask(policy: Option<&CollisionPolicy>, layer: u8) -> u32 {
    policy.map_or(u32::MAX, |p| p.layers[usize::from(layer.min(31))])
}
pub fn layer_collision_mask(w: &World, layer: u8) -> Result<u32> {
    ensure!(layer < 32, "Invalid layer");
    Ok(query_layer_mask(snapshot(w).as_deref(), layer))
}
/// Writes both sides of each affected layer pair.
pub fn set_layer_collision_mask(w: &mut World, layer: u8, mask: u32) -> Result<()> {
    ensure!(layer < 32, "Invalid layer");
    edit(w, |p| {
        for i in 0..32 {
            if mask & (1 << i) != 0 {
                p.layers[i] |= 1 << layer;
            } else {
                p.layers[i] &= !(1 << layer);
            }
        }
        p.layers[layer as usize] = mask;
    });
    Ok(())
}
pub fn ignore_layer_collision(w: &mut World, a: u8, b: u8, ignore: bool) -> Result<()> {
    ensure!(a < 32 && b < 32, "Invalid layer");
    let old = layer_collision_mask(w, a)?;
    set_layer_collision_mask(
        w,
        a,
        if ignore {
            old & !(1 << b)
        } else {
            old | (1 << b)
        },
    )
}
pub fn is_layer_collision_ignored(w: &World, a: u8, b: u8) -> Result<bool> {
    ensure!(b < 32, "Invalid layer");
    Ok(layer_collision_mask(w, a)? & (1 << b) == 0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        components::{Collider2D, Rigidbody2D, Transform, Velocity},
        physics::{step_bodies, TriggerTracker2D},
    };
    use glam::Vec2;
    #[test]
    fn ignored_pairs_and_layer_matrix_affect_sweep_and_triggers() -> Result<()> {
        let mut w = World::new();
        let collider = Collider2D {
            half_extents: Vec2::splat(0.5),
        };
        let body = w.spawn((
            Transform::default(),
            Rigidbody2D {
                gravity_scale: 0.,
                ..Default::default()
            },
            Velocity(4. * Vec2::X),
            collider,
        ));
        let wall = w.spawn((
            Transform::at((2. * Vec2::X).extend(0.)),
            collider,
            CollisionSettings2D {
                layer: 2,
                ..Default::default()
            },
        ));
        ignore_collision(&mut w, body, wall, true)?;
        step_bodies(&mut w, 1.);
        assert_eq!(w.get::<&Transform>(body)?.position.x, 4.);
        ignore_collision(&mut w, body, wall, false)?;
        ignore_layer_collision(&mut w, 0, 2, true)?;
        assert!(is_layer_collision_ignored(&w, 2, 0)?);
        w.insert_one(wall, crate::components::TriggerZone2D)?;
        w.get::<&mut Transform>(body)?.position.x = 2.;
        let mut tracker = TriggerTracker2D::default();
        assert!(tracker.update(&w).is_empty());
        ignore_layer_collision(&mut w, 2, 0, false)?;
        assert_eq!(tracker.update(&w).len(), 1);
        Ok(())
    }
}
