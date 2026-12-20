use super::*;
use std::{collections::HashMap, sync::Arc};

type Receiver =
    Arc<dyn Fn(&World, Entity, Option<Entity>, &AnimationEventOccurrence2D) + Send + Sync>;

/// Attach to the same entity as the animator. Each matching receiver runs in
/// registration order after sampling, with no player or sprite borrow held.
#[derive(Clone, Default)]
pub struct AnimationEventReceivers2D(HashMap<String, Vec<Receiver>>);

impl AnimationEventReceivers2D {
    pub fn on(
        &mut self,
        name: impl Into<String>,
        receive: impl Fn(&World, Entity, Option<Entity>, &AnimationEventOccurrence2D)
            + Send
            + Sync
            + 'static,
    ) {
        self.0
            .entry(name.into())
            .or_default()
            .push(Arc::new(receive));
    }
}

impl AnimationEventOccurrence2D {
    /// "." refers to the player. Relative paths prefer its children, while
    /// paths beginning with "/" start at the scene root.
    pub fn dispatch(&self, world: &World, owner: Entity) -> usize {
        let event = &self.event;
        let receivers = world
            .get::<&AnimationEventReceivers2D>(owner)
            .ok()
            .and_then(|r| r.0.get(&event.name).cloned())
            .unwrap_or_default();
        if receivers.is_empty() {
            if event.parameters.require_receiver {
                log::warn!(
                    "Animation event '{}' in '{}' has no receiver on {:?}",
                    event.name,
                    self.clip,
                    owner
                );
            }
            return 0;
        }
        let object = event
            .parameters
            .object_reference
            .as_deref()
            .and_then(|path| match path {
                "." => Some(owner),
                "" => None,
                p if p.starts_with('/') => crate::hierarchy::find_by_name(world, p),
                p => crate::hierarchy::find_child(world, owner, p)
                    .or_else(|| crate::hierarchy::find_by_name(world, p)),
            });
        for receive in &receivers {
            receive(world, owner, object, self);
        }
        receivers.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn events_resolve_children_and_release_player_before_dispatch() -> Result<()> {
        let mut world = World::new();
        let mut controller = Animator2D::from_clip(Animation::new(vec![[0.; 4]], 1.)?);
        for (time, path) in [(0.1, "Spark"), (0.4, "/Hero/Spark"), (0.7, "Missing")] {
            controller.clips[0].add_event(AnimationEvent2D {
                name: "Cue".into(),
                payload: "start".into(),
                seconds: Some(time),
                frame: 0,
                parameters: AnimationEventParameters2D {
                    object_reference: Some(path.into()),
                    integer: 5,
                    ..Default::default()
                },
            })?;
        }
        let player = AnimationPlayer2D::new(&controller)?;
        let owner = world.spawn((
            "Hero".to_owned(),
            controller,
            player,
            Vec::<(i32, Option<Entity>)>::new(),
        ));
        let child = world.spawn(("Spark".to_owned(), crate::components::SceneParent(owner)));
        let mut receivers = AnimationEventReceivers2D::default();
        receivers.on("Other", |_, _, _, _| panic!("unrelated event"));
        for i in [1, 2] {
            receivers.on("Cue", move |world, e, object, occurrence| {
                assert!(world.get::<&mut AnimationPlayer2D>(e).is_ok());
                assert_eq!(occurrence.event.payload, "start");
                world
                    .get::<&mut Vec<(i32, Option<Entity>)>>(e)
                    .unwrap()
                    .push((i * occurrence.event.parameters.integer, object));
            });
        }
        world.insert_one(owner, receivers)?;
        update_animators(&mut world, 0.5);
        update_animator(&world, owner, 0.3)?;
        assert_eq!(
            world.get::<&Vec<(i32, Option<Entity>)>>(owner)?.as_slice(),
            &[
                (5, Some(child)),
                (10, Some(child)),
                (5, Some(child)),
                (10, Some(child)),
                (5, None),
                (10, None)
            ]
        );
        assert_eq!(
            world
                .get::<&mut AnimationPlayer2D>(owner)?
                .drain_events()
                .count(),
            3
        );
        Ok(())
    }
}
