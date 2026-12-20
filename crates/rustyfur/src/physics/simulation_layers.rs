use super::{policy, step_bodies_with_gravity, CollisionSettings2D};
use crate::components::{Rigidbody2D, SceneParent, Transform};
use anyhow::Result;
use glam::Vec2;
use hecs::{Entity, World};
use std::collections::{HashMap, HashSet};

/// World-space source shapes, reposed relative to the body for this step only.
pub(super) struct AttachedBodyParts {
    initial: Transform,
    parts: Vec<super::ConvexShape>,
}
impl AttachedBodyParts {
    pub(super) fn at(
        &self,
        current: Transform,
        origin: Vec2,
    ) -> impl Iterator<Item = super::ConvexShape> + '_ {
        let start = self.initial.position.truncate();
        let delta = (current.rotation * self.initial.rotation.inverse())
            .to_euler(glam::EulerRot::XYZ)
            .2;
        self.parts
            .iter()
            .map(move |part| part.repositioned(start, current.position.truncate() - origin, delta))
    }
}

/// Keep one instance per physics domain between scripted simulation calls.
#[derive(Default)]
pub struct SimulationEvents2D {
    pub collisions: super::CollisionTracker2D,
    pub triggers: super::TriggerTracker2D,
}
impl SimulationEvents2D {
    pub fn simulate(&mut self, world: &mut World, dt: f32, gravity: Vec2, layers: u32) -> bool {
        self.simulate_domain(world, dt, gravity, layers, |_, _| true)
    }
    pub(crate) fn simulate_domain(
        &mut self,
        world: &mut World,
        dt: f32,
        gravity: Vec2,
        layers: u32,
        include: impl Fn(&World, Entity) -> bool,
    ) -> bool {
        if !dt.is_finite() || dt < 0. || !gravity.is_finite() {
            return false;
        }
        self.triggers.begin_step(world);
        if !simulate_selected(world, dt, gravity, layers, &include) {
            return false;
        }
        // Pairs outside the layer mask are frozen. Deleted or transferred
        // colliders must still retire from this domain's contact cache.
        let mut frozen = HashSet::new();
        if layers != u32::MAX {
            for (e, settings) in world.query::<Option<&CollisionSettings2D>>().iter() {
                if include(world, e)
                    && layers & (1u32 << settings.map_or(0, |s| s.layer.min(31))) == 0
                {
                    frozen.insert(e);
                }
            }
            for (e, _) in world
                .query::<&SceneParent>()
                .without::<&Rigidbody2D>()
                .iter()
            {
                let mut cursor = e;
                let mut seen = HashSet::new();
                while let Ok(parent) = world.get::<&SceneParent>(cursor) {
                    cursor = parent.0;
                    if !seen.insert(cursor) {
                        break;
                    }
                    if world.entity(cursor).is_ok_and(|r| r.has::<Rigidbody2D>()) {
                        if frozen.contains(&cursor) {
                            frozen.insert(e);
                        }
                        break;
                    }
                }
            }
        }
        let resident = |e| world.contains(e) && include(world, e);
        self.collisions.retain_domain(resident);
        self.triggers.retain_domain(resident);
        let selected = |e| resident(e) && !frozen.contains(&e);
        self.collisions.update_selected(world, selected);
        self.triggers.update_selected(world, selected);
        super::callbacks::dispatch(world, &self.collisions, &self.triggers);
        true
    }
}

/// Advance selected layers of bodies, colliders and effectors. A zero mask is a valid empty step.
pub fn simulate_layers(world: &mut World, dt: f32, gravity: Vec2, layers: u32) -> bool {
    if !dt.is_finite() || dt < 0. || !gravity.is_finite() {
        return false;
    }
    if layers == u32::MAX && world.query::<&SceneParent>().iter().next().is_none() {
        step_bodies_with_gravity(world, dt, gravity);
        return true;
    }
    simulate_selected(world, dt, gravity, layers, |_, _| true)
}

pub(crate) fn simulate_selected(
    world: &mut World,
    dt: f32,
    gravity: Vec2,
    layers: u32,
    include: impl Fn(&World, Entity) -> bool,
) -> bool {
    if !dt.is_finite() || dt < 0. || !gravity.is_finite() {
        return false;
    }
    if layers == 0 || dt == 0. {
        return true;
    }
    let mut excluded: HashSet<_> = world
        .query::<Option<&CollisionSettings2D>>()
        .iter()
        .filter(|(e, settings)| {
            let layer = settings.map_or(0, |s| s.layer.min(31));
            (layers & (1u32 << layer) == 0 || !include(world, *e))
                && !policy::is_policy_resource(world, *e)
        })
        .map(|(e, _)| e)
        .collect();
    if world.query::<&SceneParent>().iter().next().is_none() {
        with_excluded(world, excluded.into_iter().collect(), |world| {
            step_bodies_with_gravity(world, dt, gravity)
        });
        return true;
    }
    let mut children = Vec::new();
    for (e, _) in world
        .query::<(&SceneParent, &Transform)>()
        .without::<&Rigidbody2D>()
        .iter()
    {
        let mut current = e;
        let mut seen = HashSet::new();
        while let Ok(parent) = world.get::<&SceneParent>(current) {
            current = parent.0;
            if !seen.insert(current) {
                break;
            }
            if world.entity(current).is_ok_and(|r| r.has::<Rigidbody2D>()) {
                if include(world, e) && !excluded.contains(&current) {
                    if let Ok(t) = world.get::<&Transform>(current) {
                        children.push((e, current, *t));
                    }
                }
                break;
            }
        }
    }
    let mut attached = HashMap::new();
    for (e, owner, parts) in super::contacts::attached_parts(world) {
        if excluded.insert(e) && !excluded.contains(&owner) && !parts.is_empty() {
            if let Ok(t) = world.get::<&Transform>(owner) {
                attached
                    .entry(owner)
                    .or_insert_with(|| AttachedBodyParts {
                        initial: *t,
                        parts: Vec::new(),
                    })
                    .parts
                    .extend(parts);
            }
        }
    }
    {
        let mut partition = PhysicsPartition::new(world);
        for e in excluded {
            partition
                .hold(e)
                .expect("exclusive access to selected world");
        }
        for (e, parts) in attached {
            partition
                .world
                .insert_one(e, parts)
                .expect("body still present");
            partition.attached.push(e);
        }
        step_bodies_with_gravity(partition.world, dt, gravity);
    }
    // Even an excluded child layer follows its parent visually. Nested bodies
    // define separate simulation roots and never receive this delta twice.
    for (e, body, old) in children {
        let Ok(current) = world.get::<&Transform>(body).map(|p| *p) else {
            continue;
        };
        if current == old {
            continue;
        }
        let delta = current.rotation * old.rotation.inverse();
        if let Ok(mut t) = world.get::<&mut Transform>(e) {
            t.position = current.position + delta * (t.position - old.position);
            t.rotation = (delta * t.rotation).normalize();
        }
    }
    true
}

pub(super) fn with_excluded<T>(
    world: &mut World,
    excluded: Vec<Entity>,
    step: impl FnOnce(&mut World) -> T,
) -> T {
    if excluded.is_empty() {
        return step(world);
    }
    let mut partition = PhysicsPartition::new(world);
    for e in excluded {
        partition
            .hold(e)
            .expect("entity collected under exclusive world access");
    }
    step(partition.world)
}

/// Keep generational IDs occupied while temporarily excluding components from the solver.
/// Drop also restores all excluded entities if a game contact callback unwinds.
struct PhysicsPartition<'a> {
    world: &'a mut World,
    held: World,
    entities: Vec<Entity>,
    attached: Vec<Entity>,
}
impl<'a> PhysicsPartition<'a> {
    fn new(world: &'a mut World) -> Self {
        Self {
            world,
            held: World::new(),
            entities: Vec::new(),
            attached: Vec::new(),
        }
    }
    fn hold(&mut self, e: Entity) -> Result<()> {
        let contents = self.world.take(e)?;
        self.held.spawn_at(e, contents);
        self.world.spawn_at(e, ());
        self.entities.push(e);
        Ok(())
    }
}
impl Drop for PhysicsPartition<'_> {
    fn drop(&mut self) {
        for &e in &self.attached {
            let _ = self.world.remove_one::<AttachedBodyParts>(e);
        }
        for &e in &self.entities {
            self.world
                .spawn_at(e, self.held.take(e).expect("held entity must exist"));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::components::{Collider2D, Rigidbody2D, Transform, Velocity};
    #[test]
    fn paused_contacts_resume_without_a_second_enter() {
        use super::super::CollisionEventKind2D::{Enter, Exit, Stay};
        let mut world = World::new();
        let body = world.spawn((
            Transform::default(),
            Rigidbody2D::default(),
            Velocity(Vec2::ZERO),
        ));
        let shape = Collider2D {
            half_extents: Vec2::splat(0.5),
        };
        world.spawn((
            Transform::default(),
            SceneParent(body),
            shape,
            CollisionSettings2D {
                layer: 5,
                ..Default::default()
            },
        ));
        let wall = world.spawn((Transform::at(glam::vec3(1., 0., 0.)), shape));
        let mut frame = SimulationEvents2D::default();
        for (mask, expected) in [
            (33, Some(Enter)),
            (1, None),
            (0, None),
            (32, None),
            (33, Some(Stay)),
            (1, None),
            (33, Some(Exit)),
        ] {
            if expected == Some(Exit) {
                world.get::<&mut Transform>(wall).unwrap().position.x = 5.;
            }
            assert!(frame.simulate(&mut world, 0.02, Vec2::ZERO, mask));
            assert_eq!(
                frame
                    .collisions
                    .events()
                    .iter()
                    .map(|e| e.kind)
                    .collect::<Vec<_>>(),
                expected.into_iter().collect::<Vec<_>>()
            );
            assert_eq!(
                frame.collisions.component_events().first().map(|e| e.kind),
                expected
            );
        }
    }

    #[test]
    fn omitted_layers_neither_advance_nor_stop_moving_bodies() {
        let mut world = World::new();
        let body = world.spawn((
            Transform::default(),
            Rigidbody2D::default(),
            Velocity(Vec2::X),
            Collider2D {
                half_extents: Vec2::splat(0.5),
            },
            CollisionSettings2D {
                layer: 3,
                ..Default::default()
            },
        ));
        world.spawn((
            Transform::at(glam::vec3(1.3, 0., 0.)),
            Collider2D {
                half_extents: Vec2::splat(0.5),
            },
            CollisionSettings2D {
                layer: 4,
                ..Default::default()
            },
        ));
        assert!(!simulate_layers(&mut world, -0.2, Vec2::ZERO, 8));
        assert!(simulate_layers(&mut world, 0., Vec2::ZERO, 8));
        assert!(simulate_layers(&mut world, 0.2, Vec2::ZERO, 0));
        assert_eq!(world.get::<&Transform>(body).unwrap().position.x, 0.);
        for _ in 0..3 {
            assert!(simulate_layers(&mut world, 0.2, Vec2::ZERO, 8));
        }
        assert!((world.get::<&Transform>(body).unwrap().position.x - 0.6).abs() < 1e-6);
    }

    #[test]
    fn body_and_child_shape_have_independent_layer_selection() {
        for mask in [0, 8, 16, 24, 32, 40, 48, 56, u32::MAX] {
            let mut world = World::new();
            let layer = |layer| CollisionSettings2D {
                layer,
                ..Default::default()
            };
            let body = world.spawn((
                Transform::default(),
                Rigidbody2D::default(),
                Velocity(2. * Vec2::X),
                layer(3),
            ));
            let shape = Collider2D {
                half_extents: Vec2::splat(0.5),
            };
            let child = world.spawn((Transform::default(), SceneParent(body), shape, layer(5)));
            world.spawn((Transform::at(glam::vec3(1.1, 0., 0.)), shape, layer(4)));
            for _ in 0..5 {
                assert!(simulate_layers(&mut world, 0.1, Vec2::ZERO, mask));
                assert_eq!(
                    world.get::<&Transform>(body).unwrap().position,
                    world.get::<&Transform>(child).unwrap().position
                );
                assert!(!world.entity(body).unwrap().has::<AttachedBodyParts>());
            }
            let x = world.get::<&Transform>(body).unwrap().position.x;
            let expected = if mask & 8 == 0 {
                0.
            } else if mask & 56 == 56 {
                0.09831
            } else {
                1.
            };
            assert!((x - expected).abs() < 0.005, "mask {mask} x={x}");
            assert_eq!(
                world.get::<&Collider2D>(child).unwrap().half_extents,
                shape.half_extents
            );
        }
    }
}
