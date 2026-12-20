use super::PhysicsComposer2D;
use std::collections::BTreeMap;
use std::sync::atomic::{AtomicU64, Ordering};

/// Copyable identity; an erased composer is never confused with a later one.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub struct ComposerHandle2D(u64);

#[derive(Default)]
pub struct PhysicsComposers2D {
    live: BTreeMap<ComposerHandle2D, PhysicsComposer2D>,
}

impl PhysicsComposers2D {
    pub fn create(&mut self) -> ComposerHandle2D {
        static NEXT: AtomicU64 = AtomicU64::new(0);
        let id = NEXT
            .try_update(Ordering::Relaxed, Ordering::Relaxed, |v| v.checked_add(1))
            .expect("Physics composer identifiers exhausted");
        let handle = ComposerHandle2D(id);
        self.live.insert(handle, PhysicsComposer2D::default());
        handle
    }
    pub fn handles(&self) -> impl ExactSizeIterator<Item = ComposerHandle2D> + '_ {
        self.live.keys().copied()
    }
    pub fn get(&self, handle: ComposerHandle2D) -> Option<&PhysicsComposer2D> {
        self.live.get(&handle)
    }
    pub fn get_mut(&mut self, handle: ComposerHandle2D) -> Option<&mut PhysicsComposer2D> {
        self.live.get_mut(&handle)
    }
    pub fn destroy(&mut self, handle: ComposerHandle2D) -> bool {
        self.live.remove(&handle).is_some()
    }
    pub fn destroy_all(&mut self) {
        self.live.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::physics::{composition::ComposeOperation, geometry::PhysicsGeometry2D};
    use glam::Vec2;
    #[test]
    fn registry_preserves_layers_and_rejects_foreign_or_released_ids() -> anyhow::Result<()> {
        let mut registry = PhysicsComposers2D::default();
        let other = PhysicsComposers2D::default().create();
        let a = registry.create();
        let b = registry.create();
        registry.get_mut(a).unwrap().add_layer(
            ComposeOperation::Union,
            PhysicsGeometry2D::circle(Vec2::ZERO, 1.)?,
        );
        assert!(!registry.get(a).unwrap().polygons(12)?.is_empty());
        assert_eq!(registry.handles().collect::<Vec<_>>(), [a, b]);
        assert!(!registry.destroy(other));
        assert!(registry.destroy(a));
        assert!(!registry.destroy(a));
        registry.destroy_all();
        assert_eq!(registry.handles().len(), 0);
        assert_ne!(registry.create(), b);
        Ok(())
    }
}
