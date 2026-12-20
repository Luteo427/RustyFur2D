use super::*;
use crate::object_reference::JsonObjectRef;

pub(super) struct ObjectIdentity(pub JsonObjectRef);

pub(crate) fn bind_object_identity(world: &mut World, entity: Entity) -> Result<JsonObjectRef> {
    world.set_removal_listener(|world, owner, removed| {
        if removed.is_empty() || !world.entity(owner).is_ok_and(|e| e.has::<ObjectIdentity>()) {
            return;
        }
        crate::hierarchy::component_lookup::record_removals(world, owner, removed);
    });
    if let Ok(identity) = world.get::<&ObjectIdentity>(entity) {
        return Ok(identity.0);
    }
    let reference = JsonObjectRef::allocate();
    world.insert_one(entity, ObjectIdentity(reference))?;
    Ok(reference)
}

impl RuntimeScenes {
    pub fn object_reference(&mut self, entity: Entity) -> Result<JsonObjectRef> {
        ensure!(
            self.scene_of(entity).is_some(),
            "Object has no runtime scene"
        );
        bind_object_identity(&mut self.world, entity)
    }

    pub fn resolve_object_reference(&self, reference: JsonObjectRef) -> Option<Entity> {
        if reference.is_null() {
            return None;
        }
        self.world
            .query::<&ObjectIdentity>()
            .iter()
            .find_map(|(entity, id)| (id.0 == reference).then_some(entity))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn json_references_follow_live_entities_and_do_not_rebind_to_clones() -> Result<()> {
        #[derive(Default, serde::Serialize, serde::Deserialize)]
        struct Save {
            target: JsonObjectRef,
        }
        let mut scenes = RuntimeScenes::default();
        let town = scenes.create("Town");
        let entity = scenes.spawn((crate::components::Transform::default(),))?;
        let original = scenes.object_reference(entity)?;
        let mut types = crate::json::JsonTypeRegistry::default();
        types.register::<Save>("Save")?;
        let json = crate::json::to_json(&Save { target: original }, false)?;
        let restored = types
            .from_json(Some(&json), std::any::TypeId::of::<Save>())?
            .unwrap()
            .downcast::<Save>()
            .unwrap();
        assert_eq!(restored.target, scenes.object_reference(entity)?);
        scenes.set_object_active(entity, false)?;
        assert_eq!(
            scenes.resolve_object_reference(restored.target),
            Some(entity)
        );
        let clone = scenes.instantiate_object(
            entity,
            &SceneCloneRegistry::default(),
            Instantiate2D::default(),
            None,
            None,
        )?;
        assert_ne!(scenes.object_reference(clone)?, original);
        scenes.unload(town)?;
        scenes.create("Replacement");
        let replacement = scenes.spawn(())?;
        assert_ne!(scenes.object_reference(replacement)?, original);
        assert_eq!(scenes.resolve_object_reference(restored.target), None);
        Ok(())
    }
}
