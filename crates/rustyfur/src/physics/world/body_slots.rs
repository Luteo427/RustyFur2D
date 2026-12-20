use super::*;
use allocator_api2::{alloc::Allocator, vec::Vec as AllocVec};

#[derive(Clone, Copy)]
pub(super) struct BodySlot(usize);

/// Physics body slots are independent of ECS entities used for world resources.
#[derive(Default)]
pub(super) struct BodySlots {
    slots: Vec<Option<PhysicsBodyHandle>>,
    vacant: Vec<usize>,
}

impl BodySlots {
    pub(super) fn reserve(&mut self, count: usize) -> Result<()> {
        self.slots.try_reserve(count)?;
        Ok(())
    }
    pub(super) fn insert(&mut self, body: PhysicsBodyHandle) -> BodySlot {
        if let Some(index) = self.vacant.pop() {
            self.slots[index] = Some(body);
            BodySlot(index)
        } else {
            let index = self.slots.len();
            self.slots.push(Some(body));
            BodySlot(index)
        }
    }

    pub(super) fn remove(&mut self, slot: BodySlot) {
        self.slots[slot.0] = None;
        self.vacant.push(slot.0);
    }
}

impl PhysicsWorld2D {
    /// Reinitialize solver state only when empty, keeping world settings,
    /// subscriptions and ECS generations so old handles cannot become valid again.
    pub fn reset_empty(&mut self) -> bool {
        if self.body_slots.slots.len() != self.body_slots.vacant.len() {
            return false;
        }
        let distance = self.contact_cache.distance;
        self.contact_cache = Default::default();
        self.contact_cache.distance = distance;
        self.body_slots = Default::default();
        self.peak_capacity = Default::default();
        self.joint_slots = Default::default();
        self.chains = Default::default();
        self.next_shape = 0;
        self.next_joint = 0;
        self.vacant_shape_indices.clear();
        self.ignored_joints.clear();
        self.fast_bounds.clear();
        self.collisions = Default::default();
        self.triggers = Default::default();
        self.fixture_contacts = Default::default();
        self.profile = Default::default();
        self.thresholds = Default::default();
        self.updates.clear();
        self.invalidate_transform_tweens();
        true
    }

    /// Apply a single batch to independently owned worlds in submission order.
    /// Stale, duplicate and protected entries leave the remaining entries eligible.
    pub fn destroy_body_batch<'a>(
        worlds: impl IntoIterator<Item = &'a mut PhysicsWorld2D>,
        bodies: &[PhysicsBodyHandle],
    ) -> usize {
        let mut worlds: std::collections::HashMap<_, _> =
            worlds.into_iter().map(|w| (w.id, w)).collect();
        bodies
            .iter()
            .filter(|&&b| {
                worlds
                    .get_mut(&b.world)
                    .is_some_and(|w| w.destroy_body(b).is_ok())
            })
            .count()
    }

    /// An independent snapshot in physics slot order, including disabled and sleeping bodies.
    pub fn bodies_in<A: Allocator>(&self, allocator: A) -> AllocVec<PhysicsBodyHandle, A> {
        let mut result = AllocVec::with_capacity_in(
            self.body_slots.slots.len() - self.body_slots.vacant.len(),
            allocator,
        );
        result.extend(self.body_slots.slots.iter().flatten().copied());
        result
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn reset_keeps_gravity_and_does_not_destroy_live_bodies() -> Result<()> {
        let mut world = PhysicsWorld2D::new();
        world.set_gravity(Vec2::new(4., 5.))?;
        let token = world.subscribe(|_, _| {});
        let old = world.create_default_body()?;
        assert!(!world.reset_empty());
        assert!(world.contains(old));
        world.destroy_body(old)?;
        assert!(world.reset_empty());
        assert!(world.unsubscribe(token));
        assert_eq!(world.gravity(), Vec2::new(4., 5.));
        let new = world.create_default_body()?;
        assert_ne!(old, new);
        assert!(!world.contains(old));
        Ok(())
    }

    #[test]
    fn destruction_continues_after_stale_and_duplicate_handles_across_worlds() -> Result<()> {
        let mut w = PhysicsWorld2D::new();
        let mut other = PhysicsWorld2D::new();
        let a = w.create_body(Default::default(), Default::default())?;
        let b = w.create_body(Default::default(), Default::default())?;
        let dead = w.create_body(Default::default(), Default::default())?;
        let c = other.create_body(Default::default(), Default::default())?;
        w.destroy_body(dead)?;
        assert_eq!(
            PhysicsWorld2D::destroy_body_batch([&mut w, &mut other], &[]),
            0
        );
        assert_eq!(
            PhysicsWorld2D::destroy_body_batch([&mut w, &mut other], &[b, dead, b, c, a]),
            3
        );
        assert!(!w.contains(a) && !w.contains(b) && !other.contains(c));
        Ok(())
    }

    #[test]
    fn body_enumeration_uses_physics_slots_and_caller_storage() -> Result<()> {
        let mut world = PhysicsWorld2D::new();
        let mut other = PhysicsWorld2D::new();
        let label = crate::memory::MemoryLabel::new("world bodies");
        assert!(world.bodies_in(&label).is_empty());
        assert_eq!(label.reserved_bytes(), 0);
        let new_body =
            |w: &mut PhysicsWorld2D| w.create_body(Default::default(), Default::default());
        let a = new_body(&mut world)?;
        let b = new_body(&mut world)?;
        let c = new_body(&mut world)?;
        let d = new_body(&mut world)?;
        let foreign = new_body(&mut other)?;
        world.set_body_enabled(b, false)?;
        sleep_body(&mut world.world, d.entity)?;
        let saved = world.bodies_in(&label);
        assert_eq!(saved.as_slice(), [a, b, c, d]);
        assert_eq!(other.bodies_in(&label).as_slice(), [foreign]);
        world.destroy_body(b)?;
        assert_eq!(world.bodies_in(&label).as_slice(), [a, c, d]);
        let e = new_body(&mut world)?;
        assert_eq!(world.bodies_in(&label).as_slice(), [a, e, c, d]);
        world.destroy_body(a)?;
        world.destroy_body(d)?;
        assert_eq!(world.bodies_in(&label).as_slice(), [e, c]);
        let g = new_body(&mut world)?;
        let h = new_body(&mut world)?;
        assert_eq!(world.bodies_in(&label).as_slice(), [h, e, c, g]);
        assert_eq!(saved.as_slice(), [a, b, c, d]);
        assert!(!world.contains(b));
        drop(saved);
        assert_eq!(label.reserved_bytes(), 0);
        Ok(())
    }
}
