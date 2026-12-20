use rustyfur::assets::{
    editable_texture::{CrunchFormat, EditablePixelFormat, EditableTexture2D},
    SpriteTexture,
};

// Unity 6000.5.11f1, EditorUtility.CompressTexture, normal quality.
// Linear source RGBA = (x/31, y/31, (x xor y)/31, (x+y)/62).
// The .rgba files concatenate the Direct3D 11 readbacks in mip order.
#[test]
fn publish_unity_archives_without_rebuilding_the_authored_mips() -> anyhow::Result<()> {
    use CrunchFormat::*;
    for (name, kind) in [
        ("dxt1", Dxt1),
        ("dxt5", Dxt5),
        ("etc1", EtcRgb4),
        ("etc2", Etc2Rgba8),
    ] {
        for (width, height, count) in [(32, 32, 6), (12, 20, 5)] {
            let file = format!(
                "{}/tests/crunch/{name}_{width}x{height}",
                env!("CARGO_MANIFEST_DIR")
            );
            let input = std::fs::read(format!("{file}.crn"))?;
            let pixels = std::fs::read(format!("{file}.rgba"))?;
            let mut t = EditableTexture2D::from_unity_crunch(&input)?;
            assert_eq!(t.format(), EditablePixelFormat::Crunch(kind));
            assert_eq!(t.mip_count(), count);
            assert_eq!(t.crunch_archive(), Some(input.as_slice()));
            let mut raw = Vec::new();
            for m in 0..count {
                let [w, h] = t.dimensions(m)?;
                let n = if matches!(kind, Dxt1 | EtcRgb4) {
                    8
                } else {
                    16
                };
                let view = t.pixel_data::<u8>(m)?;
                assert_eq!(view.len(), (w.div_ceil(4) * h.div_ceil(4) * n) as usize);
                raw.extend_from_slice(view);
            }
            let common = raw.len().min(input.len());
            assert_eq!(raw[..common], input[..common]);
            assert!(raw[common..].iter().all(|b| *b == 0));
            t.set_pixel_data(0, &raw, 0)?;
            let mut sprite = SpriteTexture::Missing;
            for discard in [false, true] {
                t.apply(&mut sprite, discard, discard)?;
                assert_eq!(t.is_readable(), !discard);
                assert_eq!(t.crunch_archive().is_none(), discard);
                assert_eq!(sprite.mip_levels().len(), count - 1);
                let mut expected = pixels.chunks_exact(4);
                for (i, image) in sprite
                    .image()
                    .into_iter()
                    .chain(sprite.mip_levels())
                    .enumerate()
                {
                    let [w, h] = t.dimensions(i)?;
                    assert_eq!([w, h], [(width >> i).max(1), (height >> i).max(1)]);
                    assert_eq!([image.width, image.height], [w, h]);
                    // Hardware BC interpolation differs from integer software
                    // decoding. ETC must match every channel exactly.
                    let tolerance = match kind {
                        Dxt1 | Dxt5 => [2, 2, 3, 5, 4, 1][i],
                        _ => 0,
                    };
                    for y in (0..h).rev() {
                        for x in 0..w {
                            let actual = image.get_pixel(x, y).unwrap();
                            let reference = expected.next().unwrap();
                            assert!(
                                actual
                                    .iter()
                                    .zip(reference)
                                    .all(|(&a, &b)| a.abs_diff(b) <= tolerance),
                                "{file} mip {i} ({x},{y}): {actual:?} vs {reference:?}"
                            );
                        }
                    }
                }
                assert_eq!(expected.len(), 0);
            }
            assert!(t.apply(&mut sprite, false, false).is_err());
            assert!(sprite.image().is_some());
        }
    }
    Ok(())
}

#[test]
fn corrupt_edit_preserves_published_sprite_and_can_be_repaired() -> anyhow::Result<()> {
    let source = include_bytes!("crunch/dxt1_32x32.crn");
    let mut t = EditableTexture2D::from_unity_crunch(source)?;
    let mut sprite = SpriteTexture::Missing;
    t.apply(&mut sprite, false, false)?;
    let before = sprite.image().unwrap().rgba.clone();
    t.pixel_data_mut::<u8>(0)?[0] = 0;
    assert!(t.apply(&mut sprite, false, true).is_err());
    assert!(t.is_readable());
    assert_eq!(sprite.image().unwrap().rgba, before);
    t.set_pixel_data(0, source, 0)?;
    t.apply(&mut sprite, true, true)?;
    assert_eq!(sprite.image().unwrap().rgba, before);
    assert!(t.pixel_data::<u8>(0).is_err());
    Ok(())
}

#[test]
fn corrupt_archive_is_rejected_before_publication() {
    let input = include_bytes!("crunch/dxt1_32x32.crn");
    for end in 0..input.len() {
        assert!(EditableTexture2D::from_unity_crunch(&input[..end]).is_err());
    }
    for i in [0, 2, 4, 7, 10, 12, 16, 17, 18, 70, 94, input.len() - 1] {
        let mut bad = *input;
        bad[i] ^= 1;
        assert!(EditableTexture2D::from_unity_crunch(&bad).is_err());
    }
}
