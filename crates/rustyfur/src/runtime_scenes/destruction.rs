use super::*;
use crate::{
    assets::{resources::ResourceHandle2D, runtime_sprite::ScriptableObject2D},
    hierarchy::component_lookup::{ComponentHandle2D, ComponentRevisions},
    object_reference::JsonObjectRef,
};
use hecs::Component;
use std::any::{Any, TypeId};

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
enum Key {
    Component(Entity, TypeId, Option<usize>, JsonObjectRef),
    Asset(JsonObjectRef),
}

struct Request {
    deadline: f64,
    remove: Box<dyn FnOnce(&mut RuntimeScenes) -> bool + Send + Sync>,
}

#[derive(Default)]
pub(super) struct DestructionQueue(HashMap<Key, Request>);

fn revision<T: Component>(scene: &RuntimeScenes, handle: ComponentHandle2D) -> JsonObjectRef {
    scene
        .world
        .get::<&ComponentRevisions>(handle.entity)
        .map(|r| r.current(std::any::type_name::<T>(), handle.slot))
        .unwrap_or_default()
}

impl RuntimeScenes {
    fn schedule_removal(
        &mut self,
        key: Key,
        delay: f32,
        remove: impl FnOnce(&mut Self) -> bool + Send + Sync + 'static,
    ) -> Result<()> {
        ensure!(delay.is_finite(), "Invalid destruction delay");
        let deadline = self.elapsed + f64::from(delay.max(0.));
        self.pending_removals
            .0
            .entry(key)
            .and_modify(|q| q.deadline = q.deadline.min(deadline))
            .or_insert_with(|| Request {
                deadline,
                remove: Box::new(remove),
            });
        Ok(())
    }

    /// The selected instance, including a repeatable component on an inactive
    /// object. Use remove_in_scene when replacing components to advance their revisions.
    pub fn destroy_component_after<T: Component>(
        &mut self,
        handle: ComponentHandle2D,
        delay: f32,
    ) -> Result<()> {
        let kind = TypeId::of::<T>();
        ensure!(
            kind != TypeId::of::<crate::components::Transform>()
                && kind != TypeId::of::<SceneParent>()
                && kind != TypeId::of::<SceneId>(),
            "Hierarchy components belong to the scene object"
        );
        ensure!(
            self.scene_of(handle.entity).is_some()
                && handle.read_in_scene::<T, _>(self, |_| ()).is_some(),
            "Invalid component"
        );
        let id = revision::<T>(self, handle);
        self.schedule_removal(
            Key::Component(handle.entity, kind, handle.slot, id),
            delay,
            move |scene| revision::<T>(scene, handle) == id && handle.remove_in_scene::<T>(scene),
        )
    }

    /// Invalidate this loaded instance. A reload at the same path has a different identity.
    pub fn destroy_resource_after<T: Any + Send + Sync + ?Sized>(
        &mut self,
        handle: &ResourceHandle2D<T>,
        delay: f32,
    ) -> Result<()> {
        let id = handle
            .removable_identity()
            .context("Resource is unavailable or protected")?;
        let handle = handle.clone();
        self.schedule_removal(Key::Asset(id), delay, move |_| handle.unload())
    }

    /// Destruction invalidates every shared sprite reference but preserves the slots.
    pub fn destroy_scriptable_after(
        &mut self,
        object: &ScriptableObject2D,
        delay: f32,
    ) -> Result<()> {
        ensure!(object.is_alive(), "Object already destroyed");
        let object = object.clone();
        self.schedule_removal(Key::Asset(object.identity()), delay, move |_| {
            object.destroy()
        })
    }

    pub(super) fn finish_removals(&mut self) -> usize {
        let mut due = Vec::new();
        self.pending_removals.0.retain(|key, request| {
            if let Key::Component(owner, ..) = key {
                if !self.world.contains(*owner) {
                    return false;
                }
            }
            if request.deadline <= self.elapsed {
                due.push(*key);
            }
            true
        });
        let mut count = 0;
        for key in due {
            if let Some(q) = self.pending_removals.0.remove(&key) {
                count += usize::from((q.remove)(self));
            }
        }
        self.runtime_objects.prune();
        count
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::hierarchy::component_lookup::ComponentRegistry2D;
    #[test]
    fn component_removal_respects_pause_replacement_and_inactive_slots() -> Result<()> {
        let mut scene = RuntimeScenes::default();
        scene.create("room");
        let owner = scene.spawn(())?;
        let mut registry = ComponentRegistry2D::default();
        registry.register_repeatable("Score", || 5i16)?;
        let first = registry.add_in_scene(&mut scene, owner, "Score")?;
        let second = registry.add_in_scene(&mut scene, owner, "Score")?;
        scene.destroy_component_after::<i16>(first, 1.)?;
        assert!(first.remove_in_scene::<i16>(&mut scene));
        let replacement = registry.add_in_scene(&mut scene, owner, "Score")?;
        scene.set_object_active(owner, false)?;
        scene.destroy_component_after::<i16>(second, 3.)?;
        scene.destroy_component_after::<i16>(second, 0.5)?;
        assert_eq!(scene.finish_frame(0.)?, 0);
        assert_eq!(scene.finish_frame(0.5)?, 1);
        assert!(second.read_in_scene(&scene, |v: &i16| *v).is_none());
        assert_eq!(scene.finish_frame(1.)?, 0);
        scene.set_object_active(owner, true)?;
        assert_eq!(replacement.read_in_scene(&scene, |v: &i16| *v), Some(5));
        scene.destroy_component_after::<i16>(replacement, 2.)?;
        scene.destroy_after(owner, 0.)?;
        assert_eq!(scene.finish_frame(0.)?, 1);
        assert_eq!(scene.finish_frame(3.)?, 0);
        Ok(())
    }

    #[test]
    fn asset_removal_targets_instances_even_after_reload() -> Result<()> {
        let dir = tempfile::tempdir()?;
        let root = dir.path().join("Resources");
        std::fs::create_dir(&root)?;
        std::fs::write(root.join("note.txt"), "test")?;
        let catalog = crate::assets::resources::Resources2D::open(dir.path())?;
        let mut scene = RuntimeScenes::default();
        let old = catalog.load_handle::<String>("note")?.unwrap();
        scene.destroy_resource_after(&old, 1.)?;
        assert!(old.unload());
        let current = catalog.load_handle::<String>("note")?.unwrap();
        let object = ScriptableObject2D::new(1u8);
        let copy = object.clone();
        assert!(scene.destroy_scriptable_after(&object, f32::NAN).is_err());
        scene.destroy_scriptable_after(&object, 2.)?;
        scene.destroy_scriptable_after(&copy, -1.)?;
        assert!(object.is_alive());
        assert_eq!(scene.finish_frame(0.)?, 1);
        assert!(!copy.is_alive());
        assert_eq!(scene.finish_frame(1.)?, 0);
        assert!(current.resolve().is_some());
        scene.destroy_resource_after(&current, 0.5)?;
        assert_eq!(scene.finish_frame(0.5)?, 1);
        assert!(current.resolve().is_none());
        Ok(())
    }
}
