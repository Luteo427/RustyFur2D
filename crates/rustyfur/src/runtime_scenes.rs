use crate::{assets::Assets, components::SceneParent, scene::Scene};
use anyhow::{ensure, Context, Result};
use hecs::{DynamicBundle, Entity, World};
use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct SceneId(u64);
impl SceneId {
    /// Roots preserved between scene loads and their descendants belong to this hidden scene.
    pub const PERSISTENT: Self = Self(0);
}

/// Runtime scenes share ECS storage. Scene membership is independent
/// of the editor's open documents. Spawn through this set to assign membership.
#[derive(Default)]
pub struct RuntimeScenes {
    world: World,
    transform_changes: transform_changes::TransformChanges,
    scenes: BTreeMap<SceneId, String>,
    active: Option<SceneId>,
    sources: BTreeMap<SceneId, (usize, PathBuf)>,
    local_physics: std::sync::Arc<std::sync::RwLock<HashSet<SceneId>>>,
    physics_events: HashMap<ScenePhysicsDomain2D, crate::physics::SimulationEvents2D>,
    pending_unloads: BTreeMap<SceneId, (PendingSceneUnload, SceneUnloadOptions)>,
    embedded_assets: BTreeMap<SceneId, Vec<EmbeddedSceneAssets>>,
    pending_destruction: HashMap<Entity, f64>,
    pending_removals: destruction::DestructionQueue,
    runtime_objects: search::RuntimeObjects,
    elapsed: f64,
}

impl RuntimeScenes {
    pub fn world(&self) -> &World {
        &self.world
    }
    pub fn world_mut(&mut self) -> &mut World {
        &mut self.world
    }
    pub fn active(&self) -> Option<SceneId> {
        self.active
    }
    pub fn is_loaded(&self, id: SceneId) -> bool {
        self.scenes.contains_key(&id)
    }
    /// Direct ECS access is available while all loaded scenes share physics.
    /// Use physics_query and simulate_physics when a scene requests local physics.
    pub fn physics_scene(&self, id: SceneId) -> Option<&World> {
        (self.is_loaded(id) && self.local_physics.read().unwrap().is_empty()).then_some(&self.world)
    }
    pub fn physics_scene_mut(&mut self, id: SceneId) -> Option<&mut World> {
        (self.is_loaded(id) && self.local_physics.read().unwrap().is_empty()).then_some(&mut self.world)
    }
    pub fn scene_at(&self, index: usize) -> Option<SceneId> {
        self.scenes.keys().nth(index).copied()
    }
    pub fn by_name(&self, name: &str) -> Option<SceneId> {
        self.scenes
            .iter()
            .find(|(_, n)| n.as_str() == name)
            .map(|(&id, _)| id)
    }
    pub fn iter(&self) -> impl Iterator<Item = (SceneId, &str)> {
        self.scenes.iter().map(|(&id, name)| (id, name.as_str()))
    }
    pub fn create(&mut self, name: impl Into<String>) -> SceneId {
        static NEXT: AtomicU64 = AtomicU64::new(1);
        let id = SceneId(NEXT.fetch_add(1, Ordering::Relaxed));
        self.scenes.insert(id, name.into());
        self.active.get_or_insert(id);
        id
    }
    pub fn create_with_local_physics(&mut self, name: impl Into<String>) -> SceneId {
        let id = self.create(name);
        self.local_physics.write().unwrap().insert(id);
        id
    }
    pub fn set_active(&mut self, id: SceneId) -> Result<()> {
        ensure!(self.scenes.contains_key(&id), "Unknown scene");
        self.active = Some(id);
        Ok(())
    }
    /// Loads an additional scene. Asset binding errors roll back the new entities.
    pub fn load_additive(
        &mut self,
        name: impl Into<String>,
        scene: &Scene,
        root: &Path,
        assets: &mut Assets,
    ) -> Result<SceneId> {
        let entities = self.spawn_bound(scene, root, assets)?;
        let id = self.create(name);
        for e in entities {
            if let Ok(assets) = self.world.get::<&EmbeddedSceneAssets>(e) {
                self.embedded_assets.entry(id).or_default().push((*assets).clone());
            }
            self.world.insert_one(e, id)?;
        }
        Ok(id)
    }
    fn spawn_bound(
        &mut self,
        scene: &Scene,
        root: &Path,
        assets: &mut Assets,
    ) -> Result<Vec<Entity>> {
        scene.validate()?;
        let has_inactive = scene.objects.iter().any(|o| !o.active);
        let mut expanded;
        let hydrated = if has_inactive {
            expanded = scene.clone();
            for object in &mut expanded.objects {
                object.active = true;
            }
            &expanded
        } else {
            scene
        };
        let (entities, mut errors) = hydrated.spawn_with_textures(&mut self.world, root, assets);
        if has_inactive && !errors.is_empty() {
            // Preserve the loader's existing policy for unresolved assets on inactive objects.
            let mut active_only = World::new();
            errors = scene.spawn_with_textures(&mut active_only, root, assets).1;
        }
        if !errors.is_empty() {
            for e in entities {
                let _ = self.world.despawn(e);
            }
            anyhow::bail!(
                "Scene assets: {}",
                errors.into_iter().collect::<Vec<_>>().join(", ")
            );
        }
        if has_inactive {
            for (i, object) in scene.objects.iter().enumerate() {
                if !object.active {
                    self.world.insert_one(entities[i], activity::InactiveSelf)?;
                }
            }
            let roots = entities
                .iter()
                .copied()
                .filter(|&e| self.world.get::<&SceneParent>(e).is_err())
                .map(|e| (e, true))
                .collect();
            self.refresh_forest(roots)?;
        }
        Ok(entities)
    }
    pub fn spawn(&mut self, bundle: impl DynamicBundle) -> Result<Entity> {
        let e = self.world.spawn(bundle);
        let parent = self.world.get::<&SceneParent>(e).ok().map(|p| p.0);
        let id = if let Some(parent) = parent {
            if let Some(scene) = self.scene_of(parent) {
                scene
            } else {
                self.world.despawn(e)?;
                anyhow::bail!("Parent does not belong to a loaded scene");
            }
        } else {
            let Some(id) = self.active else {
                self.world.despawn(e)?;
                anyhow::bail!("No active scene");
            };
            id
        };
        self.world.insert_one(e, id)?;
        if parent.is_some_and(|p| !self.active_in_hierarchy(p)) {
            self.refresh_activity(e)?;
        } else {
            crate::sorting_layers::refresh_memberships(&mut self.world, [e]);
        }
        Ok(e)
    }
    pub fn scene_of(&self, entity: Entity) -> Option<SceneId> {
        self.world.get::<&SceneId>(entity).ok().map(|id| *id)
    }
    pub fn roots(&self, id: SceneId) -> Vec<Entity> {
        let mut roots: Vec<_> = self
            .world
            .query::<(&SceneId, Option<&SceneParent>)>()
            .iter()
            .filter(|(_, (scene, parent))| {
                **scene == id && parent.is_none_or(|p| self.scene_of(p.0) != Some(id))
            })
            .map(|(e, _)| e)
            .collect();
        crate::hierarchy::sort_siblings(&self.world, &mut roots);
        roots
    }
    /// Transfers a root and its descendants without changing their entity IDs.
    pub fn move_root(&mut self, root: Entity, to: SceneId) -> Result<()> {
        ensure!(
            to == SceneId::PERSISTENT || self.scenes.contains_key(&to),
            "Unknown destination scene"
        );
        let from = self.scene_of(root).context("Object has no scene")?;
        ensure!(
            self.world.get::<&SceneParent>(root).is_err(),
            "Only a root object can move between scenes"
        );
        let mut children: HashMap<Entity, Vec<Entity>> = HashMap::new();
        for (e, (id, parent)) in self.world.query::<(&SceneId, &SceneParent)>().iter() {
            if *id == from {
                children.entry(parent.0).or_default().push(e);
            }
        }
        let mut stack = vec![root];
        let mut visited = HashSet::new();
        while let Some(e) = stack.pop() {
            if visited.insert(e) {
                self.world.insert_one(e, to)?;
                stack.extend(children.remove(&e).unwrap_or_default());
            }
        }
        Ok(())
    }
    /// Move the existing root and its entire hierarchy into the persistent scene.
    pub fn dont_destroy_on_load(&mut self, root: Entity) -> Result<()> {
        self.move_root(root, SceneId::PERSISTENT)
    }

    /// Schedule destruction at the end of the frame. An earlier deadline wins on repeated requests.
    pub fn destroy_after(&mut self, entity: Entity, seconds: f32) -> Result<()> {
        ensure!(
            seconds.is_finite() && self.scene_of(entity).is_some(),
            "Invalid object or delay"
        );
        let deadline = self.elapsed + f64::from(seconds.max(0.));
        self.pending_destruction
            .entry(entity)
            .and_modify(|t| *t = t.min(deadline))
            .or_insert(deadline);
        Ok(())
    }
    /// Complete due requests after game updates, before rendering.
    pub fn finish_frame(&mut self, scaled_dt: f32) -> Result<usize> {
        ensure!(
            scaled_dt.is_finite() && scaled_dt >= 0.,
            "Invalid frame duration"
        );
        self.elapsed += f64::from(scaled_dt);
        let mut stack = Vec::new();
        self.pending_destruction.retain(|e, deadline| {
            if !self.world.contains(*e) {
                return false;
            }
            if *deadline <= self.elapsed {
                stack.push(*e);
                false
            } else {
                true
            }
        });
        if stack.is_empty() {
            let removed = self.finish_removals();
            self.check_transform_changes();
            return Ok(removed);
        }
        let mut children: HashMap<Entity, Vec<Entity>> = HashMap::new();
        for (e, p) in self.world.query::<&SceneParent>().iter() {
            children.entry(p.0).or_default().push(e);
        }
        let mut removed = 0;
        while let Some(e) = stack.pop() {
            if self.world.despawn(e).is_ok() {
                removed += 1;
                self.pending_destruction.remove(&e);
                stack.extend(children.remove(&e).unwrap_or_default());
            }
        }
        removed += self.finish_removals();
        self.check_transform_changes();
        Ok(removed)
    }
    pub fn unload(&mut self, id: SceneId) -> Result<()> {
        ensure!(self.scenes.remove(&id).is_some(), "Unknown scene");
        self.sources.remove(&id);
        self.local_physics.write().unwrap().remove(&id);
        self.physics_events.remove(&ScenePhysicsDomain2D::Local(id));
        let entities: Vec<_> = self
            .world
            .query::<&SceneId>()
            .iter()
            .filter(|(_, s)| **s == id)
            .map(|(e, _)| e)
            .collect();
        for e in entities {
            self.pending_destruction.remove(&e);
            self.transform_changes.forget(e);
            self.world.despawn(e)?;
        }
        if self.active == Some(id) {
            self.active = self.scenes.keys().next().copied();
        }
        let pending = self.pending_unloads.remove(&id);
        let options = pending.as_ref().map(|(_, options)| *options).unwrap_or_default();
        self.release_embedded_assets(id, options);
        if let Some((pending, _)) = pending {
            pending.complete();
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn persistent_subtrees_survive_unload_and_deferred_destruction_targets_generations(
    ) -> Result<()> {
        let mut s = RuntimeScenes::default();
        let town = s.create("Town");
        let root = s.spawn(())?;
        let child = s.spawn((SceneParent(root),))?;
        assert!(s.dont_destroy_on_load(child).is_err());
        s.dont_destroy_on_load(root)?;
        s.unload(town)?;
        assert_eq!(s.scene_of(child), Some(SceneId::PERSISTENT));
        let grandchild = s.spawn((SceneParent(child),))?;
        s.destroy_after(root, 2.)?;
        s.destroy_after(child, 5.)?;
        s.destroy_after(root, 1.)?;
        assert_eq!(s.finish_frame(0.5)?, 0);
        assert!(s.world().contains(grandchild));
        assert_eq!(s.finish_frame(0.5)?, 3);
        assert_eq!(s.finish_frame(5.)?, 0);
        Ok(())
    }
    #[test]
    fn move_hierarchy_then_unload_preserves_other_scenes() -> Result<()> {
        let mut set = RuntimeScenes::default();
        let town = set.create("Town");
        let interior = set.create("Interior");
        assert!(std::ptr::eq(
            set.physics_scene(interior).unwrap(),
            set.physics_scene(town).unwrap()
        ));
        let root = set.spawn(("player",))?;
        let child = set.spawn((SceneParent(root),))?;
        let npc = set.spawn(("merchant",))?;
        assert!(set.move_root(child, interior).is_err());
        set.move_root(root, interior)?;
        set.unload(town)?;
        assert!(set.physics_scene_mut(town).is_none());
        assert_eq!(set.active(), Some(interior));
        assert!(!set.world().contains(npc));
        assert_eq!(set.roots(interior), [root]);
        assert_eq!(set.scene_of(child), Some(interior));
        set.unload(interior)?;
        assert!(set.active().is_none());
        Ok(())
    }
}

mod catalog;
pub use catalog::{PendingSceneLoad, SceneCatalog, SceneLoadMode, SceneLoadParameters};
mod scene_physics;
mod transform_changes;
pub use transform_changes::{SceneTransformAccess2D, SceneTransformCallback, SceneTransformChange};
pub use scene_physics::ScenePhysicsDomain2D;

mod search;
pub use search::{ObjectHideFlags2D, FoundObject2D};
mod destruction;
mod unload;
pub use unload::{EmbeddedSceneAssets, PendingSceneUnload, SceneUnloadOptions};

pub(crate) mod activity;
mod object_reference;
pub(crate) use object_reference::bind_object_identity;

mod instantiate;
pub use instantiate::{InstanceCancellation2D, Instantiate2D, PendingInstances2D};

mod clone_branch;
pub use clone_branch::SceneCloneRegistry;
pub use clone_branch::PendingObjectInstances2D;
