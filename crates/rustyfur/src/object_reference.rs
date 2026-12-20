use serde::{Deserialize, Serialize};
use std::{collections::hash_map::RandomState, hash::BuildHasher};
use std::sync::{
    OnceLock,
    atomic::{AtomicI64, Ordering},
};

/// Session-local reference written in the JSON form {"instanceID": number}.
/// A default reference is null. Resolve against the world or catalog that owns the object.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct JsonObjectRef {
    #[serde(rename = "instanceID", default)]
    id: i64,
}

impl JsonObjectRef {
    pub(crate) fn allocate() -> Self {
        static NEXT: OnceLock<AtomicI64> = OnceLock::new();
        let next = NEXT.get_or_init(|| {
            let seed = RandomState::new().hash_one(0u8) as i64;
            AtomicI64::new((seed & (i64::MAX >> 1)) + 1)
        });
        let id = next
            .try_update(Ordering::Relaxed, Ordering::Relaxed, |id| id.checked_add(1))
            .expect("exhausted session object IDs");
        Self { id }
    }

    pub fn is_null(self) -> bool {
        self.id == 0
    }
}
