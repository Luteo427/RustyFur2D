use super::*;

// CRN stores big-endian fields and a variable-length directory after the palettes.
const DIRECTORY: usize = 70;

pub(super) struct Archive {
    data: Vec<u8>,
    length: usize,
    ranges: Vec<std::ops::Range<usize>>,
    dirty: bool,
}

impl Archive {
    fn new(input: &[u8], levels: &[EditableMip], kind: CrunchFormat) -> Result<Self> {
        let block_bytes = match kind {
            CrunchFormat::Dxt1 | CrunchFormat::EtcRgb4 => 8,
            _ => 16,
        };
        let mut end = 0;
        let mut ranges = Vec::with_capacity(levels.len());
        for level in levels {
            let start = end;
            end +=
                level.width.div_ceil(4) as usize * level.height.div_ceil(4) as usize * block_bytes;
            ranges.push(start..end);
        }
        // Unity reports the decompressed block count even when the file is
        // shorter. Never expose uninitialized bytes beyond the archive.
        let mut data = Vec::new();
        data.try_reserve_exact(end.max(input.len()))?;
        data.extend_from_slice(input);
        data.resize(end.max(input.len()), 0);
        Ok(Self {
            data,
            length: input.len(),
            ranges,
            dirty: false,
        })
    }

    pub(super) fn level(&self, mip: usize) -> &[u8] {
        &self.data[self.ranges[mip].clone()]
    }

    pub(super) fn level_mut(&mut self, mip: usize) -> &mut [u8] {
        self.dirty = true;
        &mut self.data[self.ranges[mip].clone()]
    }
}

fn checksum(data: &[u8]) -> u16 {
    let mut crc = u16::MAX;
    for &byte in data {
        let x = (crc >> 8) ^ u16::from(byte);
        let x = x ^ (x >> 4);
        crc = (crc << 8) ^ (x << 12) ^ (x << 5) ^ x;
    }
    !crc
}

impl EditableTexture2D {
    /// Decode a single-face Unity Crunch archive, preserving its authored mip chain.
    /// Raw mip views address the archive bytes, not the decoded colors.
    /// Apply(true, ..) does not regenerate compressed mips.
    pub fn from_unity_crunch(data: &[u8]) -> Result<Self> {
        ensure!(
            data.len() >= DIRECTORY + 4 && data.starts_with(b"Hx"),
            "Invalid Crunch header"
        );
        let field = |i| u16::from_be_bytes([data[i], data[i + 1]]);
        let long = |i| u32::from_be_bytes(data[i..i + 4].try_into().unwrap()) as usize;
        let short = |i| u32::from_be_bytes([0, data[i], data[i + 1], data[i + 2]]) as usize;
        let header = usize::from(field(2));
        let count = usize::from(data[16]);
        let width = field(12);
        let height = field(14);
        ensure!(
            width > 0 && height > 0 && data[17] == 1,
            "Expected a 2D Crunch texture"
        );
        ensure!(
            (1..=width.max(height).ilog2() as usize + 1).contains(&count),
            "Invalid mip count"
        );
        ensure!(
            header >= DIRECTORY + 4 * count && header <= data.len() && long(6) == data.len(),
            "Invalid Crunch directory size"
        );
        ensure!(
            checksum(&data[6..header]) == field(4) && checksum(&data[header..]) == field(10),
            "Crunch checksum mismatch"
        );
        let kind = match data[18] {
            0 => CrunchFormat::Dxt1,
            2 => CrunchFormat::Dxt5,
            10 | 13 => CrunchFormat::EtcRgb4,
            12 | 14 => CrunchFormat::Etc2Rgba8,
            _ => anyhow::bail!("Unsupported Crunch format"),
        };
        let first = long(DIRECTORY);
        for i in [33, 41, 49, 57] {
            if field(i + 6) != 0 {
                ensure!(
                    short(i) >= header && short(i + 3) > 0 && short(i) + short(i + 3) <= first,
                    "Invalid Crunch palette"
                );
            }
        }
        ensure!(
            short(67) >= header && field(65) != 0 && short(67) + usize::from(field(65)) <= first,
            "Invalid Crunch tables"
        );
        let mut offsets: Vec<_> = (0..count).map(|i| long(DIRECTORY + 4 * i)).collect();
        offsets.push(data.len());
        ensure!(
            offsets.windows(2).all(|p| p[0] < p[1]),
            "Invalid Crunch mip offsets"
        );

        let mut levels = Vec::with_capacity(count);
        let mut scratch = data.to_vec();
        for mip in 0..count {
            let w = (width >> mip).max(1);
            let h = (height >> mip).max(1);
            // The decoder exposes level zero only. Rebase the directory, keeping
            // shared tables and absolute offsets intact. Crunch codes 2x2 groups
            // of 4x4 blocks, including the padding of the final partial group.
            let pw = w
                .checked_next_multiple_of(8)
                .context("Crunch width overflow")?;
            let ph = h
                .checked_next_multiple_of(8)
                .context("Crunch height overflow")?;
            scratch[12..14].copy_from_slice(&pw.to_be_bytes());
            scratch[14..16].copy_from_slice(&ph.to_be_bytes());
            scratch[16] = (count - mip) as u8;
            scratch[DIRECTORY..DIRECTORY + 4 * (count - mip)]
                .copy_from_slice(&data[DIRECTORY + 4 * mip..DIRECTORY + 4 * count]);
            let stride = usize::from(pw);
            let size = stride * usize::from(ph);
            ensure!(
                size <= 16384 * 16384,
                "Crunch level exceeds the renderer texture budget"
            );
            let mut decoded = Vec::new();
            decoded.try_reserve_exact(size)?;
            decoded.resize(size, 0u32);
            std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                texture2ddecoder::decode_unity_crunch(
                    &scratch,
                    stride,
                    usize::from(ph),
                    &mut decoded,
                )
            }))
            .map_err(|_| anyhow::anyhow!("Malformed Crunch stream at mip {mip}"))?
            .map_err(|error| anyhow::anyhow!("Crunch mip {mip}: {error}"))?;
            let mut level = EditableMip::new(w.into(), h.into(), EditablePixelFormat::Rgba32)?;
            let width = usize::from(w);
            let tail = width % 4;
            let packed_edge = width > 4
                && tail != 0
                && matches!(kind, CrunchFormat::EtcRgb4 | CrunchFormat::Etc2Rgba8);
            for (y, dst) in level.bytes.chunks_exact_mut(width * 4).enumerate() {
                for (x, pixel) in dst.chunks_exact_mut(4).enumerate() {
                    // Unity's ETC transcoder consumes the final partial block
                    // as a compact stream with 'tail' pixels on each row.
                    let index = if packed_edge && x >= width - tail {
                        let k = (y % 4) * tail + (x - (width - tail));
                        (y / 4 * 4 + k / 4) * stride + width - tail + k % 4
                    } else {
                        y * stride + x
                    };
                    let packed = decoded[index];
                    let [b, g, r, a] = packed.to_le_bytes();
                    pixel.copy_from_slice(&[r, g, b, a]);
                }
            }
            levels.push(level);
        }
        Ok(Self {
            archive: Some(Archive::new(data, &levels, kind)?),
            levels,
            format: EditablePixelFormat::Crunch(kind),
            readable: true,
            wrap: [PixelWrap::Repeat; 2],
        })
    }

    /// Original-length bytes, excluding the padding of the typed mip views.
    pub fn crunch_archive(&self) -> Option<&[u8]> {
        self.archive.as_ref().map(|a| &a.data[..a.length])
    }

    pub(super) fn updated_archive(&self) -> Result<Option<Self>> {
        let Some(a) = self.archive.as_ref().filter(|a| a.dirty) else {
            return Ok(None);
        };
        let replacement = Self::from_unity_crunch(&a.data[..a.length])?;
        ensure!(
            replacement.format == self.format
                && replacement.mip_count() == self.mip_count()
                && replacement.dimensions(0)? == self.dimensions(0)?,
            "Crunch layout changed"
        );
        Ok(Some(replacement))
    }

    pub(super) fn refresh_archive(&mut self) -> Result<()> {
        if let Some(replacement) = self.updated_archive()? {
            self.levels = replacement.levels;
            if let Some(a) = &mut self.archive {
                a.dirty = false;
            }
        }
        Ok(())
    }
}
