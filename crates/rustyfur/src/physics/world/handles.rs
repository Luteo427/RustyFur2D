use super::*;
use std::collections::HashSet;

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct StandaloneHandle2D {
    pool: u64,
    slot: u64,
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum PhysicsHandle2D {
    Standalone(StandaloneHandle2D),
    Object {
        world: u64,
        object: OwnedPhysicsObject,
    },
}

pub struct PhysicsHandlePool2D {
    id: u64,
    next: u64,
    live: HashSet<u64>,
}

impl Default for PhysicsHandlePool2D {
    fn default() -> Self {
        Self {
            id: NEXT_WORLD.fetch_add(1, Ordering::Relaxed),
            next: 0,
            live: HashSet::new(),
        }
    }
}

impl PhysicsHandlePool2D {
    pub fn create(&mut self) -> Result<PhysicsHandle2D> {
        let slot = self.next;
        self.next = slot
            .checked_add(1)
            .ok_or_else(|| anyhow::anyhow!("Physics handle IDs exhausted"))?;
        self.live.insert(slot);
        Ok(PhysicsHandle2D::Standalone(StandaloneHandle2D {
            pool: self.id,
            slot,
        }))
    }
    pub fn create_batch(&mut self, count: usize) -> Result<Vec<PhysicsHandle2D>> {
        ensure!(
            (1..=100_000).contains(&count),
            "Invalid physics handle batch size"
        );
        ensure!(
            self.next.checked_add(count as u64).is_some(),
            "Physics handle IDs exhausted"
        );
        (0..count).map(|_| self.create()).collect()
    }
    pub fn contains(&self, handle: PhysicsHandle2D) -> bool {
        matches!(handle,PhysicsHandle2D::Standalone(h) if h.pool==self.id && self.live.contains(&h.slot))
    }
    pub fn destroy(&mut self, handle: PhysicsHandle2D) -> bool {
        matches!(handle,PhysicsHandle2D::Standalone(h) if h.pool==self.id && self.live.remove(&h.slot))
    }
    pub fn destroy_batch(&mut self, handles: &[PhysicsHandle2D]) -> usize {
        handles.iter().filter(|&&h| self.destroy(h)).count()
    }
}
impl PhysicsWorld2D {
    pub fn resolve_handle(&self, handle: PhysicsHandle2D) -> Result<OwnedPhysicsObject> {
        let PhysicsHandle2D::Object { world, object } = handle else {
            anyhow::bail!("Standalone handle has no physics object")
        };
        ensure!(world == self.id, "Foreign world handle");
        self.check_object(object)?;
        Ok(object)
    }

    pub fn object_handle(&self, object: OwnedPhysicsObject) -> Result<PhysicsHandle2D> {
        self.check_object(object)?;
        Ok(PhysicsHandle2D::Object {
            world: self.id,
            object,
        })
    }
}

macro_rules! object_conversion {
    ($handle:ty, $variant:ident) => {
        impl $handle {
            pub fn from_handle(world: &PhysicsWorld2D, handle: PhysicsHandle2D) -> Result<Self> {
                match world.resolve_handle(handle)? {
                    OwnedPhysicsObject::$variant(object) => Ok(object),
                    _ => anyhow::bail!("Expected a {} handle", stringify!($variant)),
                }
            }
        }
    };
}

object_conversion!(PhysicsBodyHandle, Body);
object_conversion!(PhysicsShapeHandle, Shape);
object_conversion!(PhysicsJointHandle, Joint);
object_conversion!(PhysicsChainHandle, Chain);

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn stale_foreign_and_borrowed_handles_do_not_destroy_objects() -> Result<()> {
        let mut pool = PhysicsHandlePool2D::default();
        let mut foreign = PhysicsHandlePool2D::default();
        let mut world = PhysicsWorld2D::new();
        let obj = world.object_handle(OwnedPhysicsObject::World)?;
        let h = pool.create_batch(2)?;
        assert_ne!(h[0], h[1]);
        assert_eq!(pool.destroy_batch(&[h[0], h[0], foreign.create()?, obj]), 1);
        assert!(!pool.contains(h[0]) && pool.contains(h[1]));
        let body = world.create_body(Default::default(), Default::default())?;
        let reference = world.object_handle(OwnedPhysicsObject::Body(body))?;
        assert_eq!(PhysicsBodyHandle::from_handle(&world, reference)?, body);
        assert!(PhysicsShapeHandle::from_handle(&world, reference).is_err());
        assert!(PhysicsWorld2D::new().resolve_handle(reference).is_err());
        world.destroy_body(body)?;
        assert!(world.resolve_handle(reference).is_err());
        assert!(pool.create_batch(100001).is_err());
        Ok(())
    }
}
