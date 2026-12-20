use super::*;
use crate::object_reference::JsonObjectRef;
use serde::{Deserialize, Serialize};

/// File, projection and item index identify a main asset or a single child asset.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
struct ChildAddress {
    projection_type: String,
    projection_index: usize,
    item: usize,
}

#[derive(Debug)]
struct Binding {
    catalog: JsonObjectRef,
    object: JsonObjectRef,
    _pin: Arc<()>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ResourceObjectRef2D {
    file: String,
    child: Option<ChildAddress>,
    #[serde(skip)]
    binding: Arc<OnceLock<Binding>>,
}

impl PartialEq for ResourceObjectRef2D {
    fn eq(&self, other: &Self) -> bool {
        self.file == other.file && self.child == other.child
    }
}
impl Eq for ResourceObjectRef2D {}

impl Resources2D {
    pub fn persistent_object_reference<T: Any + Send + Sync + ?Sized>(
        &self,
        asset: &Arc<T>,
    ) -> Option<ResourceObjectRef2D> {
        let handle = self.handle(asset)?;
        let (entry, child) = handle.key;
        let entry = &self.0.entries[entry];
        let child = child.map(|(p, item, _)| {
            let projection = &self.0.projections[p];
            let previous = self.0.projections[..p]
                .iter()
                .filter(|other| {
                    other.parent == projection.parent && other.child == projection.child
                })
                .count();
            ChildAddress {
                projection_type: projection.child_name.to_owned(),
                projection_index: previous,
                item,
            }
        });
        let slot = handle.slot.upgrade()?;
        let object = slot.get()?.as_ref().ok()?;
        Some(ResourceObjectRef2D {
            file: relative_asset_path(&self.0.root, &entry.path).ok()?,
            child,
            binding: Arc::new(OnceLock::from(Binding {
                catalog: self.0.identity,
                object: object.reference,
                _pin: object.pins.clone(),
            })),
        })
    }

    pub fn resolve_persistent_object(
        &self,
        reference: &ResourceObjectRef2D,
    ) -> Result<Option<ResourceValue>> {
        if reference.binding.get().is_none() {
            let path = self.0.root.join(&reference.file);
            let Some(entry) = self.0.entries.iter().position(|e| e.path == path) else {
                return Ok(None);
            };
            let value = if let Some(child) = &reference.child {
                let parent_type = self.0.entries[entry].loader.kind;
                let Some((p, projection)) = self
                    .0
                    .projections
                    .iter()
                    .enumerate()
                    .filter(|(_, p)| {
                        p.parent == parent_type && p.child_name == child.projection_type
                    })
                    .nth(child.projection_index)
                else {
                    return Ok(None);
                };
                let parent = self.read(entry, None, None)?;
                if child.item >= (projection.len)(&parent) {
                    return Ok(None);
                }
                self.read(entry, Some((p, child.item)), Some(&parent))?
            } else {
                self.read(entry, None, None)?
            };
            let Some(handle) = self.handle(&value) else {
                return Ok(None);
            };
            let Some(object) = self.object_reference(&value) else {
                return Ok(None);
            };
            let _ = reference.binding.set(Binding {
                catalog: self.0.identity,
                object,
                _pin: handle._pin,
            });
        }
        let binding = reference.binding.get().expect("Bound resource reference");
        if binding.catalog != self.0.identity {
            return Ok(None);
        }
        Ok(self.0.cache.lock().unwrap().values().find_map(|slot| {
            let value = slot.get()?.as_ref().ok()?;
            (value.reference == binding.object).then(|| value.value.clone())
        }))
    }
}
