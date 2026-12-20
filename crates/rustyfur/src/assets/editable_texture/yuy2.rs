use super::*;

impl EditableMip {
    // YUY2 shares chroma between horizontal neighbors. The raw view retains
    // Unity's four bytes per texel capacity, but the video planes occupy
    // only the packed prefix. An odd last pixel uses the first luma of a pair.
    fn yuy2_stride(&self) -> usize {
        self.width.div_ceil(2) as usize * 4
    }

    pub(super) fn yuy2_rgba(&self, x: u32, y: u32) -> [u8; 4] {
        let offset = y as usize * self.yuy2_stride() + (x / 2) as usize * 4;
        let pair = &self.bytes[offset..offset + 4];
        let luma = i32::from(pair[(x as usize % 2) * 2]) - 16;
        let u = i32::from(pair[1]) - 128;
        let v = i32::from(pair[3]) - 128;
        // BT.601 video range, rounded to the closest 8-bit channel.
        let channel = |chroma: i32| ((298 * luma + chroma + 128) >> 8).clamp(0, 255) as u8;
        [
            channel(409 * v),
            channel(-100 * u - 208 * v),
            channel(516 * u),
            255,
        ]
    }
}

impl EditableTexture2D {
    /// Upload bottom-up Y0 U Y1 V pairs, allowing padding at the end of each
    /// input row. Supply one complete final pair for odd widths.
    pub fn set_yuy2_rows(&mut self, mip: usize, source: &[u8], pitch: usize) -> Result<()> {
        ensure!(self.format == EditablePixelFormat::Yuy2, "Expected YUY2");
        let level = self.level_mut(mip)?;
        let stride = level.yuy2_stride();
        let rows = level.height as usize;
        ensure!(pitch >= stride, "YUY2 source pitch is too small");
        let required = (rows - 1)
            .checked_mul(pitch)
            .and_then(|n| n.checked_add(stride))
            .context("YUY2 source size overflow")?;
        ensure!(required <= source.len(), "Incomplete YUY2 source");
        let data = &mut level.bytes[..stride * rows];
        for (dst, src) in data.chunks_exact_mut(stride).zip(source.chunks(pitch)) {
            dst.copy_from_slice(&src[..stride]);
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn video_pairs_survive_crop_padding_republication_and_cpu_release() -> Result<()> {
        let mut t = EditableTexture2D::new(3, 2, EditablePixelFormat::Yuy2, true)?;
        let input = [
            16, 128, 235, 128, 81, 90, 81, 240, 9, 10, 41, 240, 41, 110, 145, 54, 145, 34,
        ];
        t.set_yuy2_rows(0, &input, 10)?;
        t.set_yuy2_rows(1, &[235, 128, 16, 128], 4)?;
        let prior = t.pixel_data::<u8>(0)?.to_vec();
        assert!(t.set_yuy2_rows(0, &input[..17], 10).is_err());
        assert!(t.set_yuy2_rows(0, &input, usize::MAX).is_err());
        assert_eq!(t.pixel_data::<u8>(0)?, prior);
        assert_eq!(t.get_pixel(0, IVec2::ZERO)?, Vec4::W);
        assert_eq!(t.get_pixel(0, IVec2::X)?, Vec4::ONE);
        let mid = t.bilinear(0, Vec2::new(1. / 6., 0.))?;
        assert!(mid.abs_diff_eq(Vec4::new(0.5, 0.5, 0.5, 1.), 1e-6));
        let mut sprite = super::super::super::SpriteTexture::Missing;
        t.apply(&mut sprite, true, false)?;
        let image = sprite.image().unwrap();
        assert_eq!(image.get_pixel(0, 0), Some([0, 0, 255, 255]));
        assert_eq!(image.get_pixel(2, 1), Some([255, 0, 0, 255]));
        assert_eq!(image.get_pixel(2, 0), Some([0, 255, 1, 255]));
        assert_eq!(sprite.mip_levels()[0].rgba, [255; 4]);
        t.pixel_data_mut::<u8>(0)?[0] = 235;
        t.apply(&mut sprite, false, true)?;
        assert_eq!(sprite.image().unwrap().get_pixel(0, 1), Some([255; 4]));
        assert!(t.set_yuy2_rows(0, &input, 10).is_err());
        Ok(())
    }
}
