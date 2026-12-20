//! Named allocation domains for engine APIs that return caller-owned buffers.
use allocator_api2::alloc::{AllocError, Allocator, Global, Layout};
use std::ptr::NonNull;
use std::sync::{
    atomic::{AtomicUsize, Ordering},
    Arc,
};

struct Account {
    name: String,
    bytes: AtomicUsize,
}
/// Clones share a label. The byte count includes live reservations made by every clone.
#[derive(Clone)]
pub struct MemoryLabel(Arc<Account>);
impl MemoryLabel {
    pub fn new(name: impl Into<String>) -> Self {
        Self(Arc::new(Account {
            name: name.into(),
            bytes: AtomicUsize::new(0),
        }))
    }
    pub fn name(&self) -> &str {
        &self.0.name
    }
    pub fn reserved_bytes(&self) -> usize {
        self.0.bytes.load(Ordering::Relaxed)
    }
}
// SAFETY: all clones forward pointers to the same global allocator. Reporting exactly the
// requested usable length keeps deallocation and resizing layout sizes equal to the reservation.
unsafe impl Allocator for MemoryLabel {
    fn allocate(&self, layout: Layout) -> Result<NonNull<[u8]>, AllocError> {
        let bytes = Global.allocate(layout)?;
        self.0.bytes.fetch_add(layout.size(), Ordering::Relaxed);
        Ok(NonNull::slice_from_raw_parts(
            bytes.cast::<u8>(),
            layout.size(),
        ))
    }
    unsafe fn deallocate(&self, ptr: NonNull<u8>, layout: Layout) {
        unsafe {
            Global.deallocate(ptr, layout);
        }
        self.0.bytes.fetch_sub(layout.size(), Ordering::Relaxed);
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn labelled_tile_arrays_track_reservations_across_growth_and_drop() -> anyhow::Result<()> {
        let label = MemoryLabel::new("Tile queries");
        let mut tiles = crate::tiles::region::tile_array_in(3, label.clone())?;
        let size = std::mem::size_of::<Option<crate::tiles::Tile2D>>();
        assert_eq!(label.reserved_bytes(), tiles.capacity() * size);
        tiles.try_reserve(50)?;
        assert_eq!(label.reserved_bytes(), tiles.capacity() * size);
        drop(tiles);
        assert_eq!(label.reserved_bytes(), 0);
        Ok(())
    }
}
