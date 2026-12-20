use super::*;
use crate::{
    assets::runtime_sprite::ScriptableObject2D,
    hierarchy::component_lookup::{ComponentHandle2D, ComponentRegistry2D},
    object_reference::JsonObjectRef,
};
use std::any::{Any, TypeId};

/// Search flags for the editor runtime. Only DontSaveInEditor filters these queries.
#[derive(Clone, Copy, Default, PartialEq, Eq, Debug)]
pub struct ObjectHideFlags2D(pub u32);
impl ObjectHideFlags2D {
    pub const HIDE_IN_HIERARCHY: Self = Self(1);
    pub const DONT_SAVE_IN_EDITOR: Self = Self(4);
    pub const DONT_SAVE_IN_BUILD: Self = Self(16);
    pub const DONT_UNLOAD_UNUSED_ASSET: Self = Self(32);
    pub const DONT_SAVE: Self = Self(4 | 16 | 32);

    pub(crate) fn searchable(self) -> bool {
        self.0 & Self::DONT_SAVE_IN_EDITOR.0 == 0
    }
}

#[derive(Clone)]
pub enum FoundObject2D {
    Entity(Entity),
    Component(ComponentHandle2D),
    Asset(ScriptableObject2D),
}

#[derive(Default)]
pub(super) struct RuntimeObjects(HashMap<JsonObjectRef, (ScriptableObject2D, ObjectHideFlags2D)>);
impl RuntimeObjects {
    pub(super) fn prune(&mut self) {
        self.0.retain(|_, (value, _)| value.is_alive());
    }
}

impl RuntimeScenes {
    /// Runtime objects are owned by this scene set and survive individual scene
    /// unloads. File-backed resources do not enter the search just by loading.
    pub fn create_runtime_object<T: Any + Send + Sync>(&mut self, value: T) -> ScriptableObject2D {
        let object = ScriptableObject2D::new(value);
        self.runtime_objects
            .0
            .insert(object.identity(), (object.clone(), Default::default()));
        object
    }

    /// Register a pre-existing runtime instance or change its search flags.
    pub fn register_runtime_object(
        &mut self,
        object: &ScriptableObject2D,
        flags: ObjectHideFlags2D,
    ) -> Result<()> {
        ensure!(object.is_alive(), "Cannot register a destroyed object");
        self.runtime_objects
            .0
            .insert(object.identity(), (object.clone(), flags));
        Ok(())
    }

    pub(crate) fn searchable(&self, owner: Entity, include_inactive: bool) -> bool {
        self.scene_of(owner).is_some()
            && (include_inactive || self.active_in_hierarchy(owner))
            && self
                .with_component::<ObjectHideFlags2D, _>(owner, |flags| flags.searchable())
                .unwrap_or(true)
    }

    /// Pass Entity for GameObjects, a component type for components, or the
    /// concrete payload type for assets. Enumeration order is unspecified.
    pub fn find_objects<T: Any>(&self, include_inactive: bool) -> Vec<FoundObject2D> {
        self.find_objects_by_type(TypeId::of::<T>(), include_inactive)
    }
    pub fn find_any_object<T: Any>(&self, include_inactive: bool) -> Option<FoundObject2D> {
        self.find_any_object_by_type(TypeId::of::<T>(), include_inactive)
    }
    pub fn find_objects_by_type(&self, kind: TypeId, include_inactive: bool) -> Vec<FoundObject2D> {
        self.search_objects(&[kind], include_inactive, false)
    }
    pub fn find_any_object_by_type(
        &self,
        kind: TypeId,
        include_inactive: bool,
    ) -> Option<FoundObject2D> {
        self.search_objects(&[kind], include_inactive, true).pop()
    }
    pub fn find_component_family(
        &self,
        registry: &ComponentRegistry2D,
        name: &str,
        include_inactive: bool,
    ) -> Vec<FoundObject2D> {
        let Some(kinds) = registry.types(name) else {
            return vec![];
        };
        self.search_objects(kinds, include_inactive, false)
    }

    fn search_objects(
        &self,
        kinds: &[TypeId],
        include_inactive: bool,
        any: bool,
    ) -> Vec<FoundObject2D> {
        let mut results = Vec::new();
        let mut components = Vec::new();
        for row in self.world.iter() {
            let owner = row.entity();
            if !self.searchable(owner, include_inactive) {
                continue;
            }
            for &kind in kinds {
                if kind == TypeId::of::<Entity>() {
                    results.push(FoundObject2D::Entity(owner));
                } else {
                    ComponentRegistry2D::append_scene_instances(self, owner, kind, &mut components);
                    results.extend(components.drain(..).map(FoundObject2D::Component));
                }
                if any && !results.is_empty() {
                    results.truncate(1);
                    return results;
                }
            }
        }
        for (asset, flags) in self.runtime_objects.0.values() {
            if flags.searchable()
                && asset
                    .payload_type()
                    .is_some_and(|kind| kinds.contains(&kind))
            {
                results.push(FoundObject2D::Asset(asset.clone()));
                if any {
                    break;
                }
            }
        }
        results
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::assets::{
        TextureAsset,
        runtime_sprite::{RuntimeSprite2D, SpriteCreate2D},
    };
    use std::sync::Arc;

    #[test]
    fn editor_search_includes_runtime_assets_repeatable_components_and_inactive_owners()
    -> Result<()> {
        struct ProbeBox;
        struct Custom;
        let mut scene = RuntimeScenes::default();
        let id = scene.create("A");
        let host = scene.spawn(())?;
        let hidden = scene.spawn(())?;
        let mut registry = ComponentRegistry2D::default();
        registry.register_repeatable("ProbeBox", || ProbeBox)?;
        registry.register_family("ProbeCollider", &["ProbeBox"])?;
        for e in [host, host, hidden] {
            registry.add_in_scene(&mut scene, e, "ProbeBox")?;
        }
        scene.set_object_active(hidden, false)?;
        let tex = Arc::new(TextureAsset {
            width: 4,
            height: 4,
            rgba: vec![255; 64],
        });
        let sprite = scene.create_runtime_object(RuntimeSprite2D::create(
            tex.clone(),
            SpriteCreate2D::new([0, 0, 4, 4], glam::Vec2::splat(0.5)),
        )?);
        let texture = ScriptableObject2D::from_shared(tex);
        let custom = scene.create_runtime_object(Custom);
        let mut n = 0;
        for line in include_str!("unity_search.txt").lines() {
            let mut fields = line.split_whitespace();
            let flags = match fields.next().unwrap() {
                "None" => ObjectHideFlags2D::default(),
                "HideInHierarchy" => ObjectHideFlags2D::HIDE_IN_HIERARCHY,
                "DontSaveInEditor" => ObjectHideFlags2D::DONT_SAVE_IN_EDITOR,
                "DontSaveInBuild" => ObjectHideFlags2D::DONT_SAVE_IN_BUILD,
                "DontUnloadUnusedAsset" => ObjectHideFlags2D::DONT_UNLOAD_UNUSED_ASSET,
                "DontSave" => ObjectHideFlags2D::DONT_SAVE,
                _ => panic!("{line}"),
            };
            scene.world_mut().insert_one(host, flags)?;
            for asset in [&sprite, &texture, &custom] {
                scene.register_runtime_object(asset, flags)?;
            }
            let include = fields.next().unwrap() == "Include";
            let name = fields.next().unwrap();
            let expected = fields.next().unwrap().parse::<usize>()?;
            let count = match name {
                "Collider2D" => scene
                    .find_component_family(&registry, "ProbeCollider", include)
                    .len(),
                "BoxCollider2D" => scene.find_objects::<ProbeBox>(include).len(),
                "GameObject" => scene.find_objects::<Entity>(include).len(),
                "RustyDestroyObject" => scene.find_objects::<Custom>(include).len(),
                "Texture2D" => scene.find_objects::<TextureAsset>(include).len(),
                "Sprite" => scene.find_objects::<RuntimeSprite2D>(include).len(),
                _ => panic!("{line}"),
            };
            assert_eq!(count, expected, "{line}");
            assert_eq!(
                scene.find_any_object::<ProbeBox>(include).is_some(),
                scene.find_objects::<ProbeBox>(include).len() > 0
            );
            assert_eq!(
                scene
                    .find_any_object_by_type(TypeId::of::<Custom>(), include)
                    .is_some(),
                flags.searchable()
            );
            n += 1;
        }
        assert_eq!(n, 72);
        scene.register_runtime_object(&custom, Default::default())?;
        scene.unload(id)?;
        assert!(scene.find_objects::<Entity>(true).is_empty());
        assert_eq!(scene.find_objects::<Custom>(false).len(), 1);
        scene.destroy_scriptable_after(&custom, 0.)?;
        assert!(scene.find_any_object::<Custom>(true).is_some());
        scene.finish_frame(0.)?;
        assert!(scene.find_any_object::<Custom>(true).is_none());
        Ok(())
    }
}
