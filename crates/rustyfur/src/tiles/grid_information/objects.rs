use super::{CellProperty, GridInformation};
use crate::{
    components::SceneParent,
    hierarchy::component_lookup::{ComponentHandle2D, ComponentRevisions},
    object_reference::JsonObjectRef,
    runtime_scenes::RuntimeScenes,
    tiles::{Grid2D, Tilemap2D},
};
use anyhow::{Context, Result};
use hecs::{Component, Entity};
use serde::{Deserialize, Serialize};
use std::{any::type_name, collections::HashSet};

/// A session-local handle. Keeping a handle after destruction preserves its identity.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct GridSceneObject {
    #[serde(skip)]
    owner: JsonObjectRef,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    scene_index: Option<usize>,
    component: Option<String>,
    #[serde(default)]
    slot: Option<usize>,
    #[serde(skip)]
    revision: JsonObjectRef,
}

/// Reference categories accepted by the object overload. Asset paths use the project's loader.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GridObjectProperty {
    Asset(String),
    Scene(GridSceneObject),
    Resource(crate::assets::resources::ResourceObjectRef2D),
}

impl Serialize for GridSceneObject {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        use serde::ser::{Error, SerializeStruct};
        if !self.owner.is_null() && self.scene_index.is_none() {
            return Err(S::Error::custom(
                "Capture the grid references with snapshot_scene_objects before saving",
            ));
        }
        let mut fields = serializer.serialize_struct("GridSceneObject", 3)?;
        fields.serialize_field("scene_index", &self.scene_index)?;
        fields.serialize_field("component", &self.component)?;
        fields.serialize_field("slot", &self.slot)?;
        fields.end()
    }
}

impl GridSceneObject {
    pub fn entity(scenes: &mut RuntimeScenes, entity: Entity) -> Result<Self> {
        Ok(Self {
            owner: scenes.object_reference(entity)?,
            scene_index: None,
            component: None,
            revision: JsonObjectRef::default(),
            slot: None,
        })
    }

    pub fn component<T: Component>(scenes: &mut RuntimeScenes, entity: Entity) -> Result<Self> {
        Self::component_handle::<T>(
            scenes,
            ComponentHandle2D {
                entity,
                component_type: std::any::TypeId::of::<T>(),
                slot: None,
            },
        )
    }

    pub fn component_handle<T: Component>(
        scenes: &mut RuntimeScenes,
        handle: ComponentHandle2D,
    ) -> Result<Self> {
        handle
            .read_in_scene::<T, _>(scenes, |_| ())
            .context("Missing grid reference target component")?;
        let revision = scenes
            .with_component::<ComponentRevisions, _>(handle.entity, |r| {
                r.current(type_name::<T>(), handle.slot)
            })
            .unwrap_or_default();
        Ok(Self {
            owner: scenes.object_reference(handle.entity)?,
            scene_index: None,
            component: Some(type_name::<T>().into()),
            slot: handle.slot,
            revision,
        })
    }

    pub fn resolve_entity(&self, scenes: &RuntimeScenes) -> Option<Entity> {
        if self.component.is_some() {
            return None;
        }
        scenes.resolve_object_reference(self.owner)
    }

    fn resolve_owner(&self, scenes: &RuntimeScenes) -> Option<Entity> {
        let owner = scenes.resolve_object_reference(self.owner)?;
        if let Some(name) = self.component.as_deref() {
            let revision = scenes
                .with_component::<ComponentRevisions, _>(owner, |r| r.current(name, self.slot))
                .unwrap_or_default();
            if self.revision != revision {
                return None;
            }
        }
        Some(owner)
    }

    pub fn with_component<T: Component, R>(
        &self,
        scenes: &RuntimeScenes,
        read: impl FnOnce(&T) -> R,
    ) -> Option<R> {
        if self.component.as_deref()? != type_name::<T>() {
            return None;
        }
        ComponentHandle2D {
            entity: self.resolve_owner(scenes)?,
            component_type: std::any::TypeId::of::<T>(),
            slot: self.slot,
        }
        .read_in_scene(scenes, read)
    }
}

impl RuntimeScenes {
    /// Write on the receiving GridInformation after checking its current grid ancestry.
    pub fn set_grid_scene_object(
        &mut self,
        receiver: Entity,
        cell: [i32; 3],
        name: Option<&str>,
        value: Option<GridSceneObject>,
    ) -> Result<bool> {
        self.set_grid_object_property(receiver, cell, name, value.map(GridObjectProperty::Scene))
    }

    pub fn set_grid_object_property(
        &mut self,
        receiver: Entity,
        cell: [i32; 3],
        name: Option<&str>,
        value: Option<GridObjectProperty>,
    ) -> Result<bool> {
        let Some(value) = value else { return Ok(false) };
        let mut current = receiver;
        let mut seen = HashSet::new();
        loop {
            let searchable = self.active_in_hierarchy(current);
            if searchable
                && self.with_component::<Grid2D, _>(current, |_| ()).is_some()
                && self
                    .with_component::<crate::tiles::InheritedTileGrid, _>(current, |_| ())
                    .is_none()
            {
                break;
            }
            if !seen.insert(current) {
                return Ok(false);
            }
            let Some(parent) = self.with_component::<SceneParent, _>(current, |parent| parent.0)
            else {
                return Ok(false);
            };
            current = parent;
        }
        let property = match value {
            GridObjectProperty::Asset(path) => CellProperty::Asset(path),
            GridObjectProperty::Scene(target) => CellProperty::Object(target),
            GridObjectProperty::Resource(target) => CellProperty::Resource(target),
        };
        let write = |info: &mut GridInformation| -> Result<bool> {
            if name.is_none() && info.is_empty() {
                info.initialized_empty = true;
            }
            info.set(cell, name.context("Missing grid property name")?, property);
            Ok(true)
        };
        if self
            .with_component::<GridInformation, _>(receiver, |_| ())
            .is_some()
        {
            self.with_component_mut(receiver, write)
                .unwrap_or(Ok(false))
        } else if self
            .with_component::<crate::object_components::GridInformation2D, _>(receiver, |_| ())
            .is_some()
        {
            self.with_component_mut::<crate::object_components::GridInformation2D, _>(
                receiver,
                |grid| write(&mut grid.1),
            )
            .unwrap_or(Ok(false))
        } else {
            self.with_component_mut::<Tilemap2D, _>(receiver, |map| write(&mut map.information))
                .unwrap_or(Ok(false))
        }
    }
}

impl GridInformation {
    /// Capture local references against the same ordered entity list returned by Scene::spawn.
    /// A destroyed target is saved as a missing object, preserving its property key.
    pub fn snapshot_scene_objects(
        &self,
        scenes: &RuntimeScenes,
        entities: &[Entity],
    ) -> Result<Self> {
        let mut snapshot = self.clone();
        for value in snapshot
            .properties
            .values_mut()
            .flat_map(|cells| cells.values_mut())
        {
            if let CellProperty::Object(target) = value {
                if target.owner.is_null() {
                    continue;
                }
                target.scene_index = target
                    .resolve_owner(scenes)
                    .map(|entity| {
                        entities
                            .iter()
                            .position(|&e| e == entity)
                            .context("Grid property target belongs to another scene")
                    })
                    .transpose()?;
                target.owner = JsonObjectRef::default();
                target.revision = JsonObjectRef::default();
            }
        }
        Ok(snapshot)
    }

    pub(crate) fn remap_live_objects(
        &mut self,
        references: &std::collections::HashMap<JsonObjectRef, JsonObjectRef>,
    ) {
        for value in self
            .properties
            .values_mut()
            .flat_map(|cells| cells.values_mut())
        {
            if let CellProperty::Object(target) = value {
                if let Some(&new) = references.get(&target.owner) {
                    target.owner = new;
                    target.scene_index = None;
                }
            }
        }
    }

    pub(crate) fn remap_scene_indices(&mut self, map: impl Fn(usize) -> Option<usize>) {
        for value in self
            .properties
            .values_mut()
            .flat_map(|cells| cells.values_mut())
        {
            if let CellProperty::Object(target) = value {
                target.scene_index = target.scene_index.and_then(&map);
            }
        }
    }

    pub(crate) fn bound_scene_objects(
        &self,
        world: &mut hecs::World,
        entities: &[Entity],
    ) -> Option<Self> {
        let mut bound = None;
        for (name, cells) in &self.properties {
            for (position, value) in cells {
                let CellProperty::Object(target) = value else {
                    continue;
                };
                let Some(entity) = target.scene_index.and_then(|i| entities.get(i)) else {
                    continue;
                };
                let mut target = target.clone();
                target.owner = crate::runtime_scenes::bind_object_identity(world, *entity)
                    .expect("New scene entity exists");
                bound.get_or_insert_with(|| self.clone()).set(
                    *position,
                    name,
                    CellProperty::Object(target),
                );
            }
        }
        bound
    }

    /// Only a missing key selects the fallback. A failed class cast returns None.
    pub fn get_object_property<T>(
        &self,
        cell: [i32; 3],
        name: Option<&str>,
        fallback: Option<T>,
        cast: impl FnOnce(GridObjectProperty) -> Option<T>,
    ) -> Result<Option<T>> {
        if name.is_none() && self.is_empty() && !self.initialized_empty {
            return Ok(fallback);
        }
        let name = name.context("Missing grid property name")?;
        match self.properties.get(name).and_then(|cells| cells.get(&cell)) {
            None => Ok(fallback),
            Some(CellProperty::Object(target)) => {
                Ok(cast(GridObjectProperty::Scene(target.clone())))
            }
            Some(CellProperty::Resource(target)) => {
                Ok(cast(GridObjectProperty::Resource(target.clone())))
            }
            Some(CellProperty::Asset(path)) => Ok(cast(GridObjectProperty::Asset(path.clone()))),
            Some(_) => anyhow::bail!("Grid property type mismatch for {name}"),
        }
    }

    pub fn get_scene_object(
        &self,
        cell: [i32; 3],
        name: Option<&str>,
        fallback: Option<GridSceneObject>,
    ) -> Result<Option<GridSceneObject>> {
        self.get_object_property(cell, name, fallback, |value| match value {
            GridObjectProperty::Scene(target) => Some(target),
            GridObjectProperty::Asset(_) | GridObjectProperty::Resource(_) => None,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn grid_ancestry_and_null_keys_follow_the_unity_dictionary_lifetime() -> Result<()> {
        let mut scenes = RuntimeScenes::default();
        scenes.create("Map");
        let parent = scenes.spawn((Grid2D::default(),))?;
        let owner = scenes.spawn((
            SceneParent(parent),
            GridInformation::default(),
            Grid2D::default(),
        ))?;
        let target = GridSceneObject::entity(&mut scenes, parent)?;
        let read_null = |scenes: &RuntimeScenes| {
            scenes
                .with_component::<GridInformation, _>(owner, |info| {
                    info.get_scene_object([0; 3], None, Some(target.clone()))
                })
                .unwrap()
        };
        assert_eq!(read_null(&scenes)?, Some(target.clone()));
        assert!(
            scenes
                .set_grid_scene_object(owner, [0; 3], None, Some(target.clone()))
                .is_err()
        );
        assert!(read_null(&scenes).is_err());
        scenes.set_object_active(parent, false)?;
        assert!(!scenes.set_grid_scene_object(owner, [0; 3], Some("v"), Some(target.clone()))?);
        scenes.set_object_active(owner, false)?;
        scenes.set_object_active(parent, true)?;
        assert!(scenes.set_grid_scene_object(owner, [0; 3], Some("v"), Some(target.clone()))?);
        scenes.with_component_mut::<GridInformation, _>(owner, |info| info.erase([0; 3], "v"));
        assert!(read_null(&scenes).is_err());
        Ok(())
    }

    #[test]
    fn a_saved_grid_reference_resolves_the_second_tile_in_a_palette() -> Result<()> {
        use crate::{
            assets::resources::Resources2D,
            tiles::{Tile2D, TilePalette2D},
        };
        let directory = tempfile::tempdir()?;
        let folder = directory.path().join("Resources");
        std::fs::create_dir(&folder)?;
        let palette = TilePalette2D(vec![
            Tile2D::default(),
            Tile2D {
                rule: Some(2),
                ..Tile2D::default()
            },
        ]);
        std::fs::write(folder.join("tiles.rfpalette"), ron::to_string(&palette)?)?;
        let catalog = Resources2D::open(directory.path())?;
        let children = catalog.load_all_typed::<Tile2D>("tiles")?;
        let reference = catalog.persistent_object_reference(&children[1]).unwrap();
        let mut scenes = RuntimeScenes::default();
        scenes.create("Map");
        let grid = scenes.spawn((GridInformation::default(), Grid2D::default()))?;
        scenes.set_grid_object_property(
            grid,
            [0; 3],
            Some("tile"),
            Some(GridObjectProperty::Resource(reference.clone())),
        )?;
        let saved = ron::to_string(&*scenes.world().get::<&GridInformation>(grid)?)?;
        let restored: GridInformation = ron::from_str(&saved)?;
        let resource = restored
            .get_object_property([0; 3], Some("tile"), None, |value| match value {
                GridObjectProperty::Resource(reference) => Some(reference),
                _ => None,
            })?
            .unwrap();
        let reopened = Resources2D::open(directory.path())?;
        let tile = reopened
            .resolve_persistent_object(&resource)?
            .unwrap()
            .downcast::<Tile2D>()
            .unwrap();
        let second = reopened.load_all_typed::<Tile2D>("tiles")?;
        assert!(std::sync::Arc::ptr_eq(&tile, &second[1]));
        assert!(catalog.unload(&children[1]));
        assert!(catalog.resolve_persistent_object(&reference)?.is_none());
        assert_eq!(tile.rule, Some(2));
        Ok(())
    }

    #[test]
    fn references_distinguish_two_components_with_the_same_type() -> Result<()> {
        use crate::hierarchy::component_lookup::ComponentRegistry2D;
        let mut scenes = RuntimeScenes::default();
        scenes.create("Scores");
        let entity = scenes.spawn(())?;
        let mut registry = ComponentRegistry2D::default();
        registry.register_repeatable("Score", || 5i16)?;
        let first = registry.add_in_scene(&mut scenes, entity, "Score")?;
        let second = registry.add_in_scene(&mut scenes, entity, "Score")?;
        second
            .write_in_scene::<i16, _>(&mut scenes, |score| *score = 9)
            .unwrap();
        let a = GridSceneObject::component_handle::<i16>(&mut scenes, first)?;
        let b = GridSceneObject::component_handle::<i16>(&mut scenes, second)?;
        scenes.set_object_active(entity, false)?;
        assert_eq!(a.with_component::<i16, _>(&scenes, |v| *v), Some(5));
        assert_eq!(b.with_component::<i16, _>(&scenes, |v| *v), Some(9));
        assert!(first.remove_in_scene::<i16>(&mut scenes));
        assert!(second.remove_in_scene::<i16>(&mut scenes));
        let replacement = registry.add_in_scene(&mut scenes, entity, "Score")?;
        let fresh = GridSceneObject::component_handle::<i16>(&mut scenes, replacement)?;
        assert_eq!(a.with_component::<i16, _>(&scenes, |v| *v), None);
        assert_eq!(b.with_component::<i16, _>(&scenes, |v| *v), None);
        assert_eq!(fresh.with_component::<i16, _>(&scenes, |v| *v), Some(5));
        Ok(())
    }

    #[test]
    fn cloning_a_branch_redirects_only_its_local_grid_references() -> Result<()> {
        use crate::{
            components::Transform,
            runtime_scenes::{Instantiate2D, SceneCloneRegistry},
        };
        let mut scenes = RuntimeScenes::default();
        scenes.create("Island");
        let owner = scenes.spawn((
            Grid2D::default(),
            GridInformation::default(),
            Transform::default(),
        ))?;
        let child = scenes.spawn((Transform::default(), SceneParent(owner)))?;
        let external = scenes.spawn((Transform::default(),))?;
        for (name, target) in [("local", child), ("external", external)] {
            let target = GridSceneObject::entity(&mut scenes, target)?;
            scenes.set_grid_scene_object(owner, [0; 3], Some(name), Some(target))?;
        }
        let copy = scenes.instantiate_object(
            owner,
            &SceneCloneRegistry::default(),
            Instantiate2D::default(),
            None,
            None,
        )?;
        let info = scenes.world().get::<&GridInformation>(copy)?;
        let lookup = |name| -> Result<Entity> {
            info.get_scene_object([0; 3], Some(name), None)?
                .and_then(|v| v.resolve_entity(&scenes))
                .context("Missing cloned property")
        };
        let cloned_child = lookup("local")?;
        assert_ne!(cloned_child, child);
        assert_eq!(scenes.world().get::<&SceneParent>(cloned_child)?.0, copy);
        assert_eq!(lookup("external")?, external);
        Ok(())
    }

    #[test]
    fn asset_and_component_getters_use_fallback_only_for_absent_keys() -> Result<()> {
        use crate::object_components::GridInformation2D;
        let mut scenes = RuntimeScenes::default();
        scenes.create("Grid");
        let root = scenes.spawn((Grid2D::default(),))?;
        let owner = scenes.spawn((SceneParent(root), GridInformation2D::default()))?;
        let cell = [-1, 2, 0];
        let name = Some("icon");
        let asset = GridObjectProperty::Asset("grass.png".into());
        assert!(scenes.set_grid_object_property(owner, cell, name, Some(asset.clone()))?);
        scenes.set_object_active(owner, false)?;
        let read = |grid: &GridInformation2D| -> Result<()> {
            let info = &grid.1;
            assert_eq!(
                info.get_object_property(cell, name, None, Some)?,
                Some(asset.clone())
            );
            assert_eq!(
                info.get_object_property(cell, name, Some(9), |_| None)?,
                None
            );
            assert_eq!(
                info.get_object_property(cell, Some("missing"), Some(9), |_| None)?,
                Some(9)
            );
            Ok(())
        };
        scenes.with_component(owner, read).unwrap()?;
        scenes.with_component_mut::<GridInformation2D, _>(owner, |grid| {
            grid.1.set(cell, "icon", CellProperty::Integer(3))
        });
        assert!(
            scenes
                .with_component::<GridInformation2D, _>(owner, |grid| grid
                    .1
                    .get_object_property(cell, name, None, Some))
                .unwrap()
                .is_err()
        );
        Ok(())
    }

    #[test]
    fn serialized_tilemap_resolves_the_target_in_each_scene_instance() -> Result<()> {
        use crate::{
            components::{Sprite, Transform},
            scene::{Scene, SceneObject},
        };
        let object: SceneObject = ron::from_str(&format!(
            "(kind:Empty,name:\"Twin\",transform:{},sprite:{},collider:None)",
            ron::to_string(&Transform::default())?,
            ron::to_string(&Sprite::solid(glam::Vec2::ONE, [1.; 4]))?
        ))?;
        let mut scene = Scene {
            objects: vec![object.clone(), object.clone(), object],
        };
        scene.objects[0].tilemap = Some(Tilemap2D::default());
        let mut runtime = RuntimeScenes::default();
        runtime.create("Source");
        let receiver = runtime.spawn((Grid2D::default(), Tilemap2D::default()))?;
        let twin = runtime.spawn((Transform::default(),))?;
        let target = runtime.spawn((Transform::default(),))?;
        let handles = [
            ("object", GridSceneObject::entity(&mut runtime, target)?),
            (
                "transform",
                GridSceneObject::component::<Transform>(&mut runtime, target)?,
            ),
        ];
        for (name, handle) in handles {
            runtime.set_grid_scene_object(receiver, [0; 3], Some(name), Some(handle))?;
        }
        scene.objects[0].tilemap.as_mut().unwrap().information = runtime
            .world()
            .get::<&Tilemap2D>(receiver)?
            .information
            .snapshot_scene_objects(&runtime, &[receiver, twin, target])?;
        let typed = scene.objects[0]
            .tilemap
            .as_ref()
            .unwrap()
            .information
            .clone();
        use crate::object_components::{GridInformation2D, ObjectComponent};
        let mut legacy: GridInformation2D = ron::from_str(r#"{(2,3):{"label":"retained"}}"#)?;
        legacy.1 = typed;
        scene.objects[0]
            .components
            .push(ObjectComponent::GridInformation(legacy));
        let directory = tempfile::tempdir()?;
        let path = directory.path().join("grid.ron");
        scene.save(&path)?;
        let saved = Scene::load(&path)?;
        let first = saved.spawn(runtime.world_mut());
        let second = saved.subset(&[0, 2, 1]).spawn(runtime.world_mut());
        for (instance, destination) in [(first, 2), (second, 1)] {
            let map = runtime.world().get::<&Tilemap2D>(instance[0])?;
            let grid = runtime.world().get::<&GridInformation2D>(instance[0])?;
            assert_eq!(grid.get([2, 3], "label"), Some("retained"));
            for info in [&map.information, &grid.1] {
                let object = info
                    .get_scene_object([0; 3], Some("object"), None)?
                    .unwrap();
                assert_eq!(object.resolve_entity(&runtime), Some(instance[destination]));
                let component = info
                    .get_scene_object([0; 3], Some("transform"), None)?
                    .unwrap();
                assert_eq!(
                    runtime.resolve_object_reference(component.owner),
                    Some(instance[destination])
                );
                assert!(
                    component
                        .with_component::<Transform, _>(&runtime, |_| ())
                        .is_some()
                );
            }
        }
        let removed = saved.subset(&[0, 1]).spawn(runtime.world_mut());
        let outside = GridSceneObject::entity(&mut runtime, twin)?;
        assert!(!runtime.set_grid_scene_object(
            removed[0],
            [0; 3],
            Some("outside"),
            Some(outside)
        )?);
        let map = runtime.world().get::<&Tilemap2D>(removed[0])?;
        let missing = map
            .information
            .get_scene_object([0; 3], Some("object"), None)?
            .unwrap();
        assert_eq!(missing.resolve_entity(&runtime), None);
        Ok(())
    }
    #[test]
    fn direct_component_removal_invalidates_only_the_removed_instances() -> Result<()> {
        let mut scenes = RuntimeScenes::default();
        scenes.create("Revisions");
        let e = scenes.spawn((7u32, 3i16, true))?;
        let original = GridSceneObject::component::<u32>(&mut scenes, e)?;
        let other = GridSceneObject::component::<bool>(&mut scenes, e)?;
        scenes.world_mut().insert_one(e, 8u32)?;
        assert!(scenes.world_mut().remove::<(u32, u64)>(e).is_err());
        scenes.set_object_active(e, false)?;
        scenes.set_object_active(e, true)?;
        assert_eq!(original.with_component::<u32, _>(&scenes, |v| *v), Some(8));
        scenes.world_mut().remove::<(u32, i16)>(e)?;
        scenes.world_mut().insert_one(e, 9u32)?;
        assert_eq!(original.with_component::<u32, _>(&scenes, |v| *v), None);
        let fresh = GridSceneObject::component::<u32>(&mut scenes, e)?;
        assert_eq!(fresh.with_component::<u32, _>(&scenes, |v| *v), Some(9));
        scenes.world_mut().exchange_one::<u32, u32>(e, 10)?;
        assert_eq!(fresh.with_component::<u32, _>(&scenes, |v| *v), None);
        assert_eq!(other.with_component::<bool, _>(&scenes, |v| *v), Some(true));
        Ok(())
    }

    #[test]
    fn scene_objects_keep_identity_after_detachment_and_destruction() -> Result<()> {
        let mut scenes = RuntimeScenes::default();
        scenes.create("town");
        let grid = scenes.spawn((Grid2D::default(),))?;
        let receiver = scenes.spawn((GridInformation::default(),))?;
        let target = scenes.spawn((13u32,))?;
        let handle = GridSceneObject::component::<u32>(&mut scenes, target)?;
        let object = GridSceneObject::entity(&mut scenes, target)?;
        let cell = [0; 3];
        assert!(!scenes.set_grid_scene_object(receiver, cell, None, Some(handle.clone()))?);
        scenes.world_mut().insert_one(receiver, SceneParent(grid))?;
        assert!(
            scenes
                .set_grid_scene_object(receiver, cell, None, Some(handle.clone()))
                .is_err()
        );
        assert!(scenes.set_grid_scene_object(
            receiver,
            cell,
            Some("target"),
            Some(handle.clone())
        )?);
        assert!(!scenes.set_grid_scene_object(receiver, cell, Some("target"), None)?);
        scenes.world_mut().remove_one::<SceneParent>(receiver)?;
        {
            let info = scenes.world().get::<&GridInformation>(receiver)?;
            let stored = info.get_scene_object(cell, Some("target"), None)?.unwrap();
            assert_eq!(stored.with_component::<u32, _>(&scenes, |v| *v), Some(13));
            assert!(stored.with_component::<i32, _>(&scenes, |v| *v).is_none());
            assert_eq!(stored.resolve_entity(&scenes), None);
            assert_eq!(object.resolve_entity(&scenes), Some(target));
            assert_eq!(
                info.get_scene_object(cell, Some("absent"), Some(object.clone()))?,
                Some(object.clone())
            );
        }
        scenes.world_mut().despawn(target)?;
        assert_eq!(object.resolve_entity(&scenes), None);
        scenes.world_mut().insert_one(receiver, SceneParent(grid))?;
        assert!(scenes.set_grid_scene_object(receiver, cell, Some("target"), Some(object))?);
        Ok(())
    }
}
