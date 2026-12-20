use super::RuntimeSprite2D;
use crate::assets::resources::ResourceValue;
use crate::object_reference::JsonObjectRef;
use std::any::Any;
use std::sync::{Arc, RwLock};

/// Shared identity and typed payload for a runtime scriptable object.
/// Use an interior-mutable payload for data that scripts edit in place.
#[derive(Clone)]
pub struct ScriptableObject2D {
    identity: JsonObjectRef,
    name: Arc<RwLock<String>>,
    value: Arc<RwLock<Option<ResourceValue>>>,
}

impl PartialEq for ScriptableObject2D {
    fn eq(&self, other: &Self) -> bool {
        self.identity == other.identity
    }
}
impl Eq for ScriptableObject2D {}

impl ScriptableObject2D {
    pub fn new<T: Any + Send + Sync>(value: T) -> Self {
        Self::from_shared(Arc::new(value))
    }
    pub fn from_shared(value: ResourceValue) -> Self {
        Self {
            identity: JsonObjectRef::allocate(),
            name: Default::default(),
            value: Arc::new(RwLock::new(Some(value))),
        }
    }
    pub fn name(&self) -> String {
        self.name.read().unwrap_or_else(|e| e.into_inner()).clone()
    }
    pub fn set_name(&self, name: impl Into<String>) {
        let name = name.into();
        *self.name.write().unwrap_or_else(|e| e.into_inner()) = name;
    }
    pub(crate) fn payload(&self) -> Option<ResourceValue> {
        self.value.read().unwrap_or_else(|e| e.into_inner()).clone()
    }
    pub fn identity(&self) -> JsonObjectRef {
        self.identity
    }
    pub fn get<T: Any + Send + Sync>(&self) -> Option<Arc<T>> {
        self.value
            .read()
            .unwrap_or_else(|e| e.into_inner())
            .as_ref()?
            .clone()
            .downcast()
            .ok()
    }
    pub(crate) fn payload_type(&self) -> Option<std::any::TypeId> {
        self.value.read().unwrap_or_else(|e| e.into_inner())
            .as_ref().map(|value| value.as_ref().type_id())
    }
    pub fn is_alive(&self) -> bool {
        self.value
            .read()
            .unwrap_or_else(|e| e.into_inner())
            .is_some()
    }
    /// Existing sprite slots remain occupied but read back as null.
    pub fn destroy(&self) -> bool {
        let old = self.value.write().unwrap_or_else(|e| e.into_inner()).take();
        old.is_some()
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SpriteObjectError {
    NullArgument,
    DestroyedObject,
}
impl std::fmt::Display for SpriteObjectError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::NullArgument => "Missing sprite attachment argument",
            Self::DestroyedObject => "The scriptable object was destroyed",
        })
    }
}
impl std::error::Error for SpriteObjectError {}

impl RuntimeSprite2D {
    pub fn get_scriptable_objects_count(&self) -> u32 {
        self.scriptable_objects
            .read()
            .unwrap_or_else(|e| e.into_inner())
            .len() as u32
    }

    /// Copy at most the buffer length, clearing unused slots. The returned
    /// count includes destroyed entries. The caller owns the resulting array.
    pub fn get_scriptable_objects(&self, out: &mut [Option<ScriptableObject2D>]) -> u32 {
        let snapshot = {
            let slots = self
                .scriptable_objects
                .read()
                .unwrap_or_else(|e| e.into_inner());
            slots[..out.len().min(slots.len())].to_vec()
        };
        let count = snapshot.len();
        let mut values = snapshot.into_iter();
        for slot in out {
            *slot = values.next().filter(ScriptableObject2D::is_alive);
        }
        count as u32
    }

    pub fn add_scriptable_object<'a>(
        &self,
        object: impl Into<Option<&'a ScriptableObject2D>>,
    ) -> Result<bool, SpriteObjectError> {
        self.write_attachment(object.into(), None)
    }

    pub fn set_scriptable_object_at<'a>(
        &self,
        object: impl Into<Option<&'a ScriptableObject2D>>,
        index: u32,
    ) -> Result<bool, SpriteObjectError> {
        self.write_attachment(object.into(), Some(index as usize))
    }

    fn write_attachment(
        &self,
        object: Option<&ScriptableObject2D>,
        index: Option<usize>,
    ) -> Result<bool, SpriteObjectError> {
        let object = object.ok_or(SpriteObjectError::NullArgument)?;
        if !object.is_alive() {
            return Err(SpriteObjectError::DestroyedObject);
        }
        let mut slots = self
            .scriptable_objects
            .write()
            .unwrap_or_else(|e| e.into_inner());
        if slots.contains(object) {
            return Ok(false);
        }
        if let Some(i) = index {
            let Some(slot) = slots.get_mut(i) else {
                return Ok(false);
            };
            let old = std::mem::replace(slot, object.clone());
            // A payload destructor may access this sprite.
            drop(slots);
            drop(old);
        } else {
            if slots.len() >= u32::MAX as usize {
                return Ok(false);
            }
            slots.push(object.clone());
        }
        Ok(true)
    }

    pub fn remove_scriptable_object_at(&self, index: u32) -> bool {
        let mut slots = self
            .scriptable_objects
            .write()
            .unwrap_or_else(|e| e.into_inner());
        if index as usize >= slots.len() {
            return false;
        }
        let removed = slots.remove(index as usize);
        drop(slots);
        drop(removed);
        true
    }

    /// Clone the asset itself. Ordinary Rust Clone shares the original asset
    /// with renderers. An instantiated sprite owns a separate ordered list.
    pub fn instantiate(&self) -> Self {
        let mut copy = self.clone();
        copy.identity = JsonObjectRef::allocate();
        copy.bones = Arc::new(RwLock::new(self.bones()));
        let slots = self
            .scriptable_objects
            .read()
            .unwrap_or_else(|e| e.into_inner())
            .clone();
        copy.scriptable_objects = Arc::new(RwLock::new(slots));
        copy
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::assets::{runtime_sprite::SpriteCreate2D, TextureAsset};
    use std::sync::atomic::{AtomicUsize, Ordering};

    fn sprite() -> RuntimeSprite2D {
        let image = TextureAsset {
            width: 2,
            height: 2,
            rgba: vec![255; 16],
        };
        RuntimeSprite2D::create(
            Arc::new(image),
            SpriteCreate2D::new([0, 0, 2, 2], glam::Vec2::ZERO),
        )
        .unwrap()
    }

    #[test]
    fn native_attachment_sequences_match_status_order_and_buffer_contents() {
        let rows = include_str!("unity_attachments.txt");
        assert_eq!(rows.lines().count(), 800);
        let mut lines = rows.lines();
        for batch in 0..8 {
            let asset = sprite();
            let objects: Vec<_> = (0..12)
                .map(|i| {
                    if i % 2 == 0 {
                        ScriptableObject2D::new(i)
                    } else {
                        ScriptableObject2D::new(i.to_string())
                    }
                })
                .collect();
            for step in 0..100 {
                let row = lines.next().unwrap();
                let f: Vec<i32> = row.split_whitespace().map(|n| n.parse().unwrap()).collect();
                assert_eq!([f[0], f[1]], [batch, step]);
                let object = objects.get(f[3] as usize);
                let index = f[4] as u32;
                let result = match f[2] {
                    0 => asset.add_scriptable_object(object),
                    1 => asset.set_scriptable_object_at(object, index),
                    2 => Ok(asset.remove_scriptable_object_at(index)),
                    3 => {
                        if let Some(o) = object {
                            o.destroy();
                        }
                        Ok(false)
                    }
                    _ => unreachable!(),
                };
                let code = match result {
                    Ok(value) => i32::from(value),
                    Err(SpriteObjectError::NullArgument) => 2,
                    Err(SpriteObjectError::DestroyedObject) => 3,
                };
                assert_eq!(code, f[5], "{row}");
                assert_eq!(asset.get_scriptable_objects_count(), f[6] as u32, "{row}");
                let mut buffer = vec![Some(objects[0].clone()); f[7] as usize];
                assert_eq!(
                    asset.get_scriptable_objects(&mut buffer),
                    f[8] as u32,
                    "{row}"
                );
                let ids: Vec<_> = buffer
                    .iter()
                    .map(|slot| {
                        slot.as_ref()
                            .map_or(-1, |o| objects.iter().position(|v| v == o).unwrap() as i32)
                    })
                    .collect();
                assert_eq!(ids, &f[9..], "{row}");
            }
        }
    }

    #[test]
    fn renderers_share_slots_but_instantiated_sprites_only_share_objects() -> anyhow::Result<()> {
        let asset = sprite();
        let mut world = hecs::World::new();
        let actor = world.spawn(());
        asset.attach(&mut world, actor)?;
        let attached = world.get::<&RuntimeSprite2D>(actor)?;
        let value = ScriptableObject2D::new(AtomicUsize::new(5));
        assert!(asset.add_scriptable_object(&value)?);
        assert!(!attached.add_scriptable_object(&value.clone())?);
        assert!(!asset.set_scriptable_object_at(&value, 0)?);
        assert!(!asset.remove_scriptable_object_at(u32::MAX));
        let copy = attached.instantiate();
        assert_ne!(asset.identity, copy.identity);
        let mut result = [None, None];
        assert_eq!(copy.get_scriptable_objects(&mut result), 1);
        let shared = result[0].take().unwrap();
        assert_eq!(shared.identity(), value.identity());
        assert!(shared.get::<String>().is_none());
        shared
            .get::<AtomicUsize>()
            .unwrap()
            .store(12, Ordering::Relaxed);
        assert_eq!(
            value.get::<AtomicUsize>().unwrap().load(Ordering::Relaxed),
            12
        );
        assert!(attached.remove_scriptable_object_at(0));
        assert_eq!(asset.get_scriptable_objects_count(), 0);
        assert!(value.destroy());
        assert!(!shared.is_alive());
        assert_eq!(copy.get_scriptable_objects(&mut result), 1);
        assert!(result[0].is_none());
        Ok(())
    }
}
