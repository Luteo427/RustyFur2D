use rustyfur::assets::editable_texture::{
    BlockFormat, CrunchFormat, EditablePixelFormat, EditableTexture2D,
};

fn format(name: &str) -> EditablePixelFormat {
    use EditablePixelFormat::*;
    match name {
        "Alpha8" => Alpha8,
        "ARGB4444" => Argb4444,
        "RGB24" => Rgb24,
        "RGBA32" => Rgba32,
        "ARGB32" => Argb32,
        "RGB565" => Rgb565,
        "R16" => R16,
        "DXT1" => Block(BlockFormat::Dxt1),
        "DXT5" => Block(BlockFormat::Dxt5),
        "RGBA4444" => Rgba4444,
        "BGRA32" => Bgra32,
        "RHalf" => RHalf,
        "RGHalf" => RgHalf,
        "RGBAHalf" => RgbaHalf,
        "RFloat" => RFloat,
        "RGFloat" => RgFloat,
        "RGBAFloat" => RgbaFloat,
        "YUY2" => Yuy2,
        "RGB9e5Float" => Rgb9e5Float,
        "BC6H" => Block(BlockFormat::Bc6h),
        "BC7" => Block(BlockFormat::Bc7),
        "BC4" => Block(BlockFormat::Bc4),
        "BC5" => Block(BlockFormat::Bc5),
        "DXT1Crunched" => Crunch(CrunchFormat::Dxt1),
        "DXT5Crunched" => Crunch(CrunchFormat::Dxt5),
        "ETC_RGB4" => Block(BlockFormat::EtcRgb4),
        "EAC_R" => Block(BlockFormat::EacR),
        "EAC_R_SIGNED" => Block(BlockFormat::EacRSigned),
        "EAC_RG" => Block(BlockFormat::EacRg),
        "EAC_RG_SIGNED" => Block(BlockFormat::EacRgSigned),
        "ETC2_RGB" => Block(BlockFormat::Etc2Rgb),
        "ETC2_RGBA1" => Block(BlockFormat::Etc2Rgba1),
        "ETC2_RGBA8" => Block(BlockFormat::Etc2Rgba8),
        "ASTC_4x4" => Block(BlockFormat::Astc4x4),
        "ASTC_5x5" => Block(BlockFormat::Astc5x5),
        "ASTC_6x6" => Block(BlockFormat::Astc6x6),
        "ASTC_8x8" => Block(BlockFormat::Astc8x8),
        "ASTC_10x10" => Block(BlockFormat::Astc10x10),
        "ASTC_12x12" => Block(BlockFormat::Astc12x12),
        "RG16" => Rg16,
        "R8" => R8,
        "ETC_RGB4Crunched" => Crunch(CrunchFormat::EtcRgb4),
        "ETC2_RGBA8Crunched" => Crunch(CrunchFormat::Etc2Rgba8),
        "ASTC_HDR_4x4" => Block(BlockFormat::AstcHdr4x4),
        "ASTC_HDR_5x5" => Block(BlockFormat::AstcHdr5x5),
        "ASTC_HDR_6x6" => Block(BlockFormat::AstcHdr6x6),
        "ASTC_HDR_8x8" => Block(BlockFormat::AstcHdr8x8),
        "ASTC_HDR_10x10" => Block(BlockFormat::AstcHdr10x10),
        "ASTC_HDR_12x12" => Block(BlockFormat::AstcHdr12x12),
        "RG32" => Rg32,
        "RGB48" => Rgb48,
        "RGBA64" => Rgba64,
        "R8_SIGNED" => R8Signed,
        "RG16_SIGNED" => Rg16Signed,
        "RGB24_SIGNED" => Rgb24Signed,
        "RGBA32_SIGNED" => Rgba32Signed,
        "R16_SIGNED" => R16Signed,
        "RG32_SIGNED" => Rg32Signed,
        "RGB48_SIGNED" => Rgb48Signed,
        "RGBA64_SIGNED" => Rgba64Signed,
        _ => panic!("Unknown format {name}"),
    }
}

// Unity 6000.5.11f1, Windows x64. Each mip records the number of byte,
// uint and Vector3 elements, success of exact and short copies, and FNV-1a
// of the final byte buffer. A negative length denotes a rejected read.
#[test]
fn raw_mips_match_native_sizes_offsets_and_failed_copy_contents() -> anyhow::Result<()> {
    let rows = include_str!("unity_pixel_mips.txt");
    assert_eq!(rows.lines().count(), 60);
    for row in rows.lines() {
        let mut fields = row.split_whitespace();
        let name = fields.next().unwrap();
        let mut texture = EditableTexture2D::new(120, 120, format(name), true)?;
        assert_eq!(fields.clone().count(), texture.mip_count());
        for (mip, entry) in fields.enumerate() {
            let expected: Vec<i64> = entry.split(',').map(|v| v.parse().unwrap()).collect();
            let bytes = texture.pixel_data::<u8>(mip).map_or(-1, |b| b.len() as i64);
            let ints = texture
                .pixel_data::<u32>(mip)
                .map_or(-1, |b| b.len() as i64);
            let vectors = texture
                .pixel_data::<[f32; 3]>(mip)
                .map_or(-1, |b| b.len() as i64);
            let input: Vec<u8> = (0..bytes.max(0) as usize + 3)
                .map(|i| (i * 11 + 51 + mip) as u8)
                .collect();
            let exact = texture.set_pixel_data(mip, &input, 3).is_ok();
            let short = texture.set_pixel_data(mip, &input, 4).is_ok();
            let hash = texture.pixel_data::<u8>(mip).map_or(0, |b| {
                b.iter()
                    .fold(2166136261u32, |h, &v| (h ^ v as u32).wrapping_mul(16777619))
            });
            assert_eq!(
                expected,
                [
                    bytes,
                    ints,
                    vectors,
                    exact as i64,
                    short as i64,
                    hash as i64
                ],
                "{name} mip {mip}"
            );
        }
    }
    Ok(())
}

// Unity's CPU color conversions are distinct from raw mip access.
// For each level: full write, rectangle write, full read, rectangle read,
// single write. A successful single write can leave the texel unchanged.
#[test]
fn native_color_operation_availability() -> anyhow::Result<()> {
    use glam::{IVec2, Vec4};
    let rows = include_str!("unity_pixel_colors.txt");
    assert_eq!(rows.lines().count(), 60);
    for row in rows.lines() {
        let mut fields = row.split_whitespace();
        let name = fields.next().unwrap();
        let mut texture = EditableTexture2D::new(120, 120, format(name), true)?;
        assert_eq!(fields.clone().count(), texture.mip_count());
        for (mip, expected) in fields.enumerate() {
            let side = 120 >> mip;
            let data = vec![Vec4::new(0.25, 0.75, 0.5, 1.); side * side];
            let success = [
                texture.set_all_pixels(mip, &data).is_ok(),
                texture.set_pixels(mip, [0; 2], [1; 2], &data).is_ok(),
                texture.all_pixels(mip).is_ok(),
                texture.pixels(mip, [0; 2], [1; 2]).is_ok(),
                texture.set_pixel(mip, IVec2::ZERO, Vec4::X).is_ok(),
            ];
            let result: String = success
                .into_iter()
                .map(|b| if b { '1' } else { '0' })
                .collect();
            assert_eq!(result, expected, "{name} mip {mip}");
        }
    }
    Ok(())
}

#[test]
fn native_colors_and_raw_writes() -> anyhow::Result<()> {
    use glam::{IVec2, Vec4};
    fn hash(b: &[u8]) -> String {
        b.iter()
            .fold(2166136261u32, |h, &v| (h ^ v as u32).wrapping_mul(16777619))
            .to_string()
    }
    fn colors(c: anyhow::Result<Vec<Vec4>>) -> String {
        c.map_or_else(
            |_| "-".into(),
            |pixels| {
                hash(
                    &pixels
                        .into_iter()
                        .flat_map(|p| {
                            p.to_array()
                                .map(|x| (x.clamp(0., 1.) * 255.).round_ties_even() as u8)
                        })
                        .collect::<Vec<_>>(),
                )
            },
        )
    }
    let mut failures = Vec::new();
    let rows = include_str!("unity_pixel_tint.txt");
    assert_eq!(rows.lines().count(), 56);
    for row in rows.lines() {
        let mut fields = row.split_whitespace();
        let name = fields.next().unwrap();
        let mut t = EditableTexture2D::new(120, 120, format(name), true)?;
        let m = 4;
        for (i, b) in t.pixel_data_mut::<u8>(m)?.iter_mut().enumerate() {
            *b = (i * 11 + 51) as u8;
        }
        let mut actual = vec![colors(t.all_pixels(m)), colors(t.pixels(m, [2, 1], [5, 4]))];
        t.set_pixel(m, IVec2::ZERO, Vec4::new(-0.5, 0.5, 1.5, 0.25))?;
        actual.push(hash(t.pixel_data::<u8>(m)?));
        let src: Vec<_> = (0..49)
            .map(|i| {
                Vec4::new(
                    (i % 5) as f32 * 0.25,
                    (i % 9) as f32 * 0.125,
                    (i % 3) as f32 * 0.5,
                    0.75,
                )
            })
            .collect();
        for (p, s) in [([0, 0], [7, 7]), ([2, 1], [5, 4])] {
            actual.push(if t.set_pixels(m, p, s, &src).is_ok() {
                hash(t.pixel_data::<u8>(m)?)
            } else {
                "-".into()
            });
        }
        assert_eq!(fields.clone().count(), actual.len());
        for (i, (a, b)) in actual.iter().zip(fields).enumerate() {
            if a != b {
                failures.push((name, i));
            }
        }
    }
    assert!(failures.is_empty(), "{failures:?}");
    Ok(())
}

// Unity 6000.5.11f1, mip 2, square base of side 4*n. Each hash covers
// RGBA bytes from a full read, full rectangle, cropped rectangle, or individual samples.
#[test]
fn native_block_edges() -> anyhow::Result<()> {
    use glam::{IVec2, Vec4};
    fn hash(colors: Vec<Vec4>) -> String {
        colors
            .into_iter()
            .flat_map(|p| {
                p.to_array()
                    .map(|x| (x.clamp(0., 1.) * 255.).round_ties_even() as u8)
            })
            .fold(2166136261u32, |h, v| (h ^ v as u32).wrapping_mul(16777619))
            .to_string()
    }
    let rows = include_str!("unity_pixel_edges.txt");
    assert_eq!(rows.lines().count(), 120);
    let mut failures = Vec::new();
    for row in rows.lines() {
        let mut fields = row.split_whitespace();
        let name = fields.next().unwrap();
        let n: u32 = fields.next().unwrap().parse()?;
        let mut t = EditableTexture2D::new(4 * n, 4 * n, format(name), true)?;
        for (i, b) in t.pixel_data_mut::<u8>(2)?.iter_mut().enumerate() {
            *b = (i * 11 + 51) as u8;
        }
        let mut single = Vec::new();
        for y in 0..n as i32 {
            for x in 0..n as i32 {
                single.push(t.get_pixel(2, IVec2::new(x, y))?);
            }
        }
        let actual = [
            hash(t.all_pixels(2)?),
            hash(t.pixels(2, [0; 2], [n, n])?),
            hash(t.pixels(2, [0; 2], [n - 1, n])?),
            hash(single),
        ];
        assert_eq!(fields.clone().count(), actual.len());
        for (op, (v, expected)) in actual.iter().zip(fields).enumerate() {
            if v != expected {
                failures.push((name, n, op));
            }
        }
    }
    assert!(failures.is_empty(), "{failures:?}");
    Ok(())
}
