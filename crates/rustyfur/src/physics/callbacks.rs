//! Entity-local notifications delivered after contacts and triggers have been collected.
use super::{CollisionEvent2D, CollisionTracker2D, TriggerEventKind2D, TriggerTracker2D};
use hecs::{Entity, World};
use std::sync::Arc;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum TriggerPhase2D {
    Enter,
    Stay,
    Exit,
}
#[derive(Clone, Copy, Debug)]
pub enum PhysicsMessage2D {
    BodyUpdate(super::world::updates::BodyUpdate2D),
    JointBreak(crate::motion::JointReaction2D),
    Collision {
        other: Entity,
        event: CollisionEvent2D,
    },
    Trigger {
        other: Entity,
        phase: TriggerPhase2D,
    },
}
type Listener = Arc<dyn Fn(&World, Entity, PhysicsMessage2D) + Send + Sync>;
#[derive(Clone, Default)]
pub struct PhysicsListeners2D {
    listeners: Vec<Listener>,
}
impl PhysicsListeners2D {
    pub fn add(
        &mut self,
        listener: impl Fn(&World, Entity, PhysicsMessage2D) + Send + Sync + 'static,
    ) {
        self.listeners.push(Arc::new(listener));
    }
}
pub(crate) fn notify(world: &World, receiver: Entity, message: PhysicsMessage2D) {
    let listeners = world
        .get::<&PhysicsListeners2D>(receiver)
        .ok()
        .map(|list| list.listeners.clone());
    if let Some(listeners) = listeners {
        for f in listeners {
            f(world, receiver, message);
        }
    }
}
/// Contact events retain canonical entity order. The other field is relative to each receiver.
pub fn dispatch(world: &World, contacts: &CollisionTracker2D, triggers: &TriggerTracker2D) {
    if world.query::<&PhysicsListeners2D>().iter().next().is_none() {
        return;
    }
    let send = |receiver, message| notify(world, receiver, message);
    for &event in contacts.events() {
        send(
            event.first,
            PhysicsMessage2D::Collision {
                other: event.second,
                event,
            },
        );
        send(
            event.second,
            PhysicsMessage2D::Collision {
                other: event.first,
                event,
            },
        );
    }
    let mut delivered = std::collections::HashSet::new();
    let mut trigger = |a: Entity, b: Entity, phase| {
        if !delivered.insert((a.min(b), a.max(b), phase)) {
            return;
        }
        send(a, PhysicsMessage2D::Trigger { other: b, phase });
        send(b, PhysicsMessage2D::Trigger { other: a, phase });
    };
    for event in triggers.events() {
        trigger(
            event.trigger,
            event.other,
            match event.kind {
                TriggerEventKind2D::Enter => TriggerPhase2D::Enter,
                TriggerEventKind2D::Exit => TriggerPhase2D::Exit,
            },
        );
    }
    for &(a, b) in triggers.stays() {
        trigger(a, b, TriggerPhase2D::Stay);
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::components::{Collider2D, Transform, TriggerZone2D, Velocity};
    use glam::Vec2;
    #[test]
    fn both_participants_receive_enter_stay_and_exit() {
        let mut world = World::new();
        let log = Arc::new(std::sync::Mutex::new(Vec::new()));
        let mut listeners = PhysicsListeners2D::default();
        let out = log.clone();
        listeners.add(move |_, entity, msg| {
            if let PhysicsMessage2D::Trigger { other, phase } = msg {
                out.lock().unwrap().push((entity, other, phase));
            }
        });
        let shape = Collider2D {
            half_extents: Vec2::ONE,
        };
        let a = world.spawn((
            Transform::default(),
            shape,
            TriggerZone2D,
            listeners.clone(),
        ));
        let b = world.spawn((Transform::default(), shape, Velocity(Vec2::ZERO), listeners));
        let c = CollisionTracker2D::default();
        let mut t = TriggerTracker2D::default();
        for x in [0., 0., 5.] {
            world.get::<&mut Transform>(b).unwrap().position.x = x;
            t.update(&world);
            dispatch(&world, &c, &t);
        }
        assert_eq!(
            &*log.lock().unwrap(),
            &[
                (a, b, TriggerPhase2D::Enter),
                (b, a, TriggerPhase2D::Enter),
                (a, b, TriggerPhase2D::Stay),
                (b, a, TriggerPhase2D::Stay),
                (a, b, TriggerPhase2D::Exit),
                (b, a, TriggerPhase2D::Exit)
            ]
        );
    }
}
