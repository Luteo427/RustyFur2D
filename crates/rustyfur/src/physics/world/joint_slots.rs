use super::*;
use allocator_api2::{alloc::Allocator, vec::Vec as AllocVec};
use std::collections::HashMap;

/// Reuse only the enumeration position. Stable handle IDs never alias a later joint.
#[derive(Default)]
pub(super) struct JointSlots {
    entries: Vec<Option<PhysicsJointHandle>>,
    indices: HashMap<u64, usize>,
    vacant: Vec<usize>,
}
impl JointSlots {
    pub(super) fn insert(&mut self, j: PhysicsJointHandle) {
        let index = self.vacant.pop().unwrap_or_else(|| {
            self.entries.push(None);
            self.entries.len() - 1
        });
        self.indices.insert(j.slot, index);
        self.entries[index] = Some(j);
    }
    pub(super) fn remove(&mut self, slot: u64) {
        if let Some(i) = self.indices.remove(&slot) {
            self.entries[i] = None;
            self.vacant.push(i);
        }
    }
    pub(super) fn release_broken(&mut self, world: &World) {
        if self.indices.is_empty() {
            return;
        }
        for (_, reactions) in world.query::<&crate::motion::JointReactions2D>().iter() {
            for slot in reactions
                .0
                .iter()
                .filter(|r| r.broke)
                .filter_map(|r| r.managed_slot)
            {
                self.remove(slot);
            }
        }
    }
}
impl PhysicsWorld2D {
    pub fn joints_in<A: Allocator>(&self, allocator: A) -> AllocVec<PhysicsJointHandle, A> {
        let mut out = AllocVec::with_capacity_in(self.joint_slots.indices.len(), allocator);
        out.extend(self.joint_slots.entries.iter().flatten().copied());
        out
    }
    pub fn joints(&self) -> Vec<PhysicsJointHandle> {
        self.joint_slots.entries.iter().flatten().copied().collect()
    }
    /// Unlike the strict single-world destroy_joints API, skip stale and protected handles.
    pub fn destroy_joint_batch<'a>(
        worlds: impl IntoIterator<Item = &'a mut Self>,
        handles: &[PhysicsJointHandle],
    ) -> usize {
        let mut worlds: HashMap<_, _> = worlds.into_iter().map(|w| (w.id, w)).collect();
        handles
            .iter()
            .filter(|&&h| {
                worlds
                    .get_mut(&h.body.world)
                    .is_some_and(|w| w.destroy_joint(h).is_ok())
            })
            .count()
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::motion::JointKind;
    fn add(world: &mut PhysicsWorld2D, a: PhysicsBodyHandle) -> Result<PhysicsJointHandle> {
        let b = world.create_default_body()?;
        world.create_joint(a, Some(b), JointKind::Distance, Default::default())
    }
    #[test]
    fn native_slot_reuse_and_cross_world_deletion() -> Result<()> {
        let mut w = PhysicsWorld2D::new();
        let mut other = PhysicsWorld2D::new();
        let a = w.create_default_body()?;
        let b = other.create_default_body()?;
        let foreign = add(&mut other, b)?;
        let j1 = add(&mut w, a)?;
        let j2 = add(&mut w, a)?;
        let j3 = add(&mut w, a)?;
        let j4 = add(&mut w, a)?;
        let label = crate::memory::MemoryLabel::new("joints");
        let original = w.joints_in(&label);
        assert_eq!(
            PhysicsWorld2D::destroy_joint_batch([&mut w, &mut other], &[j2, j2, foreign]),
            2
        );
        assert!(other.joints().is_empty());
        let j5 = add(&mut w, a)?;
        assert_eq!(w.joints(), [j1, j5, j3, j4]);
        assert_eq!(
            PhysicsWorld2D::destroy_joint_batch([&mut w], &[j1, j2, j4]),
            2
        );
        let j6 = add(&mut w, a)?;
        let j7 = add(&mut w, a)?;
        assert_eq!(w.joints(), [j7, j5, j3, j6]);
        assert_eq!(&original[..], &[j1, j2, j3, j4]);
        drop(original);
        assert_eq!(label.reserved_bytes(), 0);
        let owner: std::sync::Arc<OwnerObject> = std::sync::Arc::new("joint owner");
        w.assign_owner(OwnedPhysicsObject::Joint(j5), Some(&owner));
        assert_eq!(PhysicsWorld2D::destroy_joint_batch([&mut w], &[j5, j3]), 1);
        assert_eq!(w.joints(), [j7, j5, j6]);
        w.destroy_body(a)?;
        assert!(w.joints().is_empty());
        Ok(())
    }
}
