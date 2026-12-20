//! Catalog-backed objects never expose an owning pointer to their payload.
//! A read begun before unloading may finish. Later reads see an empty object.
use super::*;
use crate::object_reference::JsonObjectRef;

pub struct ResourceObject2D<T: ?Sized>(ResourceHandle2D<T>);
impl<T: ?Sized> Clone for ResourceObject2D<T> {
    fn clone(&self) -> Self {
        Self(self.0.clone())
    }
}
impl<T: ?Sized> ResourceObject2D<T> {
    pub fn with<R>(&self, read: impl FnOnce(&T) -> R) -> Option<R> {
        self.0.with(read)
    }
    pub fn is_alive(&self) -> bool {
        self.0.with(|_| ()).is_some()
    }
    pub fn instance_id(&self) -> Option<JsonObjectRef> {
        let catalog = self.0.catalog.upgrade()?;
        let cache = catalog.cache.lock().unwrap();
        let slot = cache.get(&self.0.key)?;
        if !self.0.slot.ptr_eq(&Arc::downgrade(slot)) {
            return None;
        }
        Some(slot.get()?.as_ref().ok()?.reference)
    }
}
impl Resources2D {
    pub fn load_object<T: Any + Send + Sync>(
        &self,
        path: &str,
    ) -> Result<Option<ResourceObject2D<T>>> {
        Ok(self.load_handle(path)?.map(ResourceObject2D))
    }
    pub fn load_objects<T: Any + Send + Sync>(
        &self,
        path: &str,
    ) -> Result<Vec<ResourceObject2D<T>>> {
        Ok(self
            .load_all_typed(path)?
            .iter()
            .filter_map(|value| self.handle(value).map(ResourceObject2D))
            .collect())
    }
    pub fn load_object_async<T: Any + Send + Sync>(
        &self,
        path: String,
    ) -> ResourceRequest<Option<ResourceObject2D<T>>> {
        let catalog = self.clone();
        ResourceRequest(std::thread::spawn(move || catalog.load_object(&path)))
    }
    pub fn object_from_id<T: Any + Send + Sync>(
        &self,
        id: JsonObjectRef,
    ) -> Option<ResourceObject2D<T>> {
        self.handle(&self.resolve_object_reference::<T>(id)?)
            .map(ResourceObject2D)
    }
    pub fn object_from_address(
        &self,
        address: &ResourceObjectRef2D,
    ) -> Result<Option<ResourceObject2D<dyn Any + Send + Sync>>> {
        Ok(self
            .resolve_persistent_object(address)?
            .and_then(|v| self.handle(&v))
            .map(ResourceObject2D))
    }
    pub fn unload_asset<T: ?Sized>(&self, object: &ResourceObject2D<T>) -> bool {
        if !object.0.catalog.ptr_eq(&Arc::downgrade(&self.0)) {
            return false;
        }
        self.evict_handle(&object.0)
    }
    pub(super) fn evict_handle<T: ?Sized>(&self, handle: &ResourceHandle2D<T>) -> bool {
        let mut cache = self.0.cache.lock().unwrap();
        let Some(slot) = cache.get(&handle.key) else {
            return false;
        };
        if !handle.slot.ptr_eq(&Arc::downgrade(slot)) {
            return false;
        }
        let Some(Ok(resource)) = slot.get() else {
            return false;
        };
        if self
            .0
            .protected_types
            .contains(&resource.value.as_ref().type_id())
        {
            return false;
        }
        let ptr = Arc::as_ptr(&resource.value).cast::<()>() as usize;
        let mut keys = vec![handle.key];
        if handle.key.1.is_none() {
            keys.extend(
                cache
                    .keys()
                    .copied()
                    .filter(|(_, child)| child.is_some_and(|(_, _, parent)| parent == ptr)),
            );
        }
        // An asset destructor may itself use the catalog.
        let removed: Vec<_> = keys
            .into_iter()
            .filter_map(|key| cache.remove(&key))
            .collect();
        drop(cache);
        drop(removed);
        true
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn active_read_survives_eviction_but_all_object_aliases_expire() -> Result<()> {
        let root = tempfile::tempdir()?;
        let dir = root.path().join("Resources");
        std::fs::create_dir_all(&dir)?;
        std::fs::write(dir.join("story.txt"), "before")?;
        let c = Resources2D::open(root.path())?;
        let other = Resources2D::open(root.path())?;
        let obj = c.load_object::<String>("story")?.unwrap();
        let copy = obj.clone();
        let pending = c
            .load_object_async::<String>("story".into())
            .finish()?
            .unwrap();
        let id = obj.instance_id().unwrap();
        let alias = c.object_from_id::<String>(id).unwrap();
        let all = c.load_objects::<String>("")?;
        assert_eq!(all.len(), 1);
        assert!(!other.unload_asset(&obj));
        assert_eq!(c.unload_unused(), 0);
        let during = copy.with(|s| {
            assert!(c.unload_asset(&alias));
            assert!(pending.with(String::len).is_none());
            s.clone()
        });
        assert_eq!(during.as_deref(), Some("before"));
        std::fs::write(dir.join("story.txt"), "after")?;
        let next = c.load_object::<String>("story")?.unwrap();
        for old in [&obj, &copy, &alias, &pending, &all[0]] {
            assert!(!old.is_alive());
            assert!(old.instance_id().is_none());
            assert!(!c.unload_asset(old));
        }
        assert!(c.object_from_id::<String>(id).is_none());
        assert_ne!(next.instance_id(), Some(id));
        assert_eq!(next.with(Clone::clone).as_deref(), Some("after"));
        Ok(())
    }
}
