//! Project-wide stable names and identifiers for the numeric layers used by the renderer.
use crate::{
    object_components::SortGroup2D,
    project_data::{self, ProjectAsset},
};
use anyhow::{ensure, Result};
use serde::{Deserialize, Serialize};
use std::{collections::BTreeSet, path::Path};

/// Refresh hierarchy-based sorting and mask memberships immediately after direct ECS edits.
pub fn update_all_sorting_groups(world: &mut hecs::World) {
    let entities: Vec<_> = world.iter().map(|entry| entry.entity()).collect();
    refresh_memberships(world, entities);
}

pub(crate) fn refresh_memberships(world: &mut hecs::World, entities: impl IntoIterator<Item=hecs::Entity>) {
    use crate::{components::SceneParent, object_components::{SpriteMask2D,SpriteRenderContext}};
    for owner in entities {
        if world.get::<&crate::motion::InactiveSceneObject>(owner).is_ok() { continue; }
        let mut context = SpriteRenderContext::default();
        let mut ancestor = Some(owner);
        for _ in 0..world.len() {
            let Some(entity) = ancestor else { break; };
            let Ok(entry) = world.entity(entity) else { break; };
            if entry.has::<SortGroup2D>() { context.groups.push(entity); }
            if entity != owner && entry.has::<SpriteMask2D>() { context.masks.push(entity); }
            ancestor = world.get::<&SceneParent>(entity).ok().map(|parent| parent.0);
        }
        context.groups.reverse();
        if context.groups.is_empty() && context.masks.is_empty() {
            let _ = world.remove_one::<SpriteRenderContext>(owner);
        } else if !world.get::<&SpriteRenderContext>(owner).is_ok_and(|old| *old == context) {
            let _ = world.insert_one(owner, context);
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SortingLayer2D {
    pub id: i32,
    pub name: String,
    pub value: i16,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SortingLayers2D {
    layers: Vec<SortingLayer2D>,
}

pub enum SortingLayerKey<'a> {
    Id(i32),
    Name(&'a str),
}
impl From<i32> for SortingLayerKey<'_> {
    fn from(id: i32) -> Self {
        Self::Id(id)
    }
}
impl<'a> From<&'a str> for SortingLayerKey<'a> {
    fn from(name: &'a str) -> Self {
        Self::Name(name)
    }
}
impl SortingLayers2D {
    pub fn resolve<'a>(&self, key: impl Into<SortingLayerKey<'a>>) -> Option<&SortingLayer2D> {
        match key.into() {
            SortingLayerKey::Id(id) => self.by_id(id),
            SortingLayerKey::Name(name) => self.by_name(name),
        }
    }
}

impl crate::components::LightTargets2D {
    /// Resolve saved IDs after project layer reordering. Numeric-only entries keep their value.
    pub fn refresh_project_layers(&mut self, project: &SortingLayers2D) {
        let Some(layers) = &mut self.layers else {
            self.project_layers.clear();
            return;
        };
        for value in self.project_layers.values() {
            layers.remove(value);
        }
        self.project_layers.retain(|id, value| {
            if let Some(layer) = project.by_id(*id) {
                *value = layer.value;
                layers.insert(*value);
                true
            } else {
                false
            }
        });
    }
    pub fn default_sorting_layer() -> Self {
        Self {
            layers: Some([0].into_iter().collect()),
            ..Default::default()
        }
    }
    /// False for unknown layers and layers already lit, including unrestricted lights.
    pub fn add_project_layer<'a>(
        &mut self,
        project: &SortingLayers2D,
        key: impl Into<SortingLayerKey<'a>>,
    ) -> bool {
        let Some(layer) = project.resolve(key) else {
            return false;
        };
        self.refresh_project_layers(project);
        if self
            .layers
            .as_mut()
            .is_some_and(|layers| layers.insert(layer.value))
        {
            self.project_layers.insert(layer.id, layer.value);
            true
        } else {
            false
        }
    }
    pub fn remove_project_layer<'a>(
        &mut self,
        project: &SortingLayers2D,
        key: impl Into<SortingLayerKey<'a>>,
    ) -> bool {
        let Some(layer) = project.resolve(key) else {
            return false;
        };
        self.refresh_project_layers(project);
        if self.layers.is_none() {
            self.layers = Some(project.layers().iter().map(|l| l.value).collect());
            self.project_layers = project.layers().iter().map(|l| (l.id, l.value)).collect();
        }
        self.remove_target_sorting_layer(layer.value)
    }
}

impl Default for SortingLayers2D {
    fn default() -> Self {
        Self {
            layers: vec![SortingLayer2D {
                id: 0,
                name: "Default".into(),
                value: 0,
            }],
        }
    }
}
impl ProjectAsset for SortingLayers2D {
    const FILE_NAME: &'static str = "sorting_layers.rflayers";
    fn validate(&self) -> Result<()> {
        let mut ids = BTreeSet::new();
        let mut names = BTreeSet::new();
        let mut values = BTreeSet::new();
        for layer in &self.layers {
            ensure!(
                !layer.name.is_empty()
                    && layer.name.trim() == layer.name
                    && !layer.name.chars().any(char::is_control),
                "Invalid sorting layer name"
            );
            ensure!(
                ids.insert(layer.id) && names.insert(&layer.name) && values.insert(layer.value),
                "Duplicate sorting layer ID, name or value"
            );
        }
        ensure!(
            self.layers
                .iter()
                .any(|layer| layer.id == 0 && layer.name == "Default" && layer.value == 0),
            "Missing default sorting layer"
        );
        Ok(())
    }
}
impl SortingLayers2D {
    pub fn from_layers(layers: Vec<SortingLayer2D>) -> Result<Self> {
        let registry = Self { layers };
        registry.validate()?;
        Ok(registry)
    }
    pub fn load(root: &Path) -> Result<Self> {
        project_data::load(root)
    }
    pub fn save(&self, root: &Path) -> Result<()> {
        project_data::save(root, self)
    }
    pub fn layers(&self) -> &[SortingLayer2D] {
        &self.layers
    }
    pub fn by_id(&self, id: i32) -> Option<&SortingLayer2D> {
        self.layers.iter().find(|layer| layer.id == id)
    }
    pub fn by_name(&self, name: &str) -> Option<&SortingLayer2D> {
        self.layers.iter().find(|layer| layer.name == name)
    }
    pub fn is_valid(&self, id: i32) -> bool {
        self.by_id(id).is_some()
    }
    pub fn name_to_id(&self, name: &str) -> i32 {
        self.by_name(name).map_or(0, |layer| layer.id)
    }
    pub fn id_to_name(&self, id: i32) -> &str {
        self.by_id(id).map_or("", |layer| layer.name.as_str())
    }
    pub fn layer_value_from_id(&self, id: i32) -> i16 {
        self.by_id(id).map_or(0, |layer| layer.value)
    }
    pub fn layer_value_from_name(&self, name: &str) -> i16 {
        self.by_name(name).map_or(0, |layer| layer.value)
    }
    /// Resolve a stable project ID to the layer value consumed by SortGroup2D.
    pub fn sort_group(&self, id: i32, order: i16) -> Option<SortGroup2D> {
        self.by_id(id).map(|layer| SortGroup2D {
            layer: layer.value,
            order,
        })
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn nested_membership_follows_reparenting_reactivation_and_explicit_refresh() -> Result<()> {
        use crate::{components::{SceneParent,Transform}, object_components::{SpriteMask2D,SpriteRenderContext},runtime_scenes::RuntimeScenes};
        let mut scenes = RuntimeScenes::default();
        scenes.create("Level");
        let root = scenes.spawn((Transform::default(),SortGroup2D::default(),SpriteMask2D::default()))?;
        let nested = scenes.spawn((Transform::default(),SortGroup2D::default(),SceneParent(root)))?;
        let leaf = scenes.spawn((Transform::default(),SceneParent(nested)))?;
        {
            let ctx = scenes.world().get::<&SpriteRenderContext>(leaf)?;
            assert_eq!(ctx.groups,[root,nested]);
            assert_eq!(ctx.masks,[root]);
        }
        scenes.set_object_active(nested,false)?;
        scenes.set_object_parent(nested,None)?;
        scenes.set_object_active(nested,true)?;
        assert_eq!(scenes.world().get::<&SpriteRenderContext>(leaf)?.groups,[nested]);
        assert!(scenes.world().get::<&SpriteRenderContext>(leaf)?.masks.is_empty());
        scenes.world_mut().remove_one::<SortGroup2D>(nested)?;
        update_all_sorting_groups(scenes.world_mut());
        assert!(scenes.world().get::<&SpriteRenderContext>(leaf).is_err());
        Ok(())
    }
    #[test]
    fn stable_ids_names_and_render_values_round_trip() -> Result<()> {
        let dir = tempfile::tempdir()?;
        let mut layers = SortingLayers2D::load(dir.path())?.layers;
        layers.push(SortingLayer2D {
            id: 978,
            name: "Clouds".into(),
            value: -25,
        });
        let registry = SortingLayers2D::from_layers(layers.clone())?;
        registry.save(dir.path())?;
        let loaded = SortingLayers2D::load(dir.path())?;
        let mut light = crate::components::LightTargets2D::default_sorting_layer();
        assert!(light.add_project_layer(&loaded, "Clouds"));
        assert!(!light.add_project_layer(&loaded, 978));
        let mut reordered = loaded.clone();
        reordered.layers[1].value = 7;
        reordered.layers[1].name = "Sky".into();
        let mut saved: crate::components::LightTargets2D = ron::from_str(&ron::to_string(&light)?)?;
        saved.refresh_project_layers(&reordered);
        assert_eq!(saved.layers, Some([0, 7].into_iter().collect()));
        assert!(saved.remove_project_layer(&reordered, "Sky"));
        assert!(!light.remove_project_layer(&loaded, "Missing"));
        assert!(light.remove_project_layer(&loaded, 978));
        assert_eq!(light.layers, Some([0].into_iter().collect()));
        let mut unrestricted = crate::components::LightTargets2D::default();
        assert!(unrestricted.remove_project_layer(&loaded, "Default"));
        assert_eq!(unrestricted.layers, Some([-25].into_iter().collect()));
        assert_eq!(loaded.by_name("Clouds").unwrap().id, 978);
        assert_eq!(loaded.by_id(978).unwrap().name, "Clouds");
        assert_eq!(
            loaded.sort_group(978, 3),
            Some(SortGroup2D {
                layer: -25,
                order: 3
            })
        );
        assert!(loaded.by_id(3).is_none());
        layers.push(layers[1].clone());
        assert!(SortingLayers2D::from_layers(layers).is_err());
        Ok(())
    }
}
