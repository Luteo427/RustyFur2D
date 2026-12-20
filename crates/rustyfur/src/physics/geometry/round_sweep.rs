//! The choice of diagonals in a nearly cocircular ring depends on the
//! precision of the in-circle predicate. Use the single-precision sweep
//! for cooked shapes. Other targets use the Rust sweep with exact predicates.
use glam::Vec2;

#[cfg(any(
    windows,
    target_os = "linux",
    target_os = "android",
    target_os = "macos",
    target_os = "ios"
))]
pub(super) fn partition(points: &[Vec2]) -> Option<Vec<Vec<Vec2>>> {
    use libtess2_sys as ffi;
    use std::{ptr, slice};
    if points.len() < 3 {
        return Some(vec![]);
    }
    if points.len() > 640
        || points
            .iter()
            .any(|p| !p.is_finite() || p.abs().max_element() > 4_194_304.)
    {
        return None;
    }
    struct Sweep(*mut ffi::TESStesselator);
    impl Drop for Sweep {
        fn drop(&mut self) {
            // SAFETY: the unique non-null handle is released once, after all
            // output coordinates have been copied to owned Rust buffers.
            unsafe { ffi::tessDeleteTess(self.0) }
        }
    }
    let coords: Vec<[f32; 2]> = points.iter().map(|p| p.to_array()).collect();
    // SAFETY: null selects the library allocator. The input is a bounded array
    // of consecutive float pairs. Both output slices use counts from this
    // successful sweep and never escape the lifetime of its owning handle.
    unsafe {
        let raw = ffi::tessNewTess(ptr::null_mut());
        if raw.is_null() {
            return None;
        }
        let sweep = Sweep(raw);
        ffi::tessSetOption(
            sweep.0,
            ffi::TessOption_TESS_CONSTRAINED_DELAUNAY_TRIANGULATION as i32,
            1,
        );
        ffi::tessAddContour(
            sweep.0,
            2,
            coords.as_ptr().cast(),
            std::mem::size_of::<[f32; 2]>() as i32,
            coords.len() as i32,
        );
        if ffi::tessTesselate(
            sweep.0,
            ffi::TessWindingRule_TESS_WINDING_ODD as i32,
            ffi::TessElementType_TESS_POLYGONS as i32,
            8,
            2,
            ptr::null(),
        ) == 0
        {
            return None;
        }
        let count = usize::try_from(ffi::tessGetElementCount(sweep.0)).ok()?;
        if count == 0 {
            return Some(vec![]);
        }
        let len = usize::try_from(ffi::tessGetVertexCount(sweep.0)).ok()?;
        let vertices = ffi::tessGetVertices(sweep.0);
        let faces = ffi::tessGetElements(sweep.0);
        if vertices.is_null() || faces.is_null() || count > 1280 || len > 1280 {
            return None;
        }
        let vertices = slice::from_raw_parts(vertices.cast::<[f32; 2]>(), len);
        let mut output = Vec::with_capacity(count);
        for face in slice::from_raw_parts(faces, count * 8).chunks_exact(8) {
            let mut ring = Vec::with_capacity(8);
            for &idx in face.iter().take_while(|&&idx| idx >= 0) {
                ring.push(Vec2::from_array(*vertices.get(idx as usize)?));
            }
            output.push(ring);
        }
        Some(output)
    }
}
#[cfg(not(any(
    windows,
    target_os = "linux",
    target_os = "android",
    target_os = "macos",
    target_os = "ios"
)))]
pub(super) fn partition(_: &[Vec2]) -> Option<Vec<Vec<Vec2>>> {
    None
}
