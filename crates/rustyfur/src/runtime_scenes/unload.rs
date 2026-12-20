use super::*;
use std::sync::{
    Arc, RwLock,
    atomic::{AtomicU8, Ordering},
};

#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub enum SceneUnloadOptions {
    #[default]
    None,
    UnloadAllEmbeddedSceneObjects,
}

/// References to the named, immutable blobs serialized on one scene object.
/// Cloned components share the same data. A read returns an immutable snapshot.
#[derive(Clone)]
pub struct EmbeddedSceneAssets(Arc<RwLock<BTreeMap<String, Arc<[u8]>>>>);

impl EmbeddedSceneAssets {
    pub(crate) fn from_bytes(bytes: &BTreeMap<String, Vec<u8>>) -> Self {
        let assets = bytes
            .iter()
            .map(|(key, value)| (key.clone(), Arc::from(value.as_slice())))
            .collect();
        Self(Arc::new(RwLock::new(assets)))
    }

    pub fn get(&self, name: &str) -> Option<Arc<[u8]>> {
        self.0.read().unwrap().get(name).cloned()
    }
}

#[derive(Clone)]
pub struct PendingSceneUnload(Arc<AtomicU8>);

impl PendingSceneUnload {
    pub fn is_done(&self) -> bool {
        self.0.load(Ordering::Acquire) != 0
    }
    pub fn was_unloaded(&self) -> bool {
        self.0.load(Ordering::Acquire) == 1
    }
    pub(super) fn complete(&self) {
        self.0.store(1, Ordering::Release);
    }
}

impl RuntimeScenes {
    /// Schedules removal at the next scene update. Duplicate requests share completion.
    pub fn unload_async(&mut self, id: SceneId) -> Result<PendingSceneUnload> {
        self.queue_unload(id, SceneUnloadOptions::None)
    }

    pub fn unload_async_with_options(
        &mut self,
        id: SceneId,
        options: SceneUnloadOptions,
    ) -> Result<PendingSceneUnload> {
        ensure!(
            self.pending_unloads.contains_key(&id)
                || self
                    .scenes
                    .keys()
                    .any(|other| *other != id && !self.pending_unloads.contains_key(other)),
            "Cannot unload the last scene"
        );
        self.queue_unload(id, options)
    }

    fn queue_unload(
        &mut self,
        id: SceneId,
        options: SceneUnloadOptions,
    ) -> Result<PendingSceneUnload> {
        ensure!(self.is_loaded(id), "Unknown scene");
        let (token, requested) = self
            .pending_unloads
            .entry(id)
            .or_insert_with(|| (PendingSceneUnload(Arc::new(AtomicU8::new(0))), options));
        if options == SceneUnloadOptions::UnloadAllEmbeddedSceneObjects {
            *requested = options;
        }
        Ok(token.clone())
    }

    pub fn unload_index_async_with_options(
        &mut self,
        index: usize,
        options: SceneUnloadOptions,
    ) -> Result<PendingSceneUnload> {
        let id = self.by_build_index(index).context("Scene is not loaded")?;
        self.unload_async_with_options(id, options)
    }
    pub fn unload_index_async(&mut self, build_index: usize) -> Result<PendingSceneUnload> {
        self.unload_async(
            self.by_build_index(build_index)
                .context("Scene is not loaded")?,
        )
    }
    pub fn unload_named_async(&mut self, name_or_path: &str) -> Result<PendingSceneUnload> {
        let id = self.resolve_unload_name(name_or_path)?;
        self.unload_async(id)
    }

    pub fn unload_named_async_with_options(
        &mut self,
        name_or_path: &str,
        options: SceneUnloadOptions,
    ) -> Result<PendingSceneUnload> {
        let id = self.resolve_unload_name(name_or_path)?;
        self.unload_async_with_options(id, options)
    }

    fn resolve_unload_name(&self, name_or_path: &str) -> Result<SceneId> {
        let query = name_or_path.replace('\\', "/").to_lowercase();
        let relative = query.strip_prefix("assets/").unwrap_or(&query);
        self.sources
            .iter()
            .find_map(|(&id, (_, path))| {
                let full = path.to_str()?.replace('\\', "/").to_lowercase();
                let full = full.strip_prefix("assets/").unwrap_or(&full);
                (full == relative || Path::new(full).with_extension("") == Path::new(relative))
                    .then_some(id)
            })
            .or_else(|| {
                self.iter()
                    .find_map(|(id, name)| (name.to_lowercase() == query).then_some(id))
            })
            .context("Scene is not loaded")
    }

    pub(super) fn release_embedded_assets(&mut self, id: SceneId, options: SceneUnloadOptions) {
        let Some(groups) = self.embedded_assets.remove(&id) else {
            return;
        };
        // Despawning has finished. Persistent objects and clones in other scenes can still own data.
        let surviving: HashMap<_, _> = self
            .world
            .query::<(&SceneId, &EmbeddedSceneAssets)>()
            .iter()
            .map(|(_, (scene, group))| (Arc::as_ptr(&group.0), *scene))
            .collect();
        for group in groups {
            if let Some(owner) = surviving.get(&Arc::as_ptr(&group.0)) {
                if *owner != SceneId::PERSISTENT {
                    self.embedded_assets.entry(*owner).or_default().push(group);
                }
            } else if options == SceneUnloadOptions::UnloadAllEmbeddedSceneObjects {
                group.0.write().unwrap().clear();
            }
        }
    }
    /// Run between simulation steps. Callers can limit how many scenes are removed per frame.
    pub fn process_unloads(&mut self, limit: usize) -> Result<usize> {
        let ids: Vec<_> = self.pending_unloads.keys().copied().take(limit).collect();
        for &id in &ids {
            self.unload(id)?;
        }
        Ok(ids.len())
    }
}

// A completion token may outlive the scene manager.
impl Drop for RuntimeScenes {
    fn drop(&mut self) {
        for (pending, _) in self.pending_unloads.values() {
            pending.0.store(2, Ordering::Release);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn catalog_unload_options_control_the_lifetime_of_serialized_assets() -> Result<()> {
        let dir = tempfile::tempdir()?;
        let serialized = r#"(objects:[(name:"Map",active:false,
            transform:(position:(0.,0.,0.),rotation:(0.,0.,0.,1.),scale:(1.,1.,1.)),
            sprite:(size:(1.,1.),uv:(0.,0.,1.,1.),tint:(1.,1.,1.,1.),flip_x:false),
            collider:None,embedded_assets:{"baked":[1,2,3]})])"#;
        std::fs::write(dir.path().join("map.ron"), serialized)?;
        let catalog = SceneCatalog::new(dir.path(), ["map.ron"])?;
        let mut scenes = RuntimeScenes::default();
        let mut assets = Assets::default();
        let lobby = scenes.create("lobby");
        let load = |scenes: &mut RuntimeScenes, assets: &mut Assets| -> Result<_> {
            let id = catalog
                .start_load(0, SceneLoadMode::Additive)?
                .finish(scenes, assets)?;
            let root = scenes.roots(id)[0];
            let embedded = (*scenes.world().get::<&EmbeddedSceneAssets>(root)?).clone();
            Ok((id, root, embedded))
        };
        let (first, _, retained) = load(&mut scenes, &mut assets)?;
        let normal = scenes.unload_async_with_options(first, SceneUnloadOptions::None)?;
        scenes.process_unloads(1)?;
        assert!(normal.was_unloaded());
        assert_eq!(retained.get("baked").as_deref(), Some(&[1, 2, 3][..]));
        let (second, _, released) = load(&mut scenes, &mut assets)?;
        let by_name = scenes.unload_named_async_with_options("MAP", SceneUnloadOptions::None)?;
        let by_index = scenes.unload_index_async_with_options(
            0,
            SceneUnloadOptions::UnloadAllEmbeddedSceneObjects,
        )?;
        assert!(released.get("baked").is_some());
        assert!(
            scenes
                .unload_async_with_options(lobby, SceneUnloadOptions::None)
                .is_err()
        );
        scenes.process_unloads(1)?;
        assert!(by_name.was_unloaded() && by_index.was_unloaded() && !scenes.is_loaded(second));
        assert!(released.get("baked").is_none());
        assert!(retained.get("baked").is_some());
        let (third, root, shared) = load(&mut scenes, &mut assets)?;
        scenes.move_root(root, lobby)?;
        scenes
            .unload_async_with_options(third, SceneUnloadOptions::UnloadAllEmbeddedSceneObjects)?;
        scenes.process_unloads(1)?;
        assert!(shared.get("baked").is_some());
        scenes.create("next");
        scenes
            .unload_async_with_options(lobby, SceneUnloadOptions::UnloadAllEmbeddedSceneObjects)?;
        scenes.process_unloads(1)?;
        assert!(shared.get("baked").is_none());
        Ok(())
    }
    #[test]
    fn named_unload_resolves_qualified_paths_before_duplicate_short_names() -> Result<()> {
        let mut scenes = RuntimeScenes::default();
        let town = scenes.create("Map");
        let cave = scenes.create("Map");
        scenes.sources.insert(town, (0, "town/Map.ron".into()));
        scenes.sources.insert(cave, (1, "cave/Map.ron".into()));
        assert!(scenes.unload_named_async("missing/Map").is_err());
        let qualified = scenes.unload_named_async("CAVE\\map")?;
        let same = scenes.unload_named_async("Cave/map.RON")?;
        scenes.process_unloads(1)?;
        assert!(qualified.was_unloaded() && same.was_unloaded());
        assert!(scenes.is_loaded(town));
        let short = scenes.unload_named_async("map")?;
        scenes.process_unloads(1)?;
        assert!(short.was_unloaded());
        Ok(())
    }
    #[test]
    fn deferred_unloads_coalesce_and_complete_when_the_manager_drops() -> Result<()> {
        let mut scenes = RuntimeScenes::default();
        let town = scenes.create("town");
        let cave = scenes.create("cave");
        let a = scenes.unload_async(town)?;
        let b = scenes.unload_named_async("town")?;
        let c = scenes.unload_async(cave)?;
        assert!(!b.is_done());
        assert_eq!(scenes.process_unloads(0)?, 0);
        assert!(scenes.is_loaded(town));
        assert_eq!(scenes.process_unloads(1)?, 1);
        assert!(a.was_unloaded() && b.was_unloaded());
        assert_eq!(scenes.active(), Some(cave));
        drop(scenes);
        assert!(c.is_done() && !c.was_unloaded());
        Ok(())
    }
}
