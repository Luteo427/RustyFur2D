//! Load game assets by extensionless path relative to any Resources directory.
use super::{TextureAsset, relative_asset_path, valid_asset_path};
use anyhow::{Context, Result, ensure};
use std::any::{Any, TypeId};
use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, OnceLock, Weak};

mod object_address;
mod live;
pub use live::ResourceObject2D;
pub use object_address::ResourceObjectRef2D;

pub type ResourceValue = Arc<dyn Any + Send + Sync>;
type Decode = Arc<dyn Fn(&Path, &Path) -> Result<ResourceValue> + Send + Sync>;
struct CachedResource {
    value: ResourceValue,
    reference: crate::object_reference::JsonObjectRef,
    _parent: Option<ResourceValue>,
    pins: Arc<()>,
}
type Slot = Arc<OnceLock<std::result::Result<CachedResource, String>>>;
type CacheKey = (usize, Option<(usize, usize, usize)>);

#[derive(Clone)]
struct Loader {
    kind: TypeId,
    decode: Decode,
}
#[derive(Clone)]
struct Projection {
    child_name: &'static str,
    parent: TypeId,
    child: TypeId,
    len: Arc<dyn Fn(&ResourceValue) -> usize + Send + Sync>,
    get: Arc<dyn Fn(&ResourceValue, usize) -> Option<ResourceValue> + Send + Sync>,
}
pub struct ResourceLoaders {
    extensions: BTreeMap<String, Loader>,
    projections: Vec<Projection>,
    protected_types: HashSet<TypeId>,
}
impl Default for ResourceLoaders {
    fn default() -> Self {
        let mut r = Self {
            extensions: Default::default(),
            projections: Vec::new(),
            protected_types: HashSet::from([TypeId::of::<crate::prefab::PrefabAsset>()]),
        };
        r.register(&["png"], |_, p| TextureAsset::load(p));
        r.register(&["prefab"], |_, p| crate::prefab::PrefabAsset::load(p));
        r.register(&["ron"], |_, p| crate::scene::Scene::load(p));
        r.register(&["rfanim"], |_, p| {
            crate::animation::Animator2D::load_asset(p)
        });
        r.register(&["rfpalette"], |_, p| {
            crate::project_data::load_at::<crate::tiles::TilePalette2D>(p)
        });
        r.register(&["rfmaterial"], |root, p| {
            crate::render_components::SpriteMaterial2D::load_asset(
                root,
                &relative_asset_path(root, p)?,
            )
        });
        r.register(
            &[crate::physics::PhysicsMaterial2D::EXTENSION],
            |root, p| crate::physics::PhysicsMaterial2D::load(root, &relative_asset_path(root, p)?),
        );
        r.register(&["wav", "ogg", "mp3"], |root, p| {
            let clip = crate::audio::AudioClip2D::from_asset_path(root, p)?;
            crate::audio::pcm::PcmClip2D::from_asset(&clip, root)
        });
        r.register(&["txt", "md", "wgsl", "json", "xml", "csv"], |_, p| {
            Ok(std::fs::read_to_string(p)?)
        });
        r.register(&["bytes"], |_, p| Ok(std::fs::read(p)?));
        r.register_subassets::<crate::tiles::TilePalette2D, crate::tiles::Tile2D>(|p| &p.0);
        r
    }
}
impl ResourceLoaders {
    /// For custom game objects, components, bundles or managers whose lifetime is
    /// managed as a whole. Ordinary unused-resource collection still applies.
    pub fn protect_from_individual_unload<T: Any>(&mut self) {
        self.protected_types.insert(TypeId::of::<T>());
    }

    pub fn register_subassets<P: Any + Send + Sync, T: Any + Send + Sync + Clone>(
        &mut self,
        values: fn(&P) -> &[T],
    ) {
        self.projections.push(Projection {
            parent: TypeId::of::<P>(),
            child: TypeId::of::<T>(),
            child_name: std::any::type_name::<T>(),
            len: Arc::new(move |v| v.downcast_ref::<P>().map_or(0, |p| values(p).len())),
            get: Arc::new(move |v, i| {
                Some(Arc::new(values(v.downcast_ref::<P>()?).get(i)?.clone()))
            }),
        });
    }
    pub fn register<T: Any + Send + Sync>(
        &mut self,
        extensions: &[&str],
        decode: impl Fn(&Path, &Path) -> Result<T> + Send + Sync + 'static,
    ) {
        let loader = Loader {
            kind: TypeId::of::<T>(),
            decode: Arc::new(move |root, path| Ok(Arc::new(decode(root, path)?))),
        };
        for ext in extensions {
            self.extensions
                .insert(ext.to_ascii_lowercase(), loader.clone());
        }
    }
}
struct Entry {
    key: String,
    path: PathBuf,
    loader: Loader,
}
struct Catalog {
    identity: crate::object_reference::JsonObjectRef,
    root: PathBuf,
    entries: Vec<Entry>,
    cache: Mutex<HashMap<CacheKey, Slot>>,
    projections: Vec<Projection>,
    protected_types: HashSet<TypeId>,
}
#[derive(Clone)]
pub struct Resources2D(Arc<Catalog>);
/// A live reference into a catalog. Unloading its asset invalidates every copy.
pub struct ResourceHandle2D<T: ?Sized> {
    catalog: Weak<Catalog>,
    key: CacheKey,
    slot: Weak<OnceLock<std::result::Result<CachedResource, String>>>,
    value: Weak<T>,
    _pin: Arc<()>,
}
impl<T: ?Sized> Clone for ResourceHandle2D<T> {
    fn clone(&self) -> Self {
        Self { catalog: self.catalog.clone(), key: self.key, slot: self.slot.clone(),
            value: self.value.clone(), _pin: self._pin.clone() }
    }
}
impl<T: ?Sized> ResourceHandle2D<T> {
    /// Borrow the current instance for one read. Later reads observe explicit unloading.
    pub fn with<R>(&self, read: impl FnOnce(&T) -> R) -> Option<R> {
        self.resolve().map(|value| read(&value))
    }
    /// An independent snapshot. Use ResourceObject2D for invalidation on every access.
    pub fn resolve(&self) -> Option<Arc<T>> {
        let catalog = self.catalog.upgrade()?;
        let cache = catalog.cache.lock().unwrap();
        let current = cache.get(&self.key)?;
        if !self.slot.ptr_eq(&Arc::downgrade(current)) { return None; }
        self.value.upgrade()
    }
    pub(crate) fn removable_identity(&self) -> Option<crate::object_reference::JsonObjectRef> {
        let catalog = self.catalog.upgrade()?;
        let cache = catalog.cache.lock().unwrap();
        let slot = cache.get(&self.key)?;
        if !self.slot.ptr_eq(&Arc::downgrade(slot)) { return None; }
        let cached = slot.get()?.as_ref().ok()?;
        (!catalog.protected_types.contains(&cached.value.as_ref().type_id())).then_some(cached.reference)
    }
    pub fn unload(&self) -> bool where T: Any + Send + Sync {
        let Some(catalog) = self.catalog.upgrade() else { return false; };
        Resources2D(catalog).evict_handle(self)
    }
}
impl Resources2D {
    pub fn open(root: &Path) -> Result<Self> {
        Self::with_loaders(root, ResourceLoaders::default())
    }
    pub fn with_loaders(root: &Path, loaders: ResourceLoaders) -> Result<Self> {
        let root = root.canonicalize()?;
        let mut entries = Vec::new();
        let mut dirs = vec![(root.clone(), None::<PathBuf>)];
        while let Some((dir, base)) = dirs.pop() {
            for item in std::fs::read_dir(dir)? {
                let item = item?;
                let path = item.path();
                let ty = item.file_type()?;
                if ty.is_dir() {
                    let next = if item
                        .file_name()
                        .to_string_lossy()
                        .eq_ignore_ascii_case("Resources")
                    {
                        Some(path.clone())
                    } else {
                        base.clone()
                    };
                    dirs.push((path, next));
                } else if ty.is_file() {
                    let Some(base) = &base else { continue };
                    let Some(loader) = path
                        .extension()
                        .and_then(|e| e.to_str())
                        .and_then(|e| loaders.extensions.get(&e.to_ascii_lowercase()))
                    else {
                        continue;
                    };
                    let key = relative_asset_path(base, &path.with_extension(""))?.to_lowercase();
                    entries.push(Entry {
                        key,
                        path,
                        loader: loader.clone(),
                    });
                }
            }
        }
        entries.sort_by(|a, b| a.key.cmp(&b.key).then(a.path.cmp(&b.path)));
        Ok(Self(Arc::new(Catalog {
            identity: crate::object_reference::JsonObjectRef::allocate(),
            root,
            entries,
            projections: loaders.projections,
            protected_types: loaders.protected_types,
            cache: Default::default(),
        })))
    }
    fn matches(&self, path: &str, kind: Option<TypeId>, directory: bool) -> Result<Vec<usize>> {
        ensure!(
            (directory && path.is_empty()) || valid_asset_path(path),
            "Invalid resource path"
        );
        let key = path.to_lowercase();
        let prefix = format!("{key}/");
        Ok(self
            .0
            .entries
            .iter()
            .enumerate()
            .filter(|(_, e)| {
                kind.is_none_or(|t| {
                    t == e.loader.kind
                        || self
                            .0
                            .projections
                            .iter()
                            .any(|p| p.parent == e.loader.kind && p.child == t)
                }) && (e.key == key || directory && (key.is_empty() || e.key.starts_with(&prefix)))
            })
            .map(|(i, _)| i)
            .collect())
    }
    fn read(
        &self,
        id: usize,
        child: Option<(usize, usize)>,
        parent: Option<&ResourceValue>,
    ) -> Result<ResourceValue> {
        let key = (
            id,
            child.zip(parent).map(|((projection, index), asset)| {
                (projection, index, Arc::as_ptr(asset).cast::<()>() as usize)
            }),
        );
        let slot = {
            let mut cache = self.0.cache.lock().unwrap();
            if let Some((projection, index)) = child {
                let parent = parent.context("Missing subasset source")?;
                let current = cache.get(&(id, None)).and_then(|s| s.get()).and_then(|v| v.as_ref().ok());
                if !current.is_some_and(|v| Arc::ptr_eq(&v.value, parent)) {
                    // A concurrent unload superseded this read. Finish the caller's snapshot without caching it.
                    drop(cache);
                    return (self.0.projections[projection].get)(parent, index)
                        .context("Resource no longer exists");
                }
            }
            cache.entry(key).or_default().clone()
        };
        let e = &self.0.entries[id];
        let value = slot.get_or_init(|| {
            if let Some((projection, index)) = child {
                return parent
                    .and_then(|v| (self.0.projections[projection].get)(v, index))
                    .map(|value| CachedResource {
                        value,
                        reference: crate::object_reference::JsonObjectRef::allocate(),
                        _parent: parent.cloned(),
                        pins: Arc::new(()),
                    })
                    .ok_or_else(|| "Resource no longer exists".into());
            }
            (e.loader.decode)(&self.0.root, &e.path)
                .map(|value| CachedResource {
                    value,
                    reference: crate::object_reference::JsonObjectRef::allocate(),
                    _parent: None,
                    pins: Arc::new(()),
                })
                .map_err(|err| format!("{}: {err:#}", e.path.display()))
        });
        match value {
            Ok(v) => Ok(v.value.clone()),
            Err(error) => {
                let mut cache = self.0.cache.lock().unwrap();
                if cache.get(&key).is_some_and(|s| Arc::ptr_eq(s, &slot)) {
                    cache.remove(&key);
                }
                Err(anyhow::anyhow!("{error}"))
            }
        }
    }
    pub fn load(&self, path: &str, kind: Option<TypeId>) -> Result<Option<ResourceValue>> {
        Ok(self.collect(path, kind, false)?.into_iter().next())
    }
    fn collect(&self, path: &str, kind: Option<TypeId>, all: bool) -> Result<Vec<ResourceValue>> {
        let mut results = Vec::new();
        for id in self.matches(path, kind, all)? {
            let main = self.read(id, None, None)?;
            let ty = self.0.entries[id].loader.kind;
            if kind.is_none_or(|k| k == ty) {
                if !all {
                    return Ok(vec![main]);
                }
                results.push(main.clone());
            }
            for (p, projection) in self
                .0
                .projections
                .iter()
                .enumerate()
                .filter(|(_, p)| p.parent == ty && kind.is_none_or(|k| k == p.child))
            {
                for i in 0..(projection.len)(&main) {
                    results.push(self.read(id, Some((p, i)), Some(&main))?);
                    if !all {
                        return Ok(results);
                    }
                }
            }
        }
        Ok(results)
    }
    pub fn load_typed<T: Any + Send + Sync>(&self, path: &str) -> Result<Option<Arc<T>>> {
        self.load(path, Some(TypeId::of::<T>()))?
            .map(|v| {
                v.downcast()
                    .map_err(|_| anyhow::anyhow!("Incorrect resource type"))
            })
            .transpose()
    }
    pub fn handle<T: Any + Send + Sync + ?Sized>(&self, asset: &Arc<T>) -> Option<ResourceHandle2D<T>> {
        let pointer = Arc::as_ptr(asset).cast::<()>();
        let cache = self.0.cache.lock().unwrap();
        cache.iter().find_map(|(&key, slot)| {
            let resource = slot.get()?.as_ref().ok()?;
            (Arc::as_ptr(&resource.value).cast::<()>() == pointer).then(|| ResourceHandle2D {
                catalog: Arc::downgrade(&self.0),
                key,
                slot: Arc::downgrade(slot),
                value: Arc::downgrade(asset),
                _pin: resource.pins.clone(),
            })
        })
    }

    pub fn load_handle<T: Any + Send + Sync>(&self, path: &str) -> Result<Option<ResourceHandle2D<T>>> {
        Ok(self.load_typed::<T>(path)?.and_then(|asset| self.handle(&asset)))
    }

    pub fn object_reference<T: Any + Send + Sync + ?Sized>(&self, value: &Arc<T>) -> Option<crate::object_reference::JsonObjectRef> {
        let pointer = Arc::as_ptr(value).cast::<()>();
        self.0.cache.lock().unwrap().values().find_map(|slot| {
            let resource = slot.get()?.as_ref().ok()?;
            (Arc::as_ptr(&resource.value).cast::<()>() == pointer).then_some(resource.reference)
        })
    }

    pub fn resolve_object_reference<T: Any + Send + Sync>(&self, reference: crate::object_reference::JsonObjectRef) -> Option<Arc<T>> {
        if reference.is_null() { return None; }
        self.0.cache.lock().unwrap().values().find_map(|slot| {
            let resource = slot.get()?.as_ref().ok()?;
            (resource.reference == reference).then(|| resource.value.clone().downcast::<T>().ok()).flatten()
        })
    }
    pub fn load_all(&self, path: &str, kind: Option<TypeId>) -> Result<Vec<ResourceValue>> {
        self.collect(path, kind, true)
    }
    pub fn load_all_typed<T: Any + Send + Sync>(&self, path: &str) -> Result<Vec<Arc<T>>> {
        self.load_all(path, Some(TypeId::of::<T>()))?
            .into_iter()
            .map(|v| {
                v.downcast()
                    .map_err(|_| anyhow::anyhow!("Incorrect resource type"))
            })
            .collect()
    }
    pub fn load_async(
        &self,
        path: String,
        kind: Option<TypeId>,
    ) -> ResourceRequest<Option<ResourceValue>> {
        let catalog = self.clone();
        ResourceRequest(std::thread::spawn(move || catalog.load(&path, kind)))
    }
    pub fn load_async_typed<T: Any + Send + Sync>(
        &self,
        path: String,
    ) -> ResourceRequest<Option<Arc<T>>> {
        let catalog = self.clone();
        ResourceRequest(std::thread::spawn(move || catalog.load_typed(&path)))
    }
    pub fn unload<T: Any + Send + Sync + ?Sized>(&self, asset: &Arc<T>) -> bool {
        if self.0.protected_types.contains(&asset.as_ref().type_id()) {
            return false;
        }
        let ptr = Arc::as_ptr(asset).cast::<()>();
        let mut cache = self.0.cache.lock().unwrap();
        let n = cache.len();
        cache.retain(|(_, child), slot| {
            let child_of_asset = child.is_some_and(|(_, _, parent)| parent == ptr as usize);
            !child_of_asset && !matches!(slot.get(), Some(Ok(v)) if Arc::as_ptr(&v.value).cast::<()>() == ptr)
        });
        n != cache.len()
    }
    pub fn unload_unused(&self) -> usize {
        let mut cache = self.0.cache.lock().unwrap();
        let n = cache.len();
        // A live child pins the decoded source. Release unreferenced children first.
        for remove_children in [true, false] {
            cache.retain(|(_, child), slot| {
                child.is_some() != remove_children
                    || Arc::strong_count(slot) > 1
                    || !matches!(slot.get(),Some(Ok(v)) if Arc::strong_count(&v.value)==1 && Arc::strong_count(&v.pins)==1)
            });
        }
        n - cache.len()
    }
    pub fn unload_unused_async(&self) -> ResourceRequest<usize> {
        let catalog = self.clone();
        ResourceRequest(std::thread::spawn(move || Ok(catalog.unload_unused())))
    }
}
pub struct ResourceRequest<T>(std::thread::JoinHandle<Result<T>>);
impl<T> ResourceRequest<T> {
    pub fn is_ready(&self) -> bool {
        self.0.is_finished()
    }
    pub fn finish(self) -> Result<T> {
        self.0.join().ok().context("Resource worker panicked")?
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn individual_unload_checks_the_actual_resource_type_and_origin() -> Result<()> {
        let root = tempfile::tempdir()?;
        let dir = root.path().join("Resources");
        std::fs::create_dir(&dir)?;
        let scene: crate::scene::Scene = ron::from_str(r#"(objects:[(name:"Fox",
            transform:(position:(0.,0.,0.),rotation:(0.,0.,0.,1.),scale:(1.,1.,1.)),
            sprite:(size:(1.,1.),uv:(0.,0.,1.,1.),tint:(1.,1.,1.,1.),flip_x:false),collider:None)])"#)?;
        crate::prefab::PrefabAsset::capture(&scene, 0)?.save_new(dir.join("fox.prefab"))?;
        let catalog = Resources2D::open(root.path())?;
        let erased = catalog.load("fox", None)?.unwrap();
        let typed = catalog.load_handle::<crate::prefab::PrefabAsset>("fox")?.unwrap();
        assert!(!catalog.unload(&erased));
        assert!(!typed.unload());
        assert!(typed.with(|_| ()).is_some());
        assert!(!catalog.unload(&Arc::new("runtime object".to_owned())));
        Ok(())
    }
    #[test]
    fn subassets_share_identity_and_can_be_evicted_individually() -> Result<()> {
        use crate::tiles::{Tile2D, TilePalette2D};
        let temp = tempfile::tempdir()?;
        let dir = temp.path().join("Resources");
        std::fs::create_dir(&dir)?;
        let tiles = TilePalette2D(vec![
            Tile2D::default(),
            Tile2D {
                rule: Some(2),
                ..Tile2D::default()
            },
        ]);
        std::fs::write(dir.join("tiles.rfpalette"), ron::to_string(&tiles)?)?;
        let r = Resources2D::open(temp.path())?;
        let v = r.load_all_typed::<Tile2D>("tiles")?;
        assert_eq!(v.len(), 2);
        assert_eq!(v[1].rule, Some(2));
        assert!(Arc::ptr_eq(
            &r.load_typed::<Tile2D>("tiles")?.unwrap(),
            &v[0]
        ));
        let old_ref = r.object_reference(&v[0]).unwrap();
        assert!(Arc::ptr_eq(&v[0], &r.resolve_object_reference::<Tile2D>(old_ref).unwrap()));
        assert!(r.resolve_object_reference::<TilePalette2D>(old_ref).is_none());
        assert!(r.unload(&v[0]));
        let again = r.load_all_typed::<Tile2D>("tiles")?;
        assert!(r.resolve_object_reference::<Tile2D>(old_ref).is_none());
        assert_ne!(r.object_reference(&again[0]).unwrap(), old_ref);
        assert!(Arc::ptr_eq(&again[1], &v[1]));
        assert!(!Arc::ptr_eq(&again[0], &v[0]));
        assert_eq!(r.load_all("tiles", None)?.len(), 3);
        assert_eq!(r.unload_unused(), 0);
        let source = r.load_typed::<TilePalette2D>("tiles")?.unwrap();
        let child_handle = r.handle(&again[0]).unwrap();
        let source_handle = r.handle(&source).unwrap();
        assert!(source_handle.unload());
        // A projected read that began before unloading its parent cannot repopulate the cache.
        let old_parent: ResourceValue = source.clone();
        let late = r.read(0, Some((0, 0)), Some(&old_parent))?;
        assert!(r.handle(&late).is_none());
        assert!(child_handle.resolve().is_none());
        assert!(source_handle.resolve().is_none());
        std::fs::write(
            dir.join("tiles.rfpalette"),
            ron::to_string(&TilePalette2D(vec![Tile2D::default()]))?,
        )?;
        let fresh = r.load_all_typed::<Tile2D>("tiles")?;
        assert_eq!(fresh.len(), 1);
        assert!(!Arc::ptr_eq(&fresh[0], &again[0]));
        Ok(())
    }
    #[test]
    fn resources_are_typed_shared_by_async_reads_and_reloaded_after_eviction() -> Result<()> {
        let temp = tempfile::tempdir()?;
        let dir = temp.path().join("UI/Resources/Dialogs");
        std::fs::create_dir_all(&dir)?;
        std::fs::write(dir.join("Intro.txt"), "one")?;
        std::fs::write(dir.join("Intro.bytes"), b"two")?;
        std::fs::write(temp.path().join("Outside.txt"), "ignored")?;
        let resources = Resources2D::open(temp.path())?;
        let req = resources.load_async_typed::<String>("dialogs/intro".into());
        let a = resources.load_typed::<String>("Dialogs/Intro")?.unwrap();
        let b = req.finish()?.unwrap();
        assert!(Arc::ptr_eq(&a, &b));
        assert_eq!(resources.load_all("dialogs", None)?.len(), 2);
        assert!(resources.load_typed::<String>("Outside")?.is_none());
        assert!(resources.load("../Intro", None).is_err());
        assert_eq!(resources.unload_unused(), 1);
        std::fs::write(dir.join("Intro.txt"), "three")?;
        assert!(resources.unload(&a));
        assert_eq!(a.as_str(), "one");
        let handle = resources.load_handle::<String>("dialogs/intro")?.unwrap();
        let other_handle = handle.clone();
        assert_eq!(resources.unload_unused(), 0);
        assert_eq!(handle.resolve().as_deref().map(String::as_str), Some("three"));
        assert!(other_handle.unload());
        assert!(handle.resolve().is_none());
        assert!(!other_handle.unload());
        assert_eq!(
            resources
                .load_typed::<String>("dialogs/intro")?
                .unwrap()
                .as_str(),
            "three"
        );
        assert_eq!(resources.unload_unused_async().finish()?, 1);
        Ok(())
    }
}
