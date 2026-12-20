use super::*;
use std::any::Any;
use std::collections::{HashMap, HashSet};
use std::sync::{Arc, Weak};

pub type OwnerObject = dyn Any + Send + Sync;
/// Independent fields match PhysicsUserData. Application references are non-owning.
#[derive(Clone, Default)]
pub struct PhysicsUserData2D {
    pub object: Option<Weak<OwnerObject>>,
    pub object_id: Option<hecs::Entity>,
    pub mask: crate::physics::PhysicsMask,
    pub float: f32,
    pub integer: i32,
    pub unsigned: u64,
    pub boolean: bool,
}
/// Generational IDs for application objects referenced by physics data in any world.
#[derive(Default)]
struct ObjectIds {
    objects: hecs::World,
    by_address: HashMap<usize, hecs::Entity>,
    next_collection: usize,
}
impl ObjectIds {
    fn shared() -> std::sync::MutexGuard<'static, Self> {
        static IDS: std::sync::OnceLock<std::sync::Mutex<ObjectIds>> = std::sync::OnceLock::new();
        IDS.get_or_init(Default::default)
            .lock()
            .unwrap_or_else(|e| e.into_inner())
    }
    fn intern(&mut self, object: &Arc<OwnerObject>) -> hecs::Entity {
        let address = Arc::as_ptr(object).cast::<()>() as usize;
        if let Some(&id) = self.by_address.get(&address) {
            return id;
        }
        if self.by_address.len() >= self.next_collection {
            self.by_address.retain(|_, id| {
                let expired = self
                    .objects
                    .get::<&Weak<OwnerObject>>(*id)
                    .is_ok_and(|weak| weak.strong_count() == 0);
                if expired {
                    let _ = self.objects.despawn(*id);
                }
                !expired
            });
            self.next_collection = self.by_address.len().saturating_mul(2).max(64);
        }
        let id = self.objects.spawn((Arc::downgrade(object),));
        self.by_address.insert(address, id);
        id
    }
}
impl PhysicsUserData2D {
    pub fn set_object_value(&mut self, value: Option<&Arc<OwnerObject>>) {
        self.object_id = value.map(|o| ObjectIds::shared().intern(o));
        self.object = value.map(Arc::downgrade);
    }
    pub fn object_value(&self) -> Option<Arc<OwnerObject>> {
        if let Some(object) = &self.object {
            return object.upgrade();
        }
        let id = self.object_id?;
        ObjectIds::shared()
            .objects
            .get::<&Weak<OwnerObject>>(id)
            .ok()?
            .upgrade()
    }
    pub fn object_value_id(&self) -> Option<hecs::Entity> {
        self.object_id.or_else(|| {
            let object = self.object.as_ref()?.upgrade()?;
            Some(ObjectIds::shared().intern(&object))
        })
    }
}
#[derive(Clone)]
pub struct PhysicsOwnerKey {
    id: u64,
    world: u64,
    object: Option<Weak<OwnerObject>>,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum OwnedPhysicsObject {
    Chain(PhysicsChainHandle),
    World,
    Body(PhysicsBodyHandle),
    Shape(PhysicsShapeHandle),
    Joint(PhysicsJointHandle),
}
#[derive(Default)]
pub(super) struct Owners {
    next: u64,
    bindings: HashMap<OwnedPhysicsObject, PhysicsOwnerKey>,
    data: HashMap<OwnedPhysicsObject, PhysicsUserData2D>,
}
impl PhysicsWorld2D {
    pub fn create_owner_key(
        &mut self,
        object: Option<&Arc<OwnerObject>>,
    ) -> Result<PhysicsOwnerKey> {
        let id = self.owners.next;
        ensure!(id < (1u64 << 63), "Owner keys exhausted");
        self.owners.next = id
            .checked_add(1)
            .ok_or_else(|| anyhow::anyhow!("Owner keys exhausted"))?;
        Ok(PhysicsOwnerKey {
            id,
            world: self.id,
            object: object.map(Arc::downgrade),
        })
    }
    pub(super) fn owner_key_matches(
        &self,
        h: OwnedPhysicsObject,
        supplied: Option<&PhysicsOwnerKey>,
    ) -> bool {
        self.owners
            .bindings
            .get(&h)
            .is_none_or(|key| supplied.is_some_and(|k| k.world == key.world && k.id == key.id))
    }
    pub(super) fn check_object(&self, h: OwnedPhysicsObject) -> Result<()> {
        match h {
            OwnedPhysicsObject::World => {}
            OwnedPhysicsObject::Chain(c) => {
                self.chain_segments(c)?;
            }
            OwnedPhysicsObject::Body(b) => {
                self.entity(b)?;
            }
            OwnedPhysicsObject::Shape(s) => {
                self.fixture(s)?;
            }
            OwnedPhysicsObject::Joint(j) => {
                self.joint(j)?;
            }
        }
        Ok(())
    }
    /// The association is write-once and does not keep the application object alive.
    pub fn set_owner(
        &mut self,
        objects: &[OwnedPhysicsObject],
        key: &PhysicsOwnerKey,
    ) -> Result<()> {
        ensure!(key.world == self.id, "Foreign owner key");
        for &h in objects {
            self.check_object(h)?;
            ensure!(
                !self.owners.bindings.contains_key(&h),
                "Object already has an owner"
            );
        }
        for &h in objects {
            self.owners.bindings.insert(h, key.clone());
            self.propagate_chain_owner(h);
        }
        Ok(())
    }
    pub fn owner(&self, h: OwnedPhysicsObject) -> Result<Option<Arc<OwnerObject>>> {
        self.check_object(h)?;
        Ok(self
            .owners
            .bindings
            .get(&h)
            .and_then(|key| key.object.as_ref()?.upgrade()))
    }
    pub fn set_owner_user_data(
        &mut self,
        h: OwnedPhysicsObject,
        key: &PhysicsOwnerKey,
        data: u64,
    ) -> Result<()> {
        self.check_object(h)?;
        let bound = self
            .owners
            .bindings
            .get_mut(&h)
            .ok_or_else(|| anyhow::anyhow!("Object has no owner"))?;
        ensure!(
            key.world == self.id && key.id == bound.id,
            "Incorrect owner key"
        );
        self.owners.data.entry(h).or_default().unsigned = data;
        Ok(())
    }
    pub fn owner_user_data(&self, h: OwnedPhysicsObject) -> Result<Option<u64>> {
        self.check_object(h)?;
        Ok(self
            .owners
            .data
            .get(&h)
            .map(|d| d.unsigned)
            .or_else(|| self.owners.bindings.contains_key(&h).then_some(0)))
    }
    /// Repeated calls for the same live object produce the same numeric key.
    pub fn numeric_owner_key(object: Option<&Arc<OwnerObject>>) -> i32 {
        use std::{
            hash::{Hash, Hasher},
            sync::OnceLock,
        };
        static SEED: OnceLock<std::collections::hash_map::RandomState> = OnceLock::new();
        use std::hash::BuildHasher;
        let mut hash = SEED.get_or_init(Default::default).build_hasher();
        object
            .map(|v| Arc::as_ptr(v).cast::<()>() as usize)
            .hash(&mut hash);
        hash.finish() as i32
    }
    fn numeric_binding(&self, object: Option<&Arc<OwnerObject>>, key: i32) -> PhysicsOwnerKey {
        PhysicsOwnerKey {
            id: (1u64 << 63) | u64::from(key as u32),
            world: self.id,
            object: object.map(Arc::downgrade),
        }
    }
    /// Assign valid, previously unowned entries. A duplicate leaves other entries in the batch eligible.
    pub fn assign_owners(
        &mut self,
        objects: &[OwnedPhysicsObject],
        object: Option<&Arc<OwnerObject>>,
        key: i32,
    ) -> usize {
        let binding = self.numeric_binding(object, key);
        let mut count = 0;
        for &h in objects {
            if self.check_object(h).is_ok() {
                if let std::collections::hash_map::Entry::Vacant(slot) =
                    self.owners.bindings.entry(h)
                {
                    slot.insert(binding.clone());
                    self.propagate_chain_owner(h);
                    count += 1;
                }
            }
        }
        count
    }
    pub(super) fn propagate_chain_owner(&mut self, h: OwnedPhysicsObject) {
        let OwnedPhysicsObject::Chain(chain) = h else { return };
        let Some(key) = self.owners.bindings.get(&h).cloned() else { return };
        // A chain replaces even pre-existing link bindings. Link payloads stay local.
        let links = self.chain_segments(chain).expect("live chain").to_vec();
        for link in links {
            self.owners.bindings.insert(OwnedPhysicsObject::Shape(link), key.clone());
        }
    }

    pub(super) fn numeric_key_matches(&self, h: OwnedPhysicsObject, key: i32) -> bool {
        let binding = self.numeric_binding(None, key);
        self.owner_key_matches(h, Some(&binding))
    }
    /// Destroy a physics object with its numeric key. Destroy worlds through PhysicsScenes2D.
    pub fn destroy_owned(&mut self, h: OwnedPhysicsObject, key: i32) -> Result<bool> {
        self.check_object(h)?;
        if !self.numeric_key_matches(h, key) {
            return Ok(false);
        }
        self.destroy_authorized(h)?;
        Ok(true)
    }
    pub fn destroy_owned_with_key(
        &mut self,
        h: OwnedPhysicsObject,
        key: &PhysicsOwnerKey,
    ) -> Result<bool> {
        self.check_object(h)?;
        if !self.owner_key_matches(h, Some(key)) {
            return Ok(false);
        }
        self.destroy_authorized(h)?;
        Ok(true)
    }
    fn destroy_authorized(&mut self, h: OwnedPhysicsObject) -> Result<()> {
        match h {
            OwnedPhysicsObject::World => anyhow::bail!("Destroy the world through PhysicsScenes2D"),
            OwnedPhysicsObject::Body(body) => self.remove_body(body),
            OwnedPhysicsObject::Shape(shape) => {
                ensure!(!self.chains.is_segment(shape),"Remove chain segments through their owning chain");
                self.remove_shape(shape)
            },
            OwnedPhysicsObject::Joint(joint) => self.remove_joint(joint),
            OwnedPhysicsObject::Chain(chain) => self.remove_chain(chain),
        }
    }
    pub fn assign_owner(
        &mut self,
        h: OwnedPhysicsObject,
        object: Option<&Arc<OwnerObject>>,
    ) -> i32 {
        let key = Self::numeric_owner_key(object);
        self.assign_owners(&[h], object, key);
        key
    }
    pub fn physics_user_data(&self, h: OwnedPhysicsObject) -> Result<PhysicsUserData2D> {
        self.check_object(h)?;
        Ok(self.owners.data.get(&h).cloned().unwrap_or_default())
    }
    pub fn set_physics_user_data(
        &mut self,
        h: OwnedPhysicsObject,
        mut data: PhysicsUserData2D,
        key: i32,
    ) -> Result<bool> {
        self.check_object(h)?;
        if matches!(h, OwnedPhysicsObject::Chain(_)) && key != 0 && !self.owners.bindings.contains_key(&h) {
            return Ok(false);
        }
        let key = self.numeric_binding(None, key);
        if !self.owner_key_matches(h, Some(&key)) {
            return Ok(false);
        }
        data.object_id = data.object_value_id();
        self.owners.data.insert(h, data);
        Ok(true)
    }
    pub(super) fn forget_owner(&mut self, object: OwnedPhysicsObject) {
        self.owners.bindings.remove(&object);
        self.owners.data.remove(&object);
    }
    pub(super) fn remove_dead_owners(&mut self) {
        if self.owners.bindings.is_empty() && self.owners.data.is_empty() {
            return;
        }
        let dead: HashSet<_> = self
            .owners
            .bindings
            .keys()
            .chain(self.owners.data.keys())
            .copied()
            .filter(|h| self.check_object(*h).is_err())
            .collect();
        self.owners.bindings.retain(|h, _| !dead.contains(h));
        self.owners.data.retain(|h, _| !dead.contains(h));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn object_values_share_ids_and_keep_them_after_destruction() -> Result<()> {
        let object: Arc<OwnerObject> = Arc::new(String::from("hero"));
        let mut a = PhysicsUserData2D::default();
        a.set_object_value(Some(&object));
        let id = a.object_value_id().unwrap();
        let mut world = PhysicsWorld2D::new();
        let b = PhysicsUserData2D {
            object: Some(Arc::downgrade(&object)),
            ..Default::default()
        };
        assert!(world.set_physics_user_data(OwnedPhysicsObject::World, b, 0)?);
        assert_eq!(
            world
                .physics_user_data(OwnedPhysicsObject::World)?
                .object_value_id(),
            Some(id)
        );
        let by_id = PhysicsUserData2D {
            object_id: Some(id),
            ..Default::default()
        };
        assert!(Arc::ptr_eq(&by_id.object_value().unwrap(), &object));
        drop(object);
        assert!(a.object_value().is_none() && by_id.object_value().is_none());
        assert_eq!(a.object_value_id(), Some(id));
        a.set_object_value(None);
        assert!(a.object_value_id().is_none());
        Ok(())
    }
    #[test]
    fn numeric_owner_batches_keep_unowned_data_and_skip_occupied_slots() -> Result<()> {
        let mut world = PhysicsWorld2D::new();
        let a =
            OwnedPhysicsObject::Body(world.create_body(Default::default(), Default::default())?);
        let b =
            OwnedPhysicsObject::Body(world.create_body(Default::default(), Default::default())?);
        let owner: Arc<OwnerObject> = Arc::new("Owner");
        let data = PhysicsUserData2D {
            object: Some(Arc::downgrade(&owner)),
            integer: -123,
            unsigned: 456,
            float: 2.5,
            boolean: true,
            mask: crate::physics::PhysicsMask(1 << 63),
            ..Default::default()
        };
        assert!(world.set_physics_user_data(a, data.clone(), 0)?);
        let key = world.assign_owner(a, Some(&owner));
        assert_eq!(key, PhysicsWorld2D::numeric_owner_key(Some(&owner)));
        assert_eq!(world.assign_owners(&[a, b], Some(&owner), -19), 1);
        assert!(world.set_physics_user_data(b, data, -19)?);
        assert!(!world.set_physics_user_data(b, Default::default(), 0)?);
        assert_eq!(world.physics_user_data(a)?.integer, -123);
        assert_eq!(world.physics_user_data(b)?.float, 2.5);
        drop(owner);
        assert!(
            world.owner(b)?.is_none()
                && world
                    .physics_user_data(a)?
                    .object
                    .unwrap()
                    .upgrade()
                    .is_none()
        );
        assert!(!world.destroy_owned(b, 82)?);
        assert!(world.destroy_owned(b, -19)?);
        Ok(())
    }
    #[test]
    fn owner_keys_are_scoped_write_once_and_weak() -> Result<()> {
        let mut world = PhysicsWorld2D::new();
        let body = world.create_body(Default::default(), Default::default())?;
        let object: Arc<OwnerObject> = Arc::new("player");
        let key = world.create_owner_key(Some(&object))?;
        let other = world.create_owner_key(None)?;
        let h = OwnedPhysicsObject::Body(body);
        world.set_owner(&[h], &key)?;
        assert!(world.set_owner(&[h], &key).is_err());
        assert!(world.set_owner_user_data(h, &other, 1).is_err());
        world.set_owner_user_data(h, &key, 123)?;
        assert_eq!(world.owner_user_data(h)?, Some(123));
        drop(object);
        assert!(world.owner(h)?.is_none());
        Ok(())
    }
}
