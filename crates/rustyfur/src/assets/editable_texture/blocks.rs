use glam::Vec4;

/// Block-compressed formats supported by editable textures.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BlockFormat {
    Dxt1,
    Dxt5,
    Bc4,
    Bc5,
    Bc6h,
    Bc7,
    EtcRgb4,
    Etc2Rgb,
    Etc2Rgba1,
    Etc2Rgba8,
    EacR,
    EacRg,
    EacRSigned,
    EacRgSigned,
    Astc4x4,
    Astc5x5,
    Astc6x6,
    Astc8x8,
    Astc10x10,
    Astc12x12,
    AstcHdr4x4,
    AstcHdr5x5,
    AstcHdr6x6,
    AstcHdr8x8,
    AstcHdr10x10,
    AstcHdr12x12,
}
pub(super) enum DecodedBlock {
    Float([Vec4; 16]),
    FloatAstc([[f32; 4]; 144]),
    Rgba8([[u8; 4]; 144]),
}
impl DecodedBlock {
    pub(super) fn color(&self, index: usize) -> Vec4 {
        match self {
            Self::Float(colors) => colors[index],
            Self::FloatAstc(colors) => Vec4::from_array(colors[index]),
            Self::Rgba8(colors) => Vec4::from_array(colors[index].map(|v| v as f32 / 255.)),
        }
    }
}

impl BlockFormat {
    pub(super) fn signed_eac(self) -> bool {
        matches!(self, Self::EacRSigned | Self::EacRgSigned)
    }

    pub(super) fn is_astc_hdr(self) -> bool {
        matches!(self, Self::AstcHdr4x4 | Self::AstcHdr5x5 | Self::AstcHdr6x6 | Self::AstcHdr8x8 | Self::AstcHdr10x10 | Self::AstcHdr12x12)
    }

    fn astc_footprint(self) -> Option<astc_decode::Footprint> {
        use astc_decode::Footprint;
        Some(match self {
            Self::Astc4x4 | Self::AstcHdr4x4 => Footprint::ASTC_4X4,
            Self::Astc5x5 | Self::AstcHdr5x5 => Footprint::ASTC_5X5,
            Self::Astc6x6 | Self::AstcHdr6x6 => Footprint::ASTC_6X6,
            Self::Astc8x8 | Self::AstcHdr8x8 => Footprint::ASTC_8X8,
            Self::Astc10x10 | Self::AstcHdr10x10 => Footprint::ASTC_10X10,
            Self::Astc12x12 | Self::AstcHdr12x12 => Footprint::ASTC_12X12,
            _ => return None,
        })
    }

    pub fn block_side(self) -> u32 {
        self.astc_footprint().map_or(4, |f| f.block_width())
    }

    pub fn bytes_per_block(self) -> usize {
        match self {
            Self::Dxt1
            | Self::Bc4
            | Self::EtcRgb4
            | Self::Etc2Rgb
            | Self::Etc2Rgba1
            | Self::EacR
            | Self::EacRSigned => 8,
            _ => 16,
        }
    }
    pub(super) fn decode(self, raw: &[u8]) -> DecodedBlock {
        if let Some(footprint) = self.astc_footprint() {
            let mut pixels = [[0; 4]; 144];
            let side = footprint.block_width();
            #[cfg(any(target_arch = "x86_64", target_arch = "aarch64"))]
            {
                let hdr = self.is_astc_hdr();
                let mut rgba = [[0.; 4]; 144];
                let profile = if hdr { ctt_astcenc::Profile::Hdr } else { ctt_astcenc::Profile::Ldr };
                if astc::decode(raw, side, profile, &mut rgba).is_ok() {
                    if hdr {
                        return DecodedBlock::FloatAstc(rgba);
                    }
                    for (dst, color) in pixels.iter_mut().zip(rgba) {
                        *dst = if color[0].is_nan() { [255; 4] }
                            else { color.map(|v| (v.clamp(0., 1.) * 255.).round() as u8) };
                    }
                    return DecodedBlock::Rgba8(pixels);
                }
                if hdr {
                    return DecodedBlock::FloatAstc([[f32::NAN; 4]; 144]);
                }
            }
            astc_decode::astc_decode_block(
                raw.try_into().expect("ASTC block is 16 bytes"),
                footprint,
                |x, y, rgba| {
                    pixels[(y * side + x) as usize] = rgba;
                },
            );
            return DecodedBlock::Rgba8(pixels);
        }
        let mut colors = [Vec4::W; 16];
        if matches!(self, Self::EacR | Self::EacRg | Self::EacRSigned | Self::EacRgSigned) {
            for (channel, block) in raw.chunks_exact(8).enumerate() {
                decode_eac_channel(block, channel, self.signed_eac(), &mut colors);
            }
            return DecodedBlock::Float(colors);
        }
        let mobile: Option<fn(&[u8], &mut [u32])> = match self {
            Self::EtcRgb4 => Some(texture2ddecoder::decode_etc1_block),
            Self::Etc2Rgb => Some(texture2ddecoder::decode_etc2_rgb_block),
            Self::Etc2Rgba1 => Some(texture2ddecoder::decode_etc2_rgba1_block),
            Self::Etc2Rgba8 => Some(texture2ddecoder::decode_etc2_rgba8_block),
            _ => None,
        };
        if let Some(decode) = mobile {
            let mut output = [0; 16];
            decode(raw, &mut output);
            return DecodedBlock::Float(output.map(|pixel| {
                let [b, g, r, a] = pixel.to_le_bytes();
                if self == Self::Etc2Rgba1 && a == 0 {
                    return Vec4::ZERO;
                }
                Vec4::from_array([r, g, b, a].map(|v| v as f32 / 255.))
            }));
        }
        match self {
            Self::Dxt1 | Self::Dxt5 => {
                let mut alpha = [0; 16];
                if self == Self::Dxt5 {
                    bcdec_rs::bc4(raw, &mut alpha, 4, false);
                }
                let block = &raw[raw.len() - 8..];
                let a = u16::from_le_bytes([block[0], block[1]]);
                let b = u16::from_le_bytes([block[2], block[3]]);
                let table = dxt_palette(a, b);
                for (i, dst) in colors.iter_mut().enumerate() {
                    let index = (block[4 + i / 4] >> (2 * (i % 4))) & 3;
                    *dst = table[index as usize];
                    if self == Self::Dxt5 {
                        dst.w = alpha[i] as f32 / 255.;
                    }
                }
            }
            Self::Bc6h => {
                let mut rgb = [0.; 48];
                bcdec_rs::bc6h_float(raw, &mut rgb, 12, false);
                for (color, p) in colors.iter_mut().zip(rgb.chunks_exact(3)) {
                    *color = Vec4::new(p[0], p[1], p[2], 1.);
                }
            }
            _ => {
                let mut output = [0; 64];
                let channels = match self {
                    Self::Bc4 => {
                        bcdec_rs::bc4(raw, &mut output, 4, false);
                        1
                    }
                    Self::Bc5 => {
                        bcdec_rs::bc5(raw, &mut output, 8, false);
                        2
                    }
                    Self::Bc7 => {
                        bcdec_rs::bc7(raw, &mut output, 16);
                        4
                    }
                    _ => unreachable!(),
                };
                for (color, p) in colors.iter_mut().zip(output.chunks_exact(channels)) {
                    for (i, &v) in p.iter().enumerate() {
                        color[i] = v as f32 / 255.;
                    }
                }
            }
        }
        DecodedBlock::Float(colors)
    }
}

#[cfg(any(target_arch = "x86_64", target_arch = "aarch64"))]
mod astc;

// CPU color conversion expands the RGB565 endpoints before interpolating
// whole bytes. The alpha block of DXT5 overrides the palette alpha.
fn dxt_palette(a: u16, b: u16) -> [Vec4; 4] {
    fn expand(v: u16) -> [u16; 3] {
        let [r, g, b] = [v >> 11, (v >> 5) & 63, v & 31];
        [(r << 3) | (r >> 2), (g << 2) | (g >> 4), (b << 3) | (b >> 2)]
    }
    let left = expand(a);
    let right = expand(b);
    let mix = |l: u16, r: u16| {
        let mut color = Vec4::W;
        for i in 0..3 {
            color[i] = ((l * left[i] + r * right[i]) / (l + r)) as f32 / 255.;
        }
        color
    };
    if a > b {
        [mix(1, 0), mix(0, 1), mix(2, 1), mix(1, 2)]
    } else {
        [mix(1, 0), mix(0, 1), mix(1, 1), Vec4::ZERO]
    }
}

// EAC stores its 48 selector bits in big-endian order, down each column.
fn decode_eac_channel(block: &[u8], channel: usize, signed: bool, out: &mut [Vec4; 16]) {
    const POSITIVE: [[i32; 4]; 16] = [
        [2, 5, 8, 14], [2, 6, 9, 12], [1, 4, 7, 12], [1, 3, 5, 12],
        [2, 5, 7, 11], [2, 6, 8, 10], [3, 6, 7, 10], [2, 4, 7, 10],
        [1, 5, 7, 9], [1, 4, 7, 9], [1, 3, 7, 9], [1, 4, 6, 9],
        [2, 3, 6, 9], [0, 1, 2, 9], [3, 5, 7, 8], [2, 4, 6, 8],
    ];
    let bits = u64::from_be_bytes(block.try_into().unwrap());
    let table = POSITIVE[(block[1] & 15) as usize];
    // The unsigned CPU path preserves the base byte for a zero multiplier.
    // Signed EAC is only decoded here for rendering and uses 11-bit units.
    let multiplier = (i32::from(block[1] >> 4) * 8).max(i32::from(signed));
    let base = if signed {
        i32::from((block[0] as i8).max(-127)) * 8
    } else {
        i32::from(block[0]) * 8 + 4
    };
    for (i, dst) in out.iter_mut().enumerate() {
        let column_index = (i % 4) * 4 + i / 4;
        let selector = ((bits >> (45 - 3 * column_index)) & 7) as usize;
        let p = table[selector & 3];
        let value = base + multiplier * if selector < 4 { -p - 1 } else { p };
        dst[channel] = if signed {
            value.clamp(-1023, 1023) as f32 / 1023.
        } else {
            (value.clamp(0, 2047) >> 3) as f32 / 255.
        };
    }
}
