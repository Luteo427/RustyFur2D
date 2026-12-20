//! Interleaved float PCM clips, including generated block sources.
use super::{AudioClip2D, decode};
use anyhow::{Context, Result, ensure};
use rodio::Source;
use std::{
    path::{Path, PathBuf},
    sync::{Arc, RwLock},
    time::Duration,
};

pub type PcmReader2D = Arc<dyn Fn(usize, &mut [f32]) + Send + Sync>;
pub type PcmPosition2D = Arc<dyn Fn(usize) + Send + Sync>;
#[derive(Clone)]
enum Backing {
    Generated(Option<PcmReader2D>),
    File(PathBuf),
}

#[derive(Clone)]
pub struct PcmClip2D {
    pub name: String,
    frames: usize,
    channels: u16,
    rate: u32,
    streaming: bool,
    backing: Backing,
    position: Option<PcmPosition2D>,
    data: Arc<RwLock<Option<Vec<f32>>>>,
}
impl PcmClip2D {
    pub fn create(
        name: impl Into<String>,
        frames: usize,
        channels: u16,
        rate: u32,
        streaming: bool,
        reader: Option<PcmReader2D>,
        position: Option<PcmPosition2D>,
    ) -> Result<Self> {
        ensure!(
            frames > 0
                && channels > 0
                && rate > 0
                && frames.checked_mul(usize::from(channels)).is_some(),
            "Invalid PCM dimensions"
        );
        let clip = Self {
            name: name.into(),
            frames,
            channels,
            rate,
            streaming,
            backing: Backing::Generated(reader),
            position,
            data: Default::default(),
        };
        if !streaming {
            clip.load()?;
        }
        Ok(clip)
    }
    pub fn from_asset(clip: &AudioClip2D, root: &Path) -> Result<Self> {
        let path = clip.path_in(root)?;
        let decoder = decode(&path)?;
        let channels = decoder.channels();
        let rate = decoder.sample_rate();
        let data: Vec<f32> = decoder.convert_samples().collect();
        ensure!(
            channels > 0 && !data.is_empty() && data.len() % usize::from(channels) == 0,
            "Invalid decoded PCM"
        );
        Ok(Self {
            name: clip.as_str().into(),
            frames: data.len() / usize::from(channels),
            channels,
            rate,
            streaming: false,
            backing: Backing::File(path),
            position: None,
            data: Arc::new(RwLock::new(Some(data))),
        })
    }
    pub fn frames(&self) -> usize {
        self.frames
    }
    pub fn channels(&self) -> u16 {
        self.channels
    }
    pub fn sample_rate(&self) -> u32 {
        self.rate
    }
    pub fn unload(&self) -> bool {
        self.data.write().expect("PCM storage").take().is_some()
    }
    pub fn load(&self) -> Result<()> {
        if self.streaming || self.data.read().expect("PCM storage").is_some() {
            return Ok(());
        }
        let len = self.frames * usize::from(self.channels);
        let samples = match &self.backing {
            Backing::Generated(reader) => {
                let mut samples = Vec::new();
                samples.try_reserve_exact(len)?;
                samples.resize(len, 0.0);
                if let Some(read) = reader {
                    read(0, &mut samples);
                }
                samples
            }
            Backing::File(path) => {
                let decoder = decode(path)?;
                ensure!(
                    decoder.channels() == self.channels && decoder.sample_rate() == self.rate,
                    "Audio format changed"
                );
                let samples: Vec<_> = decoder.convert_samples().collect();
                ensure!(samples.len() == len, "Audio length changed");
                samples
            }
        };
        self.data
            .write()
            .expect("PCM storage")
            .get_or_insert(samples);
        Ok(())
    }
    pub fn get_data(&self, frame_offset: usize, output: &mut [f32]) -> Result<()> {
        ensure!(frame_offset < self.frames, "Frame outside clip");
        let guard = self.data.read().expect("PCM storage");
        let data = guard.as_ref().context("Buffered clip is not loaded")?;
        let mut i = frame_offset * usize::from(self.channels);
        for dst in output {
            *dst = data[i];
            i += 1;
            if i == data.len() {
                i = 0;
            }
        }
        Ok(())
    }
    pub fn set_data(&self, frame_offset: usize, input: &[f32]) -> Result<()> {
        ensure!(
            frame_offset < self.frames && input.iter().all(|s| s.is_finite()),
            "Invalid frame or sample"
        );
        let mut guard = self.data.write().expect("PCM storage");
        let data = guard.as_mut().context("Buffered clip is not loaded")?;
        let mut i = frame_offset * usize::from(self.channels);
        for &src in input {
            data[i] = src;
            i += 1;
            if i == data.len() {
                i = 0;
            }
        }
        Ok(())
    }
    pub fn source(&self, looping: bool) -> PcmSource2D {
        PcmSource2D {
            clip: self.clone(),
            frame: 0,
            looping,
            block: Vec::new(),
            cursor: 0,
        }
    }
}
pub struct PcmSource2D {
    clip: PcmClip2D,
    frame: usize,
    looping: bool,
    block: Vec<f32>,
    cursor: usize,
}
impl PcmSource2D {
    pub fn seek_frame(&mut self, frame: usize) -> Result<()> {
        ensure!(frame <= self.clip.frames, "Frame outside clip");
        self.frame = frame;
        self.block.clear();
        self.cursor = 0;
        if let Some(notify) = &self.clip.position {
            notify(frame);
        }
        Ok(())
    }
    fn refill(&mut self) -> Option<()> {
        if self.frame == self.clip.frames {
            if !self.looping {
                return None;
            }
            self.seek_frame(0).ok()?;
        }
        let count = (self.clip.frames - self.frame).min(256);
        self.block
            .resize(count * usize::from(self.clip.channels), 0.0);
        if self.clip.streaming {
            self.block.fill(0.0);
            if let Backing::Generated(Some(reader)) = &self.clip.backing {
                reader(self.frame, &mut self.block);
            }
        } else {
            if self.clip.get_data(self.frame, &mut self.block).is_err() {
                self.block.clear();
                self.cursor = 0;
                return None;
            }
        }
        self.frame += count;
        self.cursor = 0;
        Some(())
    }
}
impl Iterator for PcmSource2D {
    type Item = f32;
    fn next(&mut self) -> Option<f32> {
        if self.cursor == self.block.len() {
            self.refill()?;
        }
        let value = self.block[self.cursor];
        self.cursor += 1;
        Some(value)
    }
}
impl Source for PcmSource2D {
    fn current_frame_len(&self) -> Option<usize> {
        None
    }
    fn channels(&self) -> u16 {
        self.clip.channels
    }
    fn sample_rate(&self) -> u32 {
        self.clip.rate
    }
    fn total_duration(&self) -> Option<Duration> {
        if self.looping {
            None
        } else {
            Duration::try_from_secs_f64(self.clip.frames as f64 / f64::from(self.clip.rate)).ok()
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn interleaved_reads_wrap_in_frames_and_seek_restarts_the_callback() -> Result<()> {
        let clip = PcmClip2D::create("stereo", 3, 2, 48000, false, None, None)?;
        clip.set_data(2, &[5., 6., 1., 2., 3., 4.])?;
        let mut buf = [0.; 4];
        clip.get_data(2, &mut buf)?;
        assert_eq!(buf, [5., 6., 1., 2.]);
        assert_eq!(
            clip.source(false).collect::<Vec<_>>(),
            [1., 2., 3., 4., 5., 6.]
        );
        assert!(clip.unload());
        assert!(clip.get_data(0, &mut buf).is_err());
        clip.load()?;
        clip.get_data(0, &mut buf)?;
        assert_eq!(buf, [0.; 4]);
        let count = Arc::new(std::sync::atomic::AtomicUsize::new(0));
        let c = count.clone();
        let stream = PcmClip2D::create(
            "stream",
            3,
            1,
            48000,
            true,
            Some(Arc::new(|start, out| {
                for (i, v) in out.iter_mut().enumerate() {
                    *v = (start + i) as f32;
                }
            })),
            Some(Arc::new(move |_| {
                c.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            })),
        )?;
        let mut voice = stream.source(true);
        voice.seek_frame(1)?;
        assert_eq!(voice.take(4).collect::<Vec<_>>(), [1., 2., 0., 1.]);
        assert_eq!(count.load(std::sync::atomic::Ordering::Relaxed), 2);
        Ok(())
    }
}
