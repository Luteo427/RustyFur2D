use super::*;
use allocator_api2::{alloc::Allocator, vec::Vec as AllocVec};
use scenes::PhysicsSceneHandle2D;
use std::sync::{Mutex, MutexGuard, OnceLock};

/// Owns only the public IDs. Neither the inventory nor a snapshot extends any
/// world's lifetime, and moving a world does not invalidate its registration.
#[derive(Default)]
struct Inventory {
    slots: Vec<Option<u64>>,
    defaults: Vec<u64>,
}
fn inventory() -> MutexGuard<'static, Inventory> {
    static WORLDS: OnceLock<Mutex<Inventory>> = OnceLock::new();
    WORLDS
        .get_or_init(Default::default)
        .lock()
        .unwrap_or_else(|e| e.into_inner())
}
pub(super) struct Registration {
    id: u64,
    slot: Option<usize>,
}
impl Registration {
    pub(super) fn new(id: u64, protected: bool) -> Self {
        let mut worlds = inventory();
        if protected {
            worlds.defaults.push(id);
            return Self { id, slot: None };
        }
        let slot = worlds
            .slots
            .iter()
            .position(Option::is_none)
            .unwrap_or_else(|| {
                worlds.slots.push(None);
                worlds.slots.len() - 1
            });
        worlds.slots[slot] = Some(id);
        Self {
            id,
            slot: Some(slot),
        }
    }
}
impl Drop for Registration {
    fn drop(&mut self) {
        let mut worlds = inventory();
        if let Some(slot) = self.slot {
            worlds.slots[slot] = None;
        } else {
            worlds.defaults.retain(|&id| id != self.id);
        }
    }
}
impl PhysicsWorld2D {
    pub fn scene_handle(&self) -> PhysicsSceneHandle2D {
        PhysicsSceneHandle2D(self.id)
    }
    /// Independent and scene-managed worlds in slot order, then protected defaults.
    pub fn get_worlds_in<A: Allocator>(allocator: A) -> AllocVec<PhysicsSceneHandle2D, A> {
        let ids: Vec<_> = {
            let worlds = inventory();
            worlds
                .slots
                .iter()
                .flatten()
                .chain(&worlds.defaults)
                .copied()
                .map(PhysicsSceneHandle2D)
                .collect()
        };
        let mut output = AllocVec::with_capacity_in(ids.len(), allocator);
        output.extend(ids);
        output
    }
}
impl PhysicsSceneHandle2D {
    pub fn is_live(self) -> bool {
        let worlds = inventory();
        worlds.slots.contains(&Some(self.0)) || worlds.defaults.contains(&self.0)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn allocation_and_registry_lifetimes_include_independent_worlds() {
        let label = crate::memory::MemoryLabel::new("worlds");
        let registry = scenes::PhysicsScenes2D::default();
        let default = registry.default_scene();
        let a = PhysicsWorld2D::new();
        let b = PhysicsWorld2D::new();
        let c = PhysicsWorld2D::new();
        let d = PhysicsWorld2D::new();
        let old = b.scene_handle();
        let initial = PhysicsWorld2D::get_worlds_in(&label);
        drop(b);
        assert!(!old.is_live());
        assert!(initial.contains(&old));
        drop(initial);
        assert_eq!(label.reserved_bytes(), 0);
        let e = PhysicsWorld2D::new();
        assert_ne!(e.scene_handle(), old);
        assert!(e.scene_handle().is_live());
        let handles = [
            a.scene_handle(),
            e.scene_handle(),
            c.scene_handle(),
            d.scene_handle(),
            default,
        ];
        let snapshot = PhysicsWorld2D::get_worlds_in(&label);
        let selected: Vec<_> = snapshot
            .iter()
            .filter(|v| handles.contains(*v))
            .copied()
            .collect();
        assert_eq!(selected.last(), Some(&default));
        assert_eq!(selected.len(), 5);
        // Other concurrent tests may claim vacated slots in the process-wide registry.
        if std::env::args().any(|a| a == "--test-threads=1") {
            assert_eq!(selected, handles);
        }
        drop(registry);
        assert!(!default.is_live());
    }
}
