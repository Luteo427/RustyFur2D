//! Layout and conversion of uncompressed editable texels.
use glam::Vec4;
use half::f16;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum EditablePixelFormat {
    Block(super::BlockFormat),
    /// Unity's CPU buffer on Windows uses four raw bytes per texel.
    Yuy2,
    /// Raw mip views become available after loading an archive.
    Crunch(CrunchFormat),
    Alpha8,
    R8,
    Rg16,
    Rgb24,
    #[default]
    Rgba32,
    Argb32,
    Bgra32,
    R16,
    Rg32,
    Rgb48,
    Rgba64,
    RHalf,
    RgHalf,
    RgbaHalf,
    RFloat,
    RgFloat,
    RgbaFloat,
    Rgb565,
    Argb4444,
    Rgba4444,
    R8Signed,
    Rg16Signed,
    Rgb24Signed,
    Rgba32Signed,
    R16Signed,
    Rg32Signed,
    Rgb48Signed,
    Rgba64Signed,
    Rgb9e5Float,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CrunchFormat {
    Dxt1,
    Dxt5,
    EtcRgb4,
    Etc2Rgba8,
}

#[derive(Clone, Copy)]
enum Scalar {
    Unorm8,
    Unorm16,
    Snorm8,
    Snorm16,
    Half,
    Float,
}
impl Scalar {
    fn size(self) -> usize {
        match self {
            Self::Unorm8 | Self::Snorm8 => 1,
            Self::Unorm16 | Self::Snorm16 | Self::Half => 2,
            Self::Float => 4,
        }
    }
    fn read(self, b: &[u8]) -> f32 {
        match self {
            Self::Unorm8 => b[0] as f32 / 255.,
            Self::Unorm16 => u16::from_le_bytes([b[0], b[1]]) as f32 / 65535.,
            Self::Snorm8 => (b[0] as i8) as f32 / 127.,
            Self::Snorm16 => i16::from_le_bytes([b[0], b[1]]) as f32 / 32767.,
            Self::Half => f16::from_le_bytes([b[0], b[1]]).to_f32(),
            Self::Float => f32::from_le_bytes(b.try_into().unwrap()),
        }
    }
    fn write(self, v: f32, b: &mut [u8]) {
        match self {
            Self::Unorm8 => b[0] = unorm(v, 255) as u8,
            Self::Unorm16 => b.copy_from_slice(&unorm(v, 65535).to_le_bytes()),
            Self::Snorm8 => b[0] = (v.clamp(-1., 1.) * 127.).round() as i8 as u8,
            Self::Snorm16 => {
                b.copy_from_slice(&((v.clamp(-1., 1.) * 32767.).round() as i16).to_le_bytes())
            }
            Self::Half => b.copy_from_slice(&f16::from_f32(v).to_le_bytes()),
            Self::Float => b.copy_from_slice(&v.to_le_bytes()),
        }
    }
}
fn unorm(value: f32, maximum: u16) -> u16 {
    (value.clamp(0., 1.) * maximum as f32).round() as u16
}
enum Layout {
    SharedExponent,
    Channels(Scalar, &'static [usize]),
    /// Channel index, bit shift and maximum representable value.
    Packed(&'static [(usize, u32, u16)]),
}
impl EditablePixelFormat {
    fn layout(self) -> Layout {
        use EditablePixelFormat::*;
        use Layout::*;
        use Scalar::*;
        match self {
            Block(_) | Crunch(_) | Yuy2 => unreachable!("No scalar texel layout"),
            Rgb9e5Float => SharedExponent,
            R8Signed => Channels(Snorm8, &[0]),
            Rg16Signed => Channels(Snorm8, &[0, 1]),
            Rgb24Signed => Channels(Snorm8, &[0, 1, 2]),
            Rgba32Signed => Channels(Snorm8, &[0, 1, 2, 3]),
            R16Signed => Channels(Snorm16, &[0]),
            Rg32Signed => Channels(Snorm16, &[0, 1]),
            Rgb48Signed => Channels(Snorm16, &[0, 1, 2]),
            Rgba64Signed => Channels(Snorm16, &[0, 1, 2, 3]),
            Alpha8 => Channels(Unorm8, &[3]),
            R8 => Channels(Unorm8, &[0]),
            Rg16 => Channels(Unorm8, &[0, 1]),
            Rgb24 => Channels(Unorm8, &[0, 1, 2]),
            Rgba32 => Channels(Unorm8, &[0, 1, 2, 3]),
            Argb32 => Channels(Unorm8, &[3, 0, 1, 2]),
            Bgra32 => Channels(Unorm8, &[2, 1, 0, 3]),
            R16 => Channels(Unorm16, &[0]),
            Rg32 => Channels(Unorm16, &[0, 1]),
            Rgb48 => Channels(Unorm16, &[0, 1, 2]),
            Rgba64 => Channels(Unorm16, &[0, 1, 2, 3]),
            RHalf => Channels(Half, &[0]),
            RgHalf => Channels(Half, &[0, 1]),
            RgbaHalf => Channels(Half, &[0, 1, 2, 3]),
            RFloat => Channels(Float, &[0]),
            RgFloat => Channels(Float, &[0, 1]),
            RgbaFloat => Channels(Float, &[0, 1, 2, 3]),
            Rgb565 => Packed(&[(0, 11, 31), (1, 5, 63), (2, 0, 31)]),
            Argb4444 => Packed(&[(3, 12, 15), (0, 8, 15), (1, 4, 15), (2, 0, 15)]),
            Rgba4444 => Packed(&[(0, 12, 15), (1, 8, 15), (2, 4, 15), (3, 0, 15)]),
        }
    }
    fn scalar_layout_size(self) -> usize {
        match self.layout() {
            Layout::Channels(s, channels) => s.size() * channels.len(),
            Layout::Packed(_) => 2,
            Layout::SharedExponent => 4,
        }
    }
    pub fn bytes_per_block(self) -> usize {
        match self {
            Self::Block(format) => format.bytes_per_block(),
            Self::Crunch(_) => 0,
            Self::Yuy2 => 4,
            _ => self.scalar_layout_size(),
        }
    }
    pub(super) fn read(self, bytes: &[u8]) -> Vec4 {
        let mut color = Vec4::ONE;
        match self.layout() {
            Layout::SharedExponent => {
                let bits = u32::from_le_bytes(bytes.try_into().unwrap());
                let scale = 2_f32.powi((bits >> 27) as i32 - 24);
                for i in 0..3 {
                    color[i] = ((bits >> (9 * i)) & 511) as f32 * scale;
                }
            }
            Layout::Channels(s, channels) => {
                for (&index, b) in channels.iter().zip(bytes.chunks_exact(s.size())) {
                    color[index] = s.read(b);
                }
            }
            Layout::Packed(fields) => {
                let v = u16::from_le_bytes(bytes.try_into().unwrap());
                for &(index, shift, max) in fields {
                    color[index] = ((v >> shift) & max) as f32 / max as f32;
                }
            }
        }
        color
    }
    pub(super) fn write(self, color: Vec4, bytes: &mut [u8]) {
        match self.layout() {
            Layout::SharedExponent => {
                let rgb = color
                    .truncate()
                    .max(glam::Vec3::ZERO)
                    .min(glam::Vec3::splat(65408.));
                let peak = rgb.max_element();
                let mut exponent = (((peak.to_bits() >> 23) as i32) - 127 + 16).clamp(0, 31);
                let mut scale = 2_f32.powi(24 - exponent);
                if (peak * scale).round() > 511. && exponent < 31 {
                    exponent += 1;
                    scale *= 0.5;
                }
                let mut bits = (exponent as u32) << 27;
                for i in 0..3 {
                    bits |= ((rgb[i] * scale).round() as u32) << (9 * i);
                }
                bytes.copy_from_slice(&bits.to_le_bytes());
            }
            Layout::Channels(s, channels) => {
                for (&index, b) in channels.iter().zip(bytes.chunks_exact_mut(s.size())) {
                    s.write(color[index], b);
                }
            }
            Layout::Packed(fields) => {
                let mut v = 0u16;
                for &(index, shift, max) in fields {
                    v |= unorm(color[index], max) << shift;
                }
                bytes.copy_from_slice(&v.to_le_bytes());
            }
        }
    }
}
