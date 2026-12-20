use super::*;
use crate::{assets::valid_asset_path, scene::SceneLoad};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SceneLoadMode {
    Single,
    Additive,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SceneLoadParameters {
    pub mode: SceneLoadMode,
    pub local_physics_2d: bool,
}
impl From<SceneLoadMode> for SceneLoadParameters {
    fn from(mode: SceneLoadMode) -> Self {
        Self {
            mode,
            local_physics_2d: false,
        }
    }
}

/// The order supplied by the game defines build indices and is independent of load order.
pub struct SceneCatalog {
    root: PathBuf,
    paths: Vec<PathBuf>,
}

pub struct PendingSceneLoad {
    worker: SceneLoad,
    index: usize,
    root: PathBuf,
    path: PathBuf,
    mode: SceneLoadParameters,
}

impl SceneCatalog {
    pub fn new(
        root: impl Into<PathBuf>,
        paths: impl IntoIterator<Item = impl AsRef<str>>,
    ) -> Result<Self> {
        let mut entries = Vec::new();
        let mut seen = HashSet::new();
        for path in paths {
            let path = path.as_ref().replace('\\', "/");
            ensure!(valid_asset_path(&path), "Invalid scene path: {path}");
            let path = PathBuf::from(path);
            ensure!(
                seen.insert(path.clone()),
                "Duplicate scene path: {}",
                path.display()
            );
            entries.push(path);
        }
        Ok(Self {
            root: root.into(),
            paths: entries,
        })
    }

    /// When short names coincide, the first registered scene wins.
    pub fn index_of(&self, name_or_path: &str) -> Option<usize> {
        let path = PathBuf::from(name_or_path.replace('\\', "/"));
        self.paths.iter().position(|p| p == &path).or_else(|| {
            self.paths
                .iter()
                .position(|p| p.file_stem() == Some(path.as_os_str()))
        })
    }

    pub fn load(
        &self,
        index: usize,
        mode: impl Into<SceneLoadParameters>,
        scenes: &mut RuntimeScenes,
        assets: &mut Assets,
    ) -> Result<SceneId> {
        let path = self.paths.get(index).context("Unknown scene build index")?;
        let scene = Scene::load(self.root.join(path))?;
        scenes.activate_loaded(&scene, &self.root, path, index, mode.into(), assets)
    }

    pub fn load_named(
        &self,
        name_or_path: &str,
        mode: impl Into<SceneLoadParameters>,
        scenes: &mut RuntimeScenes,
        assets: &mut Assets,
    ) -> Result<SceneId> {
        self.load(
            self.index_of(name_or_path)
                .context("Unknown scene name or path")?,
            mode,
            scenes,
            assets,
        )
    }

    pub fn start_load_named(
        &self,
        name_or_path: &str,
        mode: impl Into<SceneLoadParameters>,
    ) -> Result<PendingSceneLoad> {
        self.start_load(
            self.index_of(name_or_path)
                .context("Unknown scene name or path")?,
            mode,
        )
    }

    pub fn start_load(
        &self,
        index: usize,
        mode: impl Into<SceneLoadParameters>,
    ) -> Result<PendingSceneLoad> {
        let path = self
            .paths
            .get(index)
            .context("Unknown scene build index")?
            .clone();
        Ok(PendingSceneLoad {
            worker: SceneLoad::start(self.root.join(&path))?,
            index,
            path,
            root: self.root.clone(),
            mode: mode.into(),
        })
    }
}

impl PendingSceneLoad {
    pub fn is_ready(&self) -> bool {
        self.worker.is_finished()
    }

    pub fn finish(self, scenes: &mut RuntimeScenes, assets: &mut Assets) -> Result<SceneId> {
        let scene = self.worker.finish()?;
        scenes.activate_loaded(
            &scene, &self.root, &self.path, self.index, self.mode, assets,
        )
    }
}

impl RuntimeScenes {
    pub fn by_build_index(&self, index: usize) -> Option<SceneId> {
        self.sources
            .iter()
            .find(|(_, (i, _))| *i == index)
            .map(|(&id, _)| id)
    }

    pub fn by_path(&self, path: impl AsRef<Path>) -> Option<SceneId> {
        self.sources
            .iter()
            .find(|(_, (_, p))| p == path.as_ref())
            .map(|(&id, _)| id)
    }

    fn activate_loaded(
        &mut self,
        scene: &Scene,
        root: &Path,
        path: &Path,
        index: usize,
        mode: SceneLoadParameters,
        assets: &mut Assets,
    ) -> Result<SceneId> {
        let name = path
            .file_stem()
            .and_then(|s| s.to_str())
            .context("Invalid scene name")?;
        let id = self.load_additive(name, scene, root, assets)?;
        self.sources.insert(id, (index, path.to_owned()));
        if mode.local_physics_2d {
            self.local_physics.write().unwrap().insert(id);
        }
        if mode.mode == SceneLoadMode::Single {
            for other in self
                .scenes
                .keys()
                .copied()
                .filter(|other| *other != id)
                .collect::<Vec<_>>()
            {
                self.unload(other)?;
            }
            self.set_active(id)?;
        }
        Ok(id)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn catalog_indices_survive_async_load_and_failed_replacement() -> Result<()> {
        let root =
            std::env::temp_dir().join(format!("rustyfur-scene-catalog-{}", std::process::id()));
        std::fs::create_dir_all(&root)?;
        Scene { objects: vec![] }.save(root.join("town.ron"))?;
        let catalog = SceneCatalog::new(&root, ["missing.ron", "town.ron"])?;
        let mut set = RuntimeScenes::default();
        let mut assets = Assets::default();
        let old = set.create("Untitled");
        let index = catalog.index_of("town").unwrap();
        let id = catalog
            .start_load(index, SceneLoadMode::Additive)?
            .finish(&mut set, &mut assets)?;
        assert_eq!(set.by_build_index(1), Some(id));
        assert_eq!(set.by_path("town.ron"), Some(id));
        assert!(catalog
            .load(0, SceneLoadMode::Single, &mut set, &mut assets)
            .is_err());
        assert_eq!(set.active(), Some(old));
        let next = catalog.load(index, SceneLoadMode::Single, &mut set, &mut assets)?;
        assert_eq!(set.active(), Some(next));
        assert_eq!(set.iter().count(), 1);
        assert_eq!(set.by_path("town.ron"), Some(next));
        std::fs::remove_file(root.join("town.ron"))?;
        std::fs::remove_dir(root)?;
        Ok(())
    }
}
