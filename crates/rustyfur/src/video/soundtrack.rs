use super::{decoder_command, VideoPlayer2D};
use anyhow::{Context, Result};
use rodio::Source;
use std::{
    io::{ErrorKind, Read},
    path::Path,
    process::{Child, Stdio},
    sync::mpsc::{self, Receiver},
    time::Duration,
};

const CHANNELS: u16 = 2;
const SAMPLE_RATE: u32 = 48_000;

pub(super) struct Decoder {
    child: Child,
    blocks: Option<Receiver<Vec<f32>>>,
}

impl Decoder {
    pub(super) fn open(path: &Path, video: &VideoPlayer2D, start: f32) -> Result<Self> {
        let mut child = decoder_command(path, video, start)
            .args([
                "-map",
                "0:a:0",
                "-vn",
                "-sn",
                "-dn",
                "-ac",
                "2",
                "-ar",
                "48000",
                "-c:a",
                "pcm_f32le",
                "-f",
                "f32le",
                "pipe:1",
            ])
            .stdin(Stdio::null())
            .stderr(Stdio::null())
            .stdout(Stdio::piped())
            .spawn()?;
        let mut pipe = child
            .stdout
            .take()
            .context("Opening FFmpeg soundtrack output")?;
        let (producer, blocks) = mpsc::sync_channel(8);
        std::thread::spawn(move || {
            const BYTES_PER_BLOCK: usize = 2048 * 4;
            let mut bytes = [0; BYTES_PER_BLOCK];
            loop {
                let mut length = 0;
                while length < bytes.len() {
                    match pipe.read(&mut bytes[length..]) {
                        Ok(0) => break,
                        Ok(read) => length += read,
                        Err(error) if error.kind() == ErrorKind::Interrupted => continue,
                        Err(_) => return,
                    }
                }
                if length == 0 {
                    break;
                }
                let block = bytes[..length]
                    .as_chunks::<4>()
                    .0
                    .iter()
                    .map(|bytes| f32::from_le_bytes(*bytes))
                    .collect();
                if producer.send(block).is_err() || length < bytes.len() {
                    break;
                }
            }
        });
        Ok(Self {
            child,
            blocks: Some(blocks),
        })
    }

    pub(super) fn source(&mut self) -> Option<Samples> {
        match self.blocks.as_ref()?.try_recv() {
            Ok(first) => Some(Samples {
                blocks: self.blocks.take()?,
                current: first.into_iter(),
            }),
            Err(mpsc::TryRecvError::Empty) => None,
            Err(mpsc::TryRecvError::Disconnected) => {
                self.blocks = None;
                None
            }
        }
    }
}

impl Drop for Decoder {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

pub(super) struct Samples {
    blocks: Receiver<Vec<f32>>,
    current: std::vec::IntoIter<f32>,
}

impl Iterator for Samples {
    type Item = f32;

    fn next(&mut self) -> Option<f32> {
        if let Some(sample) = self.current.next() {
            return Some(sample);
        }
        match self.blocks.try_recv() {
            Ok(block) => {
                self.current = block.into_iter();
                self.current.next()
            }
            Err(mpsc::TryRecvError::Empty) => Some(0.0),
            Err(mpsc::TryRecvError::Disconnected) => None,
        }
    }
}

impl Source for Samples {
    fn current_frame_len(&self) -> Option<usize> {
        None
    }
    fn channels(&self) -> u16 {
        CHANNELS
    }
    fn sample_rate(&self) -> u32 {
        SAMPLE_RATE
    }
    fn total_duration(&self) -> Option<Duration> {
        None
    }
}
