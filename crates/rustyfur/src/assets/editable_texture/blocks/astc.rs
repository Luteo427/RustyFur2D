use ctt_astcenc::{bindings, config_init, Context, Error, Flags, Preset, Profile, Swizzle};
use std::cell::RefCell;

thread_local! {
    // The decoder's partition tables depend on the footprint and are reusable across images.
    static CONTEXTS: RefCell<Vec<((u32, Profile), Context)>> = const { RefCell::new(Vec::new()) };
}

pub(super) fn decode(raw: &[u8], side: u32, profile: Profile, rgba: &mut [[f32; 4]; 144]) -> Result<(), Error> {
    CONTEXTS.with_borrow_mut(|contexts| {
        let index = match contexts.iter().position(|(stored, _)| *stored == (side, profile)) {
            Some(i) => i,
            None => {
                let config = config_init(
                    profile,
                    side,
                    side,
                    1,
                    Preset::Fastest,
                    Flags::DECOMPRESS_ONLY,
                )?;
                contexts.push(((side, profile), Context::new(&config)?));
                contexts.len() - 1
            }
        };
        let mut slice = rgba.as_mut_ptr().cast();
        // A single 2D slice: its storage and pointer table both live through the decoder call.
        let mut image = bindings::astcenc_image {
            dim_x: side,
            dim_y: side,
            dim_z: 1,
            data_type: bindings::astcenc_type_ASTCENC_TYPE_F32,
            data: &mut slice,
        };
        contexts[index]
            .1
            .decompress(raw, &mut image, Swizzle::IDENTITY)?;
        Ok(())
    })
}
