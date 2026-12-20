use super::*;
use std::time::Duration;
mod samples;
pub use samples::{WorldCounterSample2D, WorldProfileSample2D};

macro_rules! world_metrics {
    ($name:ident, $ty:ty, $($field:ident),+) => {
        #[derive(Default, Clone, Copy, PartialEq, Eq, Debug)]
        pub struct $name { $(pub $field: $ty),+ }
        impl $name {
            pub fn maximum(self, other:Self) -> Self {
                Self { $($field: self.$field.max(other.$field)),+ }
            }
        }
        impl std::ops::Add for $name {
            type Output = Self;
            fn add(self,other:Self) -> Self {
                Self { $($field: self.$field.saturating_add(other.$field)),+ }
            }
        }
    };
}
world_metrics!(
    WorldCounters2D,
    usize,
    bodies,
    shapes,
    joints,
    contacts,
    awake_contacts,
    recycled_contacts,
    triggers
);
world_metrics!(
    WorldProfile2D,
    Duration,
    step,
    prepare,
    solving,
    contacts,
    triggers,
    callbacks_and_updates
);

impl PhysicsWorld2D {
    pub fn last_profile(&self) -> WorldProfile2D {
        self.profile
    }
    pub fn counters(&self) -> WorldCounters2D {
        let shapes = self
            .world
            .query::<&crate::object_components::CompoundCollider2D>()
            .iter()
            .map(|(_, compound)| compound.fixtures.len())
            .sum();
        let (contacts, awake_contacts, triggers) = self.fixture_contact_counts();
        WorldCounters2D {
            bodies: self.world.query::<&Rigidbody2D>().iter().count(),
            shapes,
            joints: self.joints().len(),
            contacts,
            awake_contacts,
            recycled_contacts: self.contact_cache.count(),
            triggers,
        }
    }
}
