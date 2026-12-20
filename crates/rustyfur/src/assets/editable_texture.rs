//! Editable mip levels in bottom-to-top row order, as used by game pixel APIs.
mod blocks;
mod crunch;
mod yuy2;
mod format;
use super::TextureAsset;
use anyhow::{ensure, Context, Result};
pub use blocks::BlockFormat;
use bytemuck::Pod;
pub use format::{CrunchFormat, EditablePixelFormat};
use glam::{IVec2, Vec2, Vec4};

#[derive(Clone, Copy, Debug, Default)]
pub enum PixelWrap {
    #[default]
    Repeat,
    Clamp,
    Mirror,
    MirrorOnce,
}

pub struct EditableTexture2D {
    levels: Vec<EditableMip>,
    archive: Option<crunch::Archive>,
    format: EditablePixelFormat,
    readable: bool,
    pub wrap: [PixelWrap; 2],
}

impl EditablePixelFormat {
    fn scalar_texels(self) -> bool {
        !matches!(self, Self::Block(_) | Self::Crunch(_) | Self::Yuy2)
    }

    fn check_raw_access(self) -> Result<()> {
        ensure!(!matches!(self, Self::Crunch(_)), "Crunch has no addressable raw mip data");
        Ok(())
    }

    fn check_color_buffer(self) -> Result<()> {
        self.check_raw_access()?;
        ensure!(self != Self::Yuy2, "YUY2 only supports raw pixel data");
        Ok(())
    }
}

struct EditableMip {
    width: u32,
    height: u32,
    bytes: Vec<u8>,
}
impl EditableMip {
    // On a whole-level GetPixels, Unity's BC and ETC decompressors use
    // different row strides for the final partial block. Region reads and
    // GPU upload use ordinary clipped rows. Keep all copies inside the slice.
    fn finish_full_color_read(&self, format: BlockFormat, pixels: &mut [Vec4]) {
        use BlockFormat::*;
        let packed = match format {
            Dxt1 | Dxt5 | Bc4 | Bc5 | Bc6h | Bc7 => false,
            EtcRgb4 | Etc2Rgb | Etc2Rgba1 | Etc2Rgba8 | EacR | EacRg => true,
            _ => return,
        };
        let tail = self.width as usize % 4;
        if self.width <= 4 || tail == 0 {
            return;
        }
        let stride = self.width as usize;
        for by in 0..self.height.div_ceil(4) {
            let block = self.block(self.width / 4, by, format);
            let first = by as usize * 4 * stride;
            for (y, row) in pixels[first..].chunks_exact_mut(stride).take(4).enumerate().skip(1) {
                if packed {
                    for (x, pixel) in row[stride - tail..].iter_mut().enumerate() {
                        *pixel = block.color(y * tail + x);
                    }
                } else {
                    for (x, pixel) in row[..4 - tail].iter_mut().enumerate() {
                        *pixel = block.color((y - 1) * 4 + tail + x);
                    }
                }
            }
        }
    }

    fn new(width: u32, height: u32, format: EditablePixelFormat) -> Result<Self> {
        ensure!(width > 0 && height > 0, "Empty texture");
        let block_side = match format { EditablePixelFormat::Block(f) => f.block_side(), _ => 1 };
        let length = (width.div_ceil(block_side) as usize)
            .checked_mul(height.div_ceil(block_side) as usize)
            .and_then(|n| n.checked_mul(format.bytes_per_block()))
            .context("Texture size overflow")?;
        let mut bytes = Vec::new();
        bytes.try_reserve_exact(length)?;
        bytes.resize(length, 0);
        Ok(Self {
            width,
            height,
            bytes,
        })
    }
    fn texel(&self, x: u32, y: u32, format: EditablePixelFormat) -> std::ops::Range<usize> {
        let n = format.bytes_per_block();
        let start = (y as usize * self.width as usize + x as usize) * n;
        start..start + n
    }
    fn block(&self, bx: u32, by: u32, format: BlockFormat) -> blocks::DecodedBlock {
        let n = format.bytes_per_block();
        let start = (by as usize * self.width.div_ceil(format.block_side()) as usize + bx as usize) * n;
        format.decode(&self.bytes[start..start + n])
    }
    fn color(&self, x: u32, y: u32, format: EditablePixelFormat) -> Vec4 {
        match format {
            EditablePixelFormat::Block(f) => {
                let side = f.block_side();
                self.block(x / side, y / side, f).color((y % side * side + x % side) as usize)
            }
            _ => format.read(&self.bytes[self.texel(x, y, format)]),
        }
    }
    fn rows(
        &self,
        origin: [u32; 2],
        size: [u32; 2],
        format: EditablePixelFormat,
    ) -> Result<impl Iterator<Item = std::ops::Range<usize>> + use<>> {
        let [x, y] = origin;
        let [w, h] = size;
        ensure!(
            x <= self.width && y <= self.height && w <= self.width - x && h <= self.height - y,
            "Pixel rectangle outside texture"
        );
        let width = self.width as usize;
        let n = format.bytes_per_block();
        Ok((y..y + h).map(move |row| {
            let at = (row as usize * width + x as usize) * n;
            at..at + w as usize * n
        }))
    }
}

fn flip_rows(mut image: TextureAsset) -> TextureAsset {
    let stride = image.width as usize * 4;
    for y in 0..image.height as usize / 2 {
        let other = image.height as usize - 1 - y;
        let (top, bottom) = image.rgba.split_at_mut(other * stride);
        top[y * stride..(y + 1) * stride].swap_with_slice(&mut bottom[..stride]);
    }
    image
}

impl EditableTexture2D {
    pub fn from_image(image: TextureAsset, mipmaps: bool) -> Result<Self> {
        ensure!(image.width > 0 && image.height > 0, "Empty image");
        let _ = image.pixel_rows([0, 0], [0, 0])?;
        let mut texture = Self {
            archive: None,
            levels: vec![EditableMip {
                width: image.width,
                height: image.height,
                bytes: flip_rows(image).rgba,
            }],
            format: EditablePixelFormat::Rgba32,
            readable: true,
            wrap: [PixelWrap::Repeat; 2],
        };
        if mipmaps {
            texture.rebuild_mips()?;
        }
        Ok(texture)
    }

    /// Allocate editable levels in their native byte layout.
    pub fn new(
        width: u32,
        height: u32,
        format: EditablePixelFormat,
        mipmaps: bool,
    ) -> Result<Self> {
        #[cfg(not(any(target_arch = "x86_64", target_arch = "aarch64")))]
        ensure!(!matches!(format, EditablePixelFormat::Block(f) if f.is_astc_hdr()), "ASTC HDR decoding requires x86-64 or AArch64");
        if matches!(format, EditablePixelFormat::Crunch(_))
            || matches!(format, EditablePixelFormat::Block(f) if f.signed_eac())
        {
            ensure!(width % 4 == 0 && height % 4 == 0, "Base level requires complete 4x4 blocks");
        }
        let base = EditableMip::new(width, height, format)?;
        let mut texture = Self {
            archive: None,
            levels: vec![base],
            format,
            readable: true,
            wrap: [PixelWrap::Repeat; 2],
        };
        if mipmaps {
            if !format.scalar_texels() {
                let (mut w, mut h) = (width, height);
                while w > 1 || h > 1 {
                    w = (w / 2).max(1);
                    h = (h / 2).max(1);
                    texture.levels.push(EditableMip::new(w, h, format)?);
                }
            } else {
                texture.rebuild_mips()?;
            }
        }
        Ok(texture)
    }
    pub fn format(&self) -> EditablePixelFormat {
        self.format
    }

    /// Recompute every level, including the last row/column of odd-sized inputs.
    pub fn rebuild_mips(&mut self) -> Result<()> {
        ensure!(self.readable, "Texture CPU storage was discarded");
        if !self.format.scalar_texels() {
            return Ok(());
        }
        let mut generated = Vec::new();
        loop {
            let prev = generated.last().unwrap_or(&self.levels[0]);
            if prev.width == 1 && prev.height == 1 {
                break;
            }
            let w = (prev.width / 2).max(1);
            let h = (prev.height / 2).max(1);
            let mut mip = EditableMip::new(w, h, self.format)?;
            for y in 0..h {
                for x in 0..w {
                    let edge = |i: u32, n: u32, d: u32| {
                        (u64::from(i) * u64::from(n) / u64::from(d)) as u32
                    };
                    let mut sum = Vec4::ZERO;
                    let mut count = 0;
                    for sy in edge(y, prev.height, h)..edge(y + 1, prev.height, h) {
                        for sx in edge(x, prev.width, w)..edge(x + 1, prev.width, w) {
                            let range = prev.texel(sx, sy, self.format);
                            sum += self.format.read(&prev.bytes[range]);
                            count += 1;
                        }
                    }
                    let dest = mip.texel(x, y, self.format);
                    self.format.write(sum / count as f32, &mut mip.bytes[dest]);
                }
            }
            generated.push(mip);
        }
        self.levels.truncate(1);
        self.levels.extend(generated);
        Ok(())
    }
    pub fn mip_count(&self) -> usize {
        self.levels.len()
    }
    pub fn is_readable(&self) -> bool {
        self.readable
    }
    fn level(&self, mip: usize) -> Result<&EditableMip> {
        ensure!(self.readable, "Texture CPU storage was discarded");
        self.levels.get(mip).context("Mip level out of range")
    }
    fn level_mut(&mut self, mip: usize) -> Result<&mut EditableMip> {
        ensure!(self.readable, "Texture CPU storage was discarded");
        self.levels.get_mut(mip).context("Mip level out of range")
    }
    /// Snapshot a level in the row order used by SpriteTexture::Image.
    pub fn render_image(&self, mip: usize) -> Result<TextureAsset> {
        let level = self.level(mip)?;
        let rgba = if matches!(self.format, EditablePixelFormat::Crunch(_)) {
            if let Some(updated) = self.updated_archive()? {
                return updated.render_image(mip);
            }
            ensure!(!level.bytes.is_empty(), "Load a Crunch archive before publishing");
            level.bytes.clone()
        } else if self.format == EditablePixelFormat::Yuy2 {
            let mut rgba = Vec::with_capacity(level.bytes.len());
            for y in 0..level.height {
                for x in 0..level.width {
                    rgba.extend(level.yuy2_rgba(x, y));
                }
            }
            rgba
        } else if self.format == EditablePixelFormat::Rgba32 {
            level.bytes.clone()
        } else if matches!(self.format, EditablePixelFormat::Block(_)) {
            self.decode_region(mip, [0; 2], [level.width, level.height])?
                .into_iter()
                .flat_map(Self::pack)
                .collect()
        } else {
            level
                .bytes
                .chunks_exact(self.format.bytes_per_block())
                .flat_map(|b| Self::pack(self.format.read(b)))
                .collect()
        };
        Ok(flip_rows(TextureAsset {
            width: level.width,
            height: level.height,
            rgba,
        }))
    }
    pub fn dimensions(&self, mip: usize) -> Result<[u32; 2]> {
        let l = self.levels.get(mip).context("Mip level out of range")?;
        Ok([l.width, l.height])
    }
    fn raw_mip(&self, mip: usize) -> Result<&[u8]> {
        let level = self.level(mip)?;
        if let Some(archive) = &self.archive {
            return Ok(archive.level(mip));
        }
        self.format.check_raw_access()?;
        Ok(&level.bytes)
    }
    fn raw_mip_mut(&mut self, mip: usize) -> Result<&mut [u8]> {
        self.level(mip)?;
        if let Some(archive) = &mut self.archive {
            return Ok(archive.level_mut(mip));
        }
        self.format.check_raw_access()?;
        Ok(&mut self.levels[mip].bytes)
    }
    pub fn pixel_data<T: Pod>(&self, mip: usize) -> Result<&[T]> {
        let size = std::mem::size_of::<T>();
        ensure!(size > 0, "Zero-sized pixel element");
        let bytes = self.raw_mip(mip)?;
        if bytes.len() < size {
            return Ok(&[]);
        }
        bytemuck::try_cast_slice(&bytes[..bytes.len() / size * size])
            .map_err(|e| anyhow::anyhow!("Incompatible pixel layout: {e}"))
    }
    pub fn set_pixel_data<T: Pod>(&mut self, mip: usize, input: &[T], start: usize) -> Result<()> {
        ensure!(std::mem::size_of::<T>() > 0, "Zero-sized pixel element");
        let bytes = bytemuck::cast_slice(input.get(start..).context("Invalid source offset")?);
        let len = self.raw_mip(mip)?.len();
        let input = bytes.get(..len).context("Insufficient source data")?;
        self.raw_mip_mut(mip)?.copy_from_slice(input);
        Ok(())
    }
    fn coord(i: i64, n: u32, wrap: PixelWrap) -> u32 {
        let n = i64::from(n);
        (match wrap {
            PixelWrap::Clamp | PixelWrap::Mirror | PixelWrap::MirrorOnce => i.clamp(0, n - 1),
            PixelWrap::Repeat => i.rem_euclid(n),
        }) as u32
    }
    fn coords(&self, p: [i64; 2], l: &EditableMip) -> [u32; 2] {
        [
            Self::coord(p[0], l.width, self.wrap[0]),
            Self::coord(p[1], l.height, self.wrap[1]),
        ]
    }
    fn color_at(&self, mip: usize, p: [i64; 2]) -> Result<Vec4> {
        let l = self.level(mip)?;
        // Unity's single-texel CPU sampler returns white for these formats.
        // Rendering signed EAC uses the actual decoded blocks instead.
        match self.format {
            EditablePixelFormat::Crunch(_) => return Ok(Vec4::ONE),
            EditablePixelFormat::Block(f) if f.signed_eac() => return Ok(Vec4::ONE),
            EditablePixelFormat::Yuy2 => {
                let [x, y] = self.coords(p, l);
                return Ok(Vec4::from_array(l.yuy2_rgba(x, y).map(|c| f32::from(c) / 255.)));
            }
            _ => {}
        }
        let [x, y] = self.coords(p, l);
        Ok(l.color(x, y, self.format))
    }
    pub fn get_pixel(&self, mip: usize, p: IVec2) -> Result<Vec4> {
        self.color_at(mip, [p.x.into(), p.y.into()])
    }
    pub fn set_pixel(&mut self, mip: usize, p: IVec2, color: Vec4) -> Result<()> {
        let [x, y] = self.coords([p.x.into(), p.y.into()], self.level(mip)?);
        let format = self.format;
        if !format.scalar_texels() {
            return Ok(());
        }
        let l = self.level_mut(mip)?;
        let range = l.texel(x, y, format);
        format.write(color, &mut l.bytes[range]);
        Ok(())
    }
    fn pack(color: Vec4) -> [u8; 4] {
        color
            .to_array()
            .map(|c| (c.clamp(0.0, 1.0) * 255.0).round() as u8)
    }
    pub fn bilinear(&self, mip: usize, uv: Vec2) -> Result<Vec4> {
        ensure!(uv.is_finite(), "Invalid texture coordinate");
        let [w, h] = self.dimensions(mip)?;
        let axis = |v: f32, n: u32, wrap: PixelWrap| {
            let u = f64::from(v);
            let u = match wrap {
                PixelWrap::Clamp | PixelWrap::Mirror | PixelWrap::MirrorOnce => u.clamp(0., 1.),
                PixelWrap::Repeat => u.rem_euclid(1.),
            };
            let px = u * f64::from(n);
            (px.floor() as i64, (px - px.floor()) as f32)
        };
        let (x, fx) = axis(uv.x, w, self.wrap[0]);
        let (y, fy) = axis(uv.y, h, self.wrap[1]);
        let row = |y| -> Result<Vec4> {
            Ok(self
                .color_at(mip, [x, y])?
                .lerp(self.color_at(mip, [x + 1, y])?, fx))
        };
        Ok(row(y)?.lerp(row(y + 1)?, fy))
    }
    pub fn pixels32(&self, mip: usize, origin: [u32; 2], size: [u32; 2]) -> Result<Vec<[u8; 4]>> {
        Ok(self
            .pixels(mip, origin, size)?
            .into_iter()
            .map(Self::pack)
            .collect())
    }
    pub fn set_pixels32(
        &mut self,
        mip: usize,
        origin: [u32; 2],
        size: [u32; 2],
        data: &[[u8; 4]],
    ) -> Result<()> {
        self.write_colors(
            mip,
            origin,
            size,
            data.iter()
                .map(|p| Vec4::from_array(p.map(|b| b as f32 / 255.))),
        )
    }
    pub fn pixels(&self, mip: usize, origin: [u32; 2], size: [u32; 2]) -> Result<Vec<Vec4>> {
        self.format.check_color_buffer()?;
        ensure!(
            !matches!(self.format, EditablePixelFormat::Block(f) if f.signed_eac()),
            "Signed EAC does not support bulk CPU color reads"
        );
        let mut pixels = self.decode_region(mip, origin, size)?;
        if let EditablePixelFormat::Block(format) = self.format {
            let level = self.level(mip)?;
            if origin == [0, 0] && size == [level.width, level.height] {
                level.finish_full_color_read(format, &mut pixels);
            }
        }
        Ok(pixels)
    }
    fn decode_region(&self, mip: usize, origin: [u32; 2], size: [u32; 2]) -> Result<Vec<Vec4>> {
        let l = self.level(mip)?;
        if let EditablePixelFormat::Block(format) = self.format {
            let [x, y] = origin;
            let [w, h] = size;
            ensure!(
                x <= l.width && y <= l.height && w <= l.width - x && h <= l.height - y,
                "Pixel rectangle outside texture"
            );
            let mut out = vec![Vec4::ZERO; w as usize * h as usize];
            if w == 0 || h == 0 {
                return Ok(out);
            }
            let side = format.block_side();
            for by in y / side..(y + h).div_ceil(side) {
                for bx in x / side..(x + w).div_ceil(side) {
                    let block = l.block(bx, by, format);
                    for sy in (by * side).max(y)..(by * side).saturating_add(side).min(y + h) {
                        for sx in (bx * side).max(x)..(bx * side).saturating_add(side).min(x + w) {
                            out[(sy - y) as usize * w as usize + (sx - x) as usize] =
                                block.color((sy % side * side + sx % side) as usize);
                        }
                    }
                }
            }
            return Ok(out);
        }
        let n = self.format.bytes_per_block();
        Ok(l.rows(origin, size, self.format)?
            .flat_map(|r| l.bytes[r].chunks_exact(n).map(|p| self.format.read(p)))
            .collect())
    }
    fn write_colors(
        &mut self,
        mip: usize,
        origin: [u32; 2],
        size: [u32; 2],
        mut colors: impl ExactSizeIterator<Item = Vec4>,
    ) -> Result<()> {
        let format = self.format;
        ensure!(
            format.scalar_texels(),
            "Texture format does not support bulk color writes"
        );
        let level = self.level_mut(mip)?;
        let rows = level.rows(origin, size, format)?;
        ensure!(
            colors.len() >= size[0] as usize * size[1] as usize,
            "Pixel count mismatch"
        );
        for row in rows {
            for b in level.bytes[row].chunks_exact_mut(format.bytes_per_block()) {
                format.write(colors.next().unwrap(), b);
            }
        }
        Ok(())
    }
    pub fn set_pixels(
        &mut self,
        mip: usize,
        origin: [u32; 2],
        size: [u32; 2],
        data: &[Vec4],
    ) -> Result<()> {
        self.write_colors(mip, origin, size, data.iter().copied())
    }
    pub fn all_pixels(&self, mip: usize) -> Result<Vec<Vec4>> {
        self.pixels(mip, [0; 2], self.dimensions(mip)?)
    }
    pub fn set_all_pixels(&mut self, mip: usize, colors: &[Vec4]) -> Result<()> {
        self.set_pixels(mip, [0; 2], self.dimensions(mip)?, colors)
    }
}

impl EditableTexture2D {
    /// Publish the base level for upload during sprite synchronization.
    pub fn apply(
        &mut self,
        sprite: &mut super::SpriteTexture,
        update_mips: bool,
        discard_cpu: bool,
    ) -> Result<()> {
        self.level(0)?;
        self.refresh_archive()?;
        if update_mips && self.levels.len() > 1 {
            self.rebuild_mips()?;
        }
        use EditablePixelFormat::*;
        let full_precision = matches!(self.format,
            RFloat | RgFloat | RgbaFloat | R16 | Rg32 | Rgb48 | Rgba64 |
            R16Signed | Rg32Signed | Rgb48Signed | Rgba64Signed | Rgb9e5Float);
        let publish_half = match self.format {
            Block(f) => f.is_astc_hdr() || f == BlockFormat::Bc6h || f.signed_eac(),
            RHalf | RgHalf | RgbaHalf | R8Signed | Rg16Signed | Rgb24Signed | Rgba32Signed => true,
            _ => false,
        };
        let mut hdr_levels = (publish_half || full_precision).then(|| super::FloatMipLevels {
            full_precision,
            bytes: Vec::with_capacity(self.mip_count()),
        });
        let mut snapshot = |i| -> Result<TextureAsset> {
            let Some(hdr_levels) = hdr_levels.as_mut() else { return self.render_image(i) };
            let [width, height] = self.dimensions(i)?;
            let colors = self.decode_region(i, [0; 2], [width, height])?;
            let mut hdr = Vec::with_capacity(colors.len() * if full_precision { 16 } else { 8 });
            let mut rgba = Vec::with_capacity(colors.len() * 4);
            for row in colors.chunks_exact(width as usize).rev() {
                for &color in row {
                    rgba.extend(Self::pack(color));
                    for channel in color.to_array() {
                        if full_precision {
                            hdr.extend(channel.to_le_bytes());
                        } else {
                            hdr.extend(half::f16::from_f32(channel).to_le_bytes());
                        }
                    }
                }
            }
            hdr_levels.bytes.push(hdr);
            Ok(TextureAsset { width, height, rgba })
        };
        let base = std::sync::Arc::new(snapshot(0)?);
        let levels = (1..self.mip_count()).map(snapshot).collect::<Result<Vec<_>>>()?;
        *sprite = if !levels.is_empty() || hdr_levels.is_some() {
            super::SpriteTexture::Mipmapped(std::sync::Arc::new(super::SpriteMipLevels {
                base, levels, hdr_levels,
            }))
        } else {
            super::SpriteTexture::Image(base)
        };
        if discard_cpu {
            self.archive = None;
            for level in &mut self.levels {
                level.bytes = Vec::new();
            }
            self.readable = false;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn signed_eac_and_yuy2_preserve_native_raw_mip_sizes_and_writes() -> Result<()> {
        use EditablePixelFormat::*;
        for (format, sizes) in [
            (Yuy2, [1024, 256, 64, 16, 4]),
            (Block(BlockFormat::EacRSigned), [128, 32, 8, 8, 8]),
            (Block(BlockFormat::EacRgSigned), [256, 64, 16, 16, 16]),
        ] {
            let mut t = EditableTexture2D::new(16, 16, format, true)?;
            for (mip, n) in sizes.into_iter().enumerate() {
                let bytes: Vec<u8> = (0..n + 2).map(|i| (i * 11 + 29) as u8).collect();
                t.set_pixel_data(mip, &bytes, 2)?;
                assert_eq!(t.pixel_data::<u8>(mip)?, &bytes[2..]);
                assert!(t.set_pixel_data(mip, &bytes, 3).is_err());
                t.set_pixel(mip, IVec2::ZERO, Vec4::X)?;
                assert_eq!(t.pixel_data::<u8>(mip)?, &bytes[2..]);
                assert!(t.all_pixels(mip).is_err());
                assert!(t.pixels32(mip, [0; 2], [1; 2]).is_err());
                assert!(t.set_pixels(mip, [0; 2], [1; 2], &[Vec4::ZERO]).is_err());
                if format == Yuy2 {
                    let [w, h] = t.dimensions(mip)?;
                    assert_eq!(t.render_image(mip)?.rgba.len(), (w * h * 4) as usize);
                } else {
                    assert_eq!(t.get_pixel(mip, IVec2::ZERO)?, Vec4::ONE);
                    assert_eq!(t.bilinear(mip, Vec2::splat(0.1))?, Vec4::ONE);
                    let [w, h] = t.dimensions(mip)?;
                    assert_eq!(t.render_image(mip)?.rgba.len(), (w * h * 4) as usize);
                }
            }
            t.pixel_data_mut::<u8>(4)?[0] = 123;
            t.rebuild_mips()?;
            assert_eq!(t.pixel_data::<u8>(4)?[0], 123);
            assert_eq!(EditableTexture2D::new(3, 3, format, true).is_ok(), format == Yuy2);
        }
        Ok(())
    }

    #[test]
    fn crunch_has_no_raw_cpu_mips_or_bulk_color_access() -> Result<()> {
        use CrunchFormat::*;
        for kind in [Dxt1, Dxt5, EtcRgb4, Etc2Rgba8] {
            let format = EditablePixelFormat::Crunch(kind);
            assert!(EditableTexture2D::new(6, 8, format, false).is_err());
            let mut t = EditableTexture2D::new(12, 12, format, true)?;
            assert_eq!(t.mip_count(), 4);
            for mip in 0..4 {
                assert!(t.pixel_data::<u8>(mip).is_err());
                assert!(t.pixel_data_mut::<u8>(mip).is_err());
                assert!(t.set_pixel_data(mip, &[0u8; 1024], 0).is_err());
                assert!(t.all_pixels(mip).is_err());
                assert!(t.set_pixels32(mip, [0; 2], [1; 2], &[[0; 4]]).is_err());
                t.set_pixel(mip, IVec2::ZERO, Vec4::ZERO)?;
                assert_eq!(t.get_pixel(mip, IVec2::ZERO)?, Vec4::ONE);
                assert_eq!(t.bilinear(mip, Vec2::ZERO)?, Vec4::ONE);
            }
            assert!(t.get_pixel(4, IVec2::ZERO).is_err());
        }
        Ok(())
    }

    #[cfg(any(target_arch = "x86_64", target_arch = "aarch64"))]
    #[test]
    fn astc_hdr_gradients_match_unity_float_render_target() -> Result<()> {
        use BlockFormat::*;
        // Four blocks of a spatially varying HDR image per footprint. Hashes cover
        // every RGBAFloat channel read back from Unity 6000.5.11f1 on Direct3D 11.
        for (format, compressed, expected) in [
            (AstcHdr4x4, "cea986f9fab80c047d744896c1c7121c4e67ff7a1ade7f1cf7707770b7300700010a02fb3f09285ebe1fd40f9c2eea30ad676d586b73da0840a6916c16476c00", 0xf0308ad8306a96bcu64),
            (AstcHdr5x5, "83080ff6faba0e742f50d34090dcd8177ed15e2e6e4110d716a338510969c6189308021ba807c8941f7205607fe15783ad67955e7f6dd80640a6916c16476c00", 0x9ddfab55d784a44eu64),
            (AstcHdr6x6, "eea90656fd3cff5ed04b44053dc7919cfd91314ee798426e41b040d308bb4d08020902db80232052ba3b1808c09f7c09ad67b7629169d40640a6916c16476c00", 0x2a705a975e9eb4d5u64),
            (AstcHdr8x8, "c1b12d59debc4bb512b3fe9aff7a8d4e0aa829db821a1499bce7ffd3779529300608025bec8340d4991f1fc07fc95f0aad67ed6aa75fd80a4066917c16476c00", 0xb5d192f80f439193u64),
            (AstcHdr10x10, "65a8295bffbdff9333bfdf7f7f7f7f5f8ba829fb2043cac916c235f7ee75613815c99d99b4fffd4db018e2debf15fd11ad67176fc167d07e40a6e16c16476c00", 0xf3668687a3e89063u64),
            (AstcHdr12x12, "45a9295bffbdff9333bfdffffdf7df2fb3a8291ba143cad93746febfad6d080004305db5630892e142b9cd89f83ffb10bd67f3a325453c0062738c6fcee11a30", 0x1311d5af10e82f30u64),
        ] {
            let bytes = (0..compressed.len()).step_by(2)
                .map(|i| u8::from_str_radix(&compressed[i..i+2], 16))
                .collect::<Result<Vec<_>, _>>()?;
            let dim = 2 * format.block_side();
            let mut texture = EditableTexture2D::new(dim, dim, EditablePixelFormat::Block(format), false)?;
            texture.set_pixel_data(0, &bytes, 0)?;
            let mut hash = 0xcbf29ce484222325u64;
            for pixel in texture.all_pixels(0)? {
                for byte in pixel.to_array().into_iter().flat_map(f32::to_le_bytes) {
                    hash = (hash ^ u64::from(byte)).wrapping_mul(0x100000001b3);
                }
            }
            assert_eq!(hash, expected, "{format:?}");
        }
        Ok(())
    }

    #[cfg(any(target_arch = "x86_64", target_arch = "aarch64"))]
    #[test]
    fn astc_hdr_reads_half_float_blocks_and_preserves_authored_mips() -> Result<()> {
        use BlockFormat::*;
        for format in [AstcHdr4x4, AstcHdr5x5, AstcHdr6x6, AstcHdr8x8, AstcHdr10x10, AstcHdr12x12] {
            let side = format.block_side();
            let mut texture = EditableTexture2D::new(side + 1, side, EditablePixelFormat::Block(format), true)?;
            let block = |channels: [f32; 4]| {
                let mut bytes = [0xffu8; 16];
                bytes[0] = 0xfc;
                for (pair, value) in bytes[8..].chunks_exact_mut(2).zip(channels) {
                    pair.copy_from_slice(&half::f16::from_f32(value).to_bits().to_le_bytes());
                }
                bytes
            };
            let first = [2., 0.125, 64., 1.5];
            let next = [32., 0.5, 0.25, 4.];
            texture.set_pixel_data(0, &[block(first), block(next)].concat(), 0)?;
            texture.set_pixel_data(1, &block(next), 0)?;
            assert_eq!(texture.pixels(0, [side - 1, 0], [2, 1])?, [Vec4::from_array(first), Vec4::from_array(next)]);
            assert_eq!(texture.get_pixel(1, IVec2::ZERO)?, Vec4::from_array(next));
            assert_eq!(texture.pixels32(0, [0, 0], [1, 1])?, [[255, 32, 255, 255]]);
            assert_eq!(texture.pixel_data::<u8>(1)?, block(next));
        }
        Ok(())
    }

    #[test]
    fn astc_pattern_matches_reference_colors_across_a_twelve_texel_block() -> Result<()> {
        let mut texture = EditableTexture2D::new(12, 12, EditablePixelFormat::Block(BlockFormat::Astc12x12), false)?;
        texture.set_pixel_data(0, &[184u8, 128, 185, 241, 42, 244, 82, 126, 147, 144, 150, 160, 157, 240, 21, 5], 0)?;
        let tolerance = if cfg!(any(target_arch = "x86_64", target_arch = "aarch64")) { 0 } else { 1 };
        for (at, expected) in [
            ([0, 0], [127, 84, 113, 28]), ([11, 0], [127, 105, 120, 85]),
            ([0, 11], [127, 127, 128, 141]), ([11, 11], [127, 148, 135, 198]),
        ] {
            let actual = texture.pixels32(0, at, [1, 1])?[0];
            assert!(actual.into_iter().zip(expected).all(|(a, b)| a.abs_diff(b) <= tolerance));
        }
        Ok(())
    }
    #[test]
    fn astc_blocks_cover_partial_rows_and_keep_authored_mips() -> Result<()> {
        use BlockFormat::*;
        for format in [Astc4x4, Astc5x5, Astc6x6, Astc8x8, Astc10x10, Astc12x12] {
            let side = format.block_side();
            let mut texture = EditableTexture2D::new(side + 1, side + 2, EditablePixelFormat::Block(format), true)?;
            let mut bytes = Vec::new();
            for channel in 0..4 {
                let mut block = [0xff; 16];
                block[0] = 0xfc;
                block[1] = 0xfd;
                block[8..].fill(0);
                block[8 + 2 * channel..10 + 2 * channel].fill(255);
                bytes.extend(block);
            }
            texture.set_pixel_data(0, &bytes, 0)?;
            assert_eq!(texture.pixel_data::<u8>(1)?.len(), 16);
            assert_eq!(texture.pixels32(0, [side - 1, side - 1], [2, 2])?,
                [[255,0,0,0], [0,255,0,0], [0,0,255,0], [0,0,0,255]]);
            let mut sprite = super::super::SpriteTexture::Missing;
            texture.apply(&mut sprite, true, false)?;
            assert_eq!(texture.pixel_data::<u8>(0)?, bytes);
        }
        Ok(())
    }

    #[test]
    fn compressed_blocks_keep_raw_mips_and_decode_rectangles_across_blocks() -> Result<()> {
        let mut t =
            EditableTexture2D::new(8, 4, EditablePixelFormat::Block(BlockFormat::Dxt1), true)?;
        let data = [0u8, 248, 31, 0, 0, 85, 170, 255, 224, 7, 0, 0, 0, 0, 0, 0];
        t.set_pixel_data(0, &data, 0)?;
        let crop = t.pixels32(0, [3, 0], [2, 4])?;
        assert_eq!(
            crop,
            [
                [255, 0, 0, 255],
                [0, 255, 0, 255],
                [0, 0, 255, 255],
                [0, 255, 0, 255],
                [170, 0, 85, 255],
                [0, 255, 0, 255],
                [85, 0, 170, 255],
                [0, 255, 0, 255]
            ]
        );
        assert_eq!(t.get_pixel(0, IVec2::ZERO)?, Vec4::new(1., 0., 0., 1.));
        t.set_pixel(0, IVec2::ZERO, Vec4::ONE)?;
        assert_eq!(t.pixel_data::<u8>(0)?, data);
        assert!(t.set_pixels(0, [0, 0], [1, 1], &[Vec4::ZERO]).is_err());
        t.set_pixel_data(1, &[77u8; 8], 0)?;
        let mut texture = super::super::SpriteTexture::Missing;
        t.apply(&mut texture, true, false)?;
        assert_eq!(t.pixel_data::<u8>(1)?, &[77; 8]);
        assert_eq!(
            texture.image().unwrap().get_pixel(0, 0),
            Some([85, 0, 170, 255])
        );
        for (f, alpha) in [
            (BlockFormat::Dxt5, 0.),
            (BlockFormat::Bc4, 1.),
            (BlockFormat::Bc5, 1.),
            (BlockFormat::Bc6h, 1.),
            (BlockFormat::Bc7, 0.),
        ] {
            let t = EditableTexture2D::new(4, 4, EditablePixelFormat::Block(f), false)?;
            assert_eq!(t.get_pixel(0, IVec2::ZERO)?, Vec4::new(0., 0., 0., alpha));
        }
        for (f, pixel) in [
            (BlockFormat::EtcRgb4, [2, 2, 2, 255]),
            (BlockFormat::Etc2Rgb, [2, 2, 2, 255]),
            (BlockFormat::Etc2Rgba8, [2, 2, 2, 0]),
            (BlockFormat::Etc2Rgba1, [0, 0, 0, 255]),
            (BlockFormat::EacR, [0, 0, 0, 255]),
            (BlockFormat::EacRg, [0, 0, 0, 255]),
        ] {
            let t = EditableTexture2D::new(12, 12, EditablePixelFormat::Block(f), false)?;
            assert_eq!(t.pixel_data::<u8>(0)?.len(), 9 * f.bytes_per_block());
            assert_eq!(t.pixels32(0, [6, 9], [1, 1])?, [pixel]);
        }
        Ok(())
    }
    #[test]
    fn native_texel_layouts_keep_channel_order_and_hdr_values() -> Result<()> {
        use EditablePixelFormat::*;
        let samples: &[(EditablePixelFormat, &[u8])] = &[
            (Alpha8, &[64]),
            (R8Signed, &[192]),
            (Rg16Signed, &[192, 64]),
            (Rgb24Signed, &[192, 64, 127]),
            (Rgba32Signed, &[192, 64, 127, 32]),
            (R16Signed, &[0, 192]),
            (Rg32Signed, &[0, 192, 0, 64]),
            (Rgb48Signed, &[0, 192, 0, 64, 255, 127]),
            (Rgba64Signed, &[0, 192, 0, 64, 255, 127, 0, 32]),
            (Rgb9e5Float, &[0, 0, 1, 134]),
            (R8, &[0]),
            (Rg16, &[0, 128]),
            (Rgb24, &[0, 128, 255]),
            (Rgba32, &[0, 128, 255, 64]),
            (Argb32, &[64, 0, 128, 255]),
            (Bgra32, &[255, 128, 0, 64]),
            (R16, &[0, 0]),
            (Rg32, &[0, 0, 0, 128]),
            (Rgb48, &[0, 0, 0, 128, 255, 255]),
            (Rgba64, &[0, 0, 0, 128, 255, 255, 0, 64]),
            (Rgb565, &[31, 4]),
            (Argb4444, &[143, 64]),
            (Rgba4444, &[244, 8]),
            (RHalf, &[0, 184]),
            (RgHalf, &[0, 184, 0, 56]),
            (RgbaHalf, &[0, 184, 0, 56, 0, 62, 0, 52]),
            (RFloat, &[0, 0, 0, 191]),
            (RgFloat, &[0, 0, 0, 191, 0, 0, 0, 63]),
            (
                RgbaFloat,
                &[0, 0, 0, 191, 0, 0, 0, 63, 0, 0, 192, 63, 0, 0, 128, 62],
            ),
        ];
        let source = Vec4::new(-0.5, 0.5, 1.5, 0.25);
        for &(format, expected) in samples {
            let mut t = EditableTexture2D::new(1, 1, format, false)?;
            t.set_pixels(0, [0, 0], [1, 1], &[source])?;
            assert_eq!(t.pixel_data::<u8>(0)?, expected, "{format:?}");
            let color = t.get_pixel(0, IVec2::ZERO)?;
            assert_eq!(t.pixels(0, [0, 0], [1, 1])?, [color]);
            match format {
                Alpha8 => assert_eq!(color.truncate(), glam::Vec3::ONE),
                RFloat | RHalf => assert_eq!(color, Vec4::new(-0.5, 1., 1., 1.)),
                RgbaFloat | RgbaHalf => assert_eq!(color, source),
                _ => {}
            }
        }
        let mut hdr = EditableTexture2D::new(2, 1, RFloat, true)?;
        hdr.set_pixel_data(0, &[99_f32, -2., 8.], 1)?;
        hdr.rebuild_mips()?;
        assert_eq!(hdr.pixel_data::<f32>(1)?, &[3.]);
        let mut packed = EditableTexture2D::new(1, 1, Rgb9e5Float, false)?;
        for (v, bits) in [
            (0., 0),
            (0.001, 0x30008506),
            (0.5, 0x78008100),
            (1., 0x80008100),
            (1.999, 0x88008100),
            (99999., 0xf80187ff),
        ] {
            packed.set_all_pixels(0, &[Vec4::new(v, v * 0.25, 0., 1.), Vec4::ZERO])?;
            assert_eq!(packed.pixel_data::<u32>(0)?, &[bits]);
        }
        let mut rgb = EditableTexture2D::new(3, 1, Rgb24, false)?;
        assert_eq!(rgb.pixel_data::<u32>(0)?.len(), 2);
        rgb.pixel_data_mut::<u8>(0)?[8] = 91;
        rgb.pixel_data_mut::<u32>(0)?.fill(0);
        assert_eq!(rgb.pixel_data::<u8>(0)?[8], 91);
        Ok(())
    }
    #[test]
    fn cpu_sampling_wraps_repeat_per_axis_and_interpolates_from_texel_origins() -> Result<()> {
        let mut tex = EditableTexture2D::from_image(
            TextureAsset {
                width: 4,
                height: 1,
                rgba: [0, 64, 128, 255]
                    .into_iter()
                    .flat_map(|x| [x, 0, 0, 255])
                    .collect(),
            },
            false,
        )?;
        for mode in [
            PixelWrap::Clamp,
            PixelWrap::Repeat,
            PixelWrap::Mirror,
            PixelWrap::MirrorOnce,
        ] {
            tex.wrap = [mode; 2];
            assert!((tex.bilinear(0, Vec2::new(0.125, 0.))?.x - 32. / 255.).abs() < 1e-6);
            assert_eq!(tex.bilinear(0, Vec2::ZERO)?.x, 0.);
            let repeat = matches!(mode, PixelWrap::Repeat);
            assert_eq!(
                tex.get_pixel(0, IVec2::new(-1, 0))?.x,
                if repeat { 1. } else { 0. }
            );
            assert_eq!(
                tex.bilinear(0, Vec2::new(-0.125, 0.))?.x,
                if repeat { 0.5 } else { 0. }
            );
        }
        Ok(())
    }
    #[test]
    fn editing_preserves_row_order_wrap_and_independent_mips() -> Result<()> {
        let image = TextureAsset {
            width: 3,
            height: 2,
            rgba: [1, 2, 3, 4, 5, 6]
                .into_iter()
                .flat_map(|x| [x, 0, 0, 255])
                .collect(),
        };
        let mut tex = EditableTexture2D::from_image(image, true)?;
        assert_eq!(tex.mip_count(), 2);
        assert_eq!(tex.pixel_data::<[u8; 4]>(1)?[0], [4, 0, 0, 255]);
        assert_eq!(tex.pixels32(0, [0, 0], [1, 1])?, [[4, 0, 0, 255]]);
        tex.wrap = [PixelWrap::Mirror, PixelWrap::Clamp];
        assert_eq!(
            tex.get_pixel(0, IVec2::new(-1, -55))?,
            tex.get_pixel(0, IVec2::ZERO)?
        );
        tex.set_pixel(0, IVec2::ZERO, Vec4::ONE)?;
        assert_eq!(tex.bilinear(0, Vec2::ZERO)?, Vec4::ONE);
        tex.set_pixel_data(1, &[[0u8; 4], [99u8; 4]], 1)?;
        assert!(tex.set_pixel_data(1, &[1u8], 0).is_err());
        assert_eq!(tex.pixel_data::<[u8; 4]>(1)?, &[[99; 4]]);
        let mut sprite = super::super::SpriteTexture::Missing;
        tex.apply(&mut sprite, false, true)?;
        assert!(!tex.is_readable());
        assert_eq!(tex.mip_count(), 2);
        assert_eq!(tex.dimensions(1)?, [1, 1]);
        assert!(tex.rebuild_mips().is_err());
        assert!(tex.pixel_data::<u8>(0).is_err());
        assert_eq!(sprite.mip_levels()[0].get_pixel(0, 0), Some([99; 4]));
        let Some(asset) = sprite.image() else {
            panic!("missing image")
        };
        assert_eq!(asset.get_pixel(0, 1), Some([255; 4]));
        Ok(())
    }
}

impl EditableTexture2D {
    pub fn pixel_data_mut<T: Pod>(&mut self, mip: usize) -> Result<&mut [T]> {
        let size = std::mem::size_of::<T>();
        ensure!(size > 0, "Zero-sized pixel element");
        let bytes = self.raw_mip_mut(mip)?;
        if bytes.len() < size {
            return Ok(&mut []);
        }
        let length = bytes.len() / size * size;
        bytemuck::try_cast_slice_mut(&mut bytes[..length])
            .map_err(|e| anyhow::anyhow!("Incompatible pixel layout: {e}"))
    }

    /// Copy from a linear viewport readback without converting through RGBA8.
    /// Both origins are measured from the lower left.
    pub fn read_pixels_from_texture(
        &mut self,
        frame: &Self,
        source: [u32; 2],
        size: [u32; 2],
        destination: [u32; 2],
        update_mips: bool,
    ) -> Result<()> {
        let pixels = frame.pixels(0, source, size)?;
        self.set_pixels(0, destination, size, &pixels)?;
        if update_mips && self.levels.len() > 1 {
            self.rebuild_mips()?;
        }
        Ok(())
    }

    /// Copy the specified lower-left-origin rectangle of a GPU readback to mip zero.
    pub fn read_pixels(
        &mut self,
        frame: &TextureAsset,
        source: [u32; 2],
        size: [u32; 2],
        destination: [u32; 2],
        update_mips: bool,
    ) -> Result<()> {
        let [x, y] = source;
        let [w, h] = size;
        ensure!(
            y <= frame.height && h <= frame.height - y,
            "Source rectangle outside frame"
        );
        let mut pixels = frame.get_pixels32([x, frame.height - y - h], size)?;
        if w > 0 {
            let stride = w as usize;
            for row in 0..h as usize / 2 {
                let (top, bottom) = pixels.split_at_mut((h as usize - row - 1) * stride);
                top[row * stride..(row + 1) * stride].swap_with_slice(&mut bottom[..stride]);
            }
        }
        self.set_pixels32(0, destination, size, &pixels)?;
        if update_mips && self.levels.len() > 1 {
            self.rebuild_mips()?;
        }
        Ok(())
    }
}
#[cfg(test)]
mod read_tests {
    use super::*;
    #[test]
    fn read_pixels_crops_flips_and_preserves_other_texels() -> Result<()> {
        let frame = TextureAsset {
            width: 3,
            height: 3,
            rgba: (0..9).flat_map(|x| [x, 0, 0, 255]).collect(),
        };
        let mut image = EditableTexture2D::from_image(
            TextureAsset {
                width: 2,
                height: 3,
                rgba: vec![0; 24],
            },
            true,
        )?;
        image.read_pixels(&frame, [1, 0], [2, 2], [0, 1], true)?;
        let p = image.pixel_data::<[u8; 4]>(0)?;
        assert_eq!(
            p.iter().map(|p| p[0]).collect::<Vec<_>>(),
            [0, 0, 7, 8, 4, 5]
        );
        image.pixel_data_mut::<[u8; 4]>(0)?[0] = [11; 4];
        assert!(image
            .read_pixels(&frame, [1, 1], [2, 2], [1, 1], false)
            .is_err());
        assert_eq!(image.pixel_data::<[u8; 4]>(0)?[0], [11; 4]);
        Ok(())
    }
}
