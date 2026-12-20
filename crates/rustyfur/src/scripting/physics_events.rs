use super::*;
use crate::physics::{
    CollisionEventKind2D, CollisionTracker2D, TriggerEventKind2D, TriggerTracker2D,
};

impl ScriptSystem {
    pub fn physics_events(
        &mut self,
        world: &World,
        collisions: &CollisionTracker2D,
        triggers: &TriggerTracker2D,
        dt: f32,
    ) {
        if !self.files.values().any(|f| {
            f.program.as_ref().is_some_and(|p| p.physics.is_some()) && !f.states.is_empty()
        }) {
            return;
        }
        let mut deliver = |entity: Entity, phase: u32, event: ScriptPhysicsEvent| {
            if world
                .get::<&crate::network::RemoteAuthority2D>(entity)
                .is_ok()
                || world
                    .get::<&crate::motion::InactiveSceneObject>(entity)
                    .is_ok()
            {
                return;
            }
            let Ok(scripts) = world.get::<&RustScripts>(entity) else {
                return;
            };
            for path in &scripts.0 {
                let Some(file) = self.files.get_mut(path) else {
                    continue;
                };
                let Some(entry) = file.program.as_ref().and_then(|p| p.physics) else {
                    continue;
                };
                let Some(state) = file.states.get_mut(&entity).filter(|s| s.enabled) else {
                    continue;
                };
                if !with_frame(
                    world,
                    entity,
                    dt,
                    Vec2::ZERO,
                    state,
                    |frame| unsafe { entry(phase, frame, &event) } == 1,
                ) {
                    log::error!("Script {path}: physics callback failed");
                }
            }
        };
        let mut contacts = Vec::new();
        for event in collisions.component_events() {
            let phase = match event.kind {
                CollisionEventKind2D::Enter => 0,
                CollisionEventKind2D::Stay => 1,
                CollisionEventKind2D::Exit => 2,
            };
            for reverse in [false, true] {
                let (owner, message) = collision_message(event, reverse, &mut contacts);
                deliver(owner, phase, message);
            }
        }
        let mut visited = std::collections::HashSet::new();
        let mut trigger = |a: Entity, b: Entity, phase: u32| {
            if !visited.insert((a.min(b), a.max(b), phase)) {
                return;
            }
            deliver(
                a,
                phase,
                ScriptPhysicsEvent {
                    other_entity: b.to_bits().get(),
                    ..Default::default()
                },
            );
            deliver(
                b,
                phase,
                ScriptPhysicsEvent {
                    other_entity: a.to_bits().get(),
                    ..Default::default()
                },
            );
        };
        for event in triggers.events() {
            trigger(
                event.trigger,
                event.other,
                match event.kind {
                    TriggerEventKind2D::Enter => 3,
                    TriggerEventKind2D::Exit => 5,
                },
            );
        }
        for &(a, b) in triggers.stays() {
            trigger(a, b, 4);
        }
        for (entity, samples) in world.query::<&crate::motion::JointReactions2D>().iter() {
            for s in samples.0.iter().filter(|s| s.broke) {
                deliver(
                    entity,
                    6,
                    ScriptPhysicsEvent {
                        joint_rule_index: s.rule_index as u64,
                        joint_force: s.force(dt).unwrap_or_default().to_array(),
                        ..Default::default()
                    },
                );
            }
        }
    }
}

fn kind(value: crate::physics::ColliderKind2D) -> ScriptColliderKind {
    use crate::physics::ColliderKind2D::*;
    match value {
        Box => ScriptColliderKind::Box,
        Circle => ScriptColliderKind::Circle,
        Capsule => ScriptColliderKind::Capsule,
        Polygon => ScriptColliderKind::Polygon,
        Edge => ScriptColliderKind::Edge,
        Compound => ScriptColliderKind::Compound,
        Tilemap => ScriptColliderKind::Tilemap,
    }
}

fn collision_message<'a>(
    event: &crate::physics::ColliderCollisionEvent2D,
    reverse: bool,
    contacts: &'a mut Vec<ScriptContact2D>,
) -> (Entity, ScriptPhysicsEvent<'a>) {
    let (own, other, sign) = if reverse {
        (event.second, event.first, -1.)
    } else {
        (event.first, event.second, 1.)
    };
    contacts.clear();
    contacts.extend(event.contacts.iter().map(|p| ScriptContact2D {
        point: p.position.to_array(),
        normal: (p.normal * sign).to_array(),
        relative_velocity: (p.relative_velocity * sign).to_array(),
        separation: p.separation,
        normal_impulse: p.normal_impulse,
        tangent_impulse: p.tangent_impulse,
    }));
    let mut message = ScriptPhysicsEvent {
        own_collider: kind(own.kind),
        other_collider: kind(other.kind),
        other_entity: other.entity.to_bits().get(),
        contacts: contacts.as_slice().into(),
        ..Default::default()
    };
    for (point, contact) in message.points.iter_mut().zip(contacts.iter()) {
        *point = contact.point;
        message.point_count += 1;
    }
    if let Some(first) = contacts.first() {
        message.normal = first.normal;
        message.relative_velocity = first.relative_velocity;
        message.penetration = contacts.iter().map(|c| -c.separation).fold(0., f32::max);
    }
    (own.entity, message)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::components::{CircleCollider2D, Collider2D, Rigidbody2D};

    #[test]
    fn component_callbacks_split_lifetimes_and_orient_contacts_for_each_receiver() -> Result<()> {
        let mut world = World::new();
        let shape = Collider2D {
            half_extents: Vec2::ONE,
        };
        let a = world.spawn((
            Transform::default(),
            Rigidbody2D::default(),
            shape,
            CircleCollider2D {
                radius: 1.,
                offset: Vec2::ZERO,
            },
            Velocity(Vec2::new(1., 0.2)),
        ));
        let b = world.spawn((Transform::at((1.5 * Vec2::X).extend(0.)), shape));
        let mut tracker = CollisionTracker2D::default();
        let mut buf = Vec::new();
        let mut recorded = Vec::new();
        let mut record = |frame: &CollisionTracker2D| {
            let start = recorded.len();
            for pair in frame.component_events() {
                let phase = match pair.kind {
                    CollisionEventKind2D::Enter => "enter",
                    CollisionEventKind2D::Stay => "stay",
                    CollisionEventKind2D::Exit => "exit",
                };
                for reverse in [false, true] {
                    let mut scratch = Vec::new();
                    let (owner, msg) = collision_message(pair, reverse, &mut scratch);
                    let name = |bits| if bits == a.to_bits().get() { "A" } else { "B" };
                    let own = name(owner.to_bits().get());
                    let other = name(msg.other_entity);
                    recorded.push(format!(
                        "{phase} {own} {other} {own} {}",
                        msg.contacts.len()
                    ));
                }
            }
            recorded[start..].sort();
        };
        for phase in [CollisionEventKind2D::Enter, CollisionEventKind2D::Stay] {
            tracker.update(&world);
            record(&tracker);
            assert_eq!(tracker.events().len(), 1);
            assert_eq!(tracker.component_events().len(), 2);
            for event in tracker.component_events() {
                assert_eq!(event.kind, phase);
                for reverse in [false, true] {
                    let (owner, message) = collision_message(event, reverse, &mut buf);
                    let (other, sign) = if owner == a { (b, -1.) } else { (a, 1.) };
                    assert_eq!(message.other_entity, other.to_bits().get());
                    assert!(!message.contacts.is_empty());
                    assert_eq!(message.relative_velocity, [sign, sign * 0.2]);
                    for c in message.contacts.iter() {
                        assert_eq!(c.normal, [sign, 0.]);
                        assert_eq!(c.relative_velocity, message.relative_velocity);
                        assert!(c.separation < 0.);
                    }
                }
            }
        }
        world.remove_one::<CircleCollider2D>(a)?;
        tracker.update(&world);
        record(&tracker);
        let events = tracker.component_events();
        assert_eq!(events.len(), 2);
        assert_eq!(events[0].kind, CollisionEventKind2D::Exit);
        let (_, exit) = collision_message(&events[0], events[0].first.entity != a, &mut buf);
        assert_eq!(exit.own_collider, ScriptColliderKind::Circle);
        assert_eq!(exit.other_collider, ScriptColliderKind::Box);
        assert!(exit.contacts.is_empty());
        assert_eq!(events[1].kind, CollisionEventKind2D::Stay);
        world.despawn(b)?;
        tracker.update(&world);
        record(&tracker);
        let mut native: Vec<_> = include_str!("unity_collider_callbacks.txt")
            .lines()
            .map(|line| {
                line.split_whitespace()
                    .take(5)
                    .collect::<Vec<_>>()
                    .join(" ")
            })
            .collect();
        for step in native.chunks_mut(4) {
            step.sort();
        }
        assert_eq!(recorded, native);
        assert_eq!(tracker.component_events().len(), 1);
        assert_eq!(
            tracker.component_events()[0].kind,
            CollisionEventKind2D::Exit
        );
        tracker.update(&world);
        assert!(tracker.component_events().is_empty());
        Ok(())
    }
}
