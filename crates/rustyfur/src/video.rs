use crate::{
    assets::{valid_asset_path, SpriteTexture, TextureAsset},
    audio::{AudioGroup2D, AudioMixer2D, AudioSystem2D, MediaVoice},
    components::Sprite,
};
use anyhow::{ensure, Context, Result};
use hecs::{Entity, World};
use serde::{Deserialize, Serialize};
use std::{
    collections::HashMap,
    io::Read,
    path::{Path, PathBuf},
    process::{Child, Command, Stdio},
    sync::{mpsc, Arc},
};
mod soundtrack;

const MAX_STREAMS: usize = 4;
pub(crate) struct VideoFrame2D;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct VideoPlayer2D {
    pub clip: String,
    pub width: u16,
    pub height: u16,
    pub fps: u8,
    pub autoplay: bool,
    pub looping: bool,
}

impl Default for VideoPlayer2D {
    fn default() -> Self {
        Self {
            clip: String::new(),
            width: 640,
            height: 360,
            fps: 30,
            autoplay: true,
            looping: false,
        }
    }
}

impl VideoPlayer2D {
    pub(crate) fn valid(&self) -> bool {
        (self.clip.is_empty()
            || (valid_asset_path(&self.clip) && Self::is_video(Path::new(&self.clip))))
            && (16..=1920).contains(&self.width)
            && (16..=1080).contains(&self.height)
            && (1..=60).contains(&self.fps)
    }

    pub fn is_video(path: &Path) -> bool {
        path.extension().is_some_and(|ext| {
            ["mp4", "webm", "mkv", "mov", "avi", "gif"]
                .iter()
                .any(|video| ext.eq_ignore_ascii_case(video))
        })
    }

    pub fn clip_path(&self, root: &Path) -> Result<PathBuf> {
        ensure!(
            self.valid() && !self.clip.is_empty(),
            "Choose a local video inside Assets"
        );
        let root = root.canonicalize()?;
        let path = root.join(&self.clip).canonicalize()?;
        ensure!(
            path.starts_with(&root) && path.is_file(),
            "Video is outside Assets or missing"
        );
        Ok(path)
    }
}

pub struct VideoPlayback2D {
    revision: u64,
    requested: bool,
    start: f32,
}

impl VideoPlayback2D {
    pub fn new(autoplay: bool) -> Self {
        Self {
            revision: 0,
            requested: autoplay,
            start: 0.0,
        }
    }

    pub fn play_from(&mut self, seconds: f32) {
        self.revision = self.revision.wrapping_add(1);
        self.requested = true;
        self.start = if seconds.is_finite() {
            seconds.max(0.0)
        } else {
            0.0
        };
    }

    pub fn stop(&mut self) {
        self.revision = self.revision.wrapping_add(1);
        self.requested = false;
    }
}

#[derive(Default)]
pub struct VideoSystem2D {
    slots: HashMap<Entity, Slot>,
}

struct Slot {
    revision: u64,
    decoder: Option<FrameDecoder>,
    original: Option<SpriteTexture>,
    elapsed: f32,
    produced: bool,
    soundtrack: Option<soundtrack::Decoder>,
    voice: Option<MediaVoice>,
}

impl VideoSystem2D {
    pub fn set_audio_paused(&self, paused: bool) {
        for voice in self.slots.values().filter_map(|slot| slot.voice.as_ref()) {
            voice.set_paused(paused);
        }
    }
    pub fn stop(&mut self, world: &mut World) {
        for (entity, slot) in self.slots.drain() {
            restore(world, entity, slot.original);
        }
    }

    pub fn update(&mut self, world: &mut World, root: &Path, dt: f32) {
        self.advance(world, root, dt, None);
    }

    pub fn update_with_audio(
        &mut self,
        world: &mut World,
        root: &Path,
        dt: f32,
        audio: &mut AudioSystem2D,
        mixer: &AudioMixer2D,
    ) {
        self.advance(world, root, dt, Some((audio, mixer)));
    }

    fn advance(
        &mut self,
        world: &mut World,
        root: &Path,
        dt: f32,
        mut audio: Option<(&mut AudioSystem2D, &AudioMixer2D)>,
    ) {
        let old: Vec<_> = self
            .slots
            .keys()
            .copied()
            .filter(|&entity| {
                world.get::<&VideoPlayer2D>(entity).is_err()
                    || world.get::<&VideoPlayback2D>(entity).is_err()
                    || world.get::<&Sprite>(entity).is_err()
            })
            .collect();
        for entity in old {
            if let Some(slot) = self.slots.remove(&entity) {
                restore(world, entity, slot.original);
            }
        }
        let video: Vec<_> = world
            .query::<(&VideoPlayer2D, &VideoPlayback2D, &Sprite)>()
            .iter()
            .map(|(entity, (video, playback, _))| {
                (
                    entity,
                    video.clone(),
                    playback.revision,
                    playback.requested,
                    playback.start,
                )
            })
            .collect();
        let mut active = self
            .slots
            .values()
            .filter(|slot| slot.decoder.is_some())
            .count();
        for (entity, video, revision, requested, start) in video {
            if self
                .slots
                .get(&entity)
                .is_none_or(|slot| slot.revision != revision)
            {
                if let Some(slot) = self.slots.remove(&entity) {
                    active -= usize::from(slot.decoder.is_some());
                    restore(world, entity, slot.original);
                }
                let original = world
                    .get::<&SpriteTexture>(entity)
                    .ok()
                    .map(|texture| (*texture).clone());
                let mut decoder = None;
                let mut soundtrack = None;
                if requested && !video.clip.is_empty() {
                    if active == MAX_STREAMS {
                        log::warn!(
                            "Video Player: only {MAX_STREAMS} streams may run simultaneously"
                        );
                    } else {
                        match video.clip_path(root).and_then(|path| {
                            FrameDecoder::open(&path, &video, start).map(|stream| (stream, path))
                        }) {
                            Ok((stream, path)) => {
                                decoder = Some(stream);
                                active += 1;
                                if audio.is_some() {
                                    soundtrack =
                                        soundtrack::Decoder::open(&path, &video, start).ok();
                                }
                            }
                            Err(error) => log::warn!("Video Player {}: {error:#}", video.clip),
                        }
                    }
                }
                self.slots.insert(
                    entity,
                    Slot {
                        revision,
                        decoder,
                        original,
                        elapsed: f32::from(video.fps).recip(),
                        produced: false,
                        soundtrack,
                        voice: None,
                    },
                );
            }
            let slot = self.slots.get_mut(&entity).expect("Video slot exists");
            if let Some(decoder) = &slot.decoder {
                let interval = f32::from(video.fps).recip();
                slot.elapsed = (slot.elapsed + dt.max(0.0)).min(interval * 4.0);
                let mut latest = None;
                let mut finished = false;
                while slot.elapsed >= interval {
                    match decoder.frames.try_recv() {
                        Ok(frame) => {
                            latest = Some(frame);
                            slot.elapsed -= interval;
                        }
                        Err(mpsc::TryRecvError::Empty) => break,
                        Err(mpsc::TryRecvError::Disconnected) => {
                            finished = true;
                            break;
                        }
                    }
                }
                if let Some(rgba) = latest {
                    slot.produced = true;
                    let texture = TextureAsset {
                        rgba,
                        width: u32::from(video.width),
                        height: u32::from(video.height),
                    };
                    let _ = world.insert(
                        entity,
                        (SpriteTexture::Image(Arc::new(texture)), VideoFrame2D),
                    );
                }
                if finished {
                    if !slot.produced {
                        log::warn!("Video Player: {} produced no video frames", video.clip);
                    }
                    slot.decoder = None;
                    active -= 1;
                }
            }
            if let Some((audio, mixer)) = audio.as_mut() {
                if slot.produced && slot.voice.is_none() {
                    if let Some(decoder) = &mut slot.soundtrack {
                        if let Some(samples) = decoder.source() {
                            match audio.play_media(samples, mixer) {
                                Ok(Some(voice)) => slot.voice = Some(voice),
                                Ok(None) => slot.soundtrack = None,
                                Err(error) => {
                                    log::warn!("Video Player audio {}: {error:#}", video.clip);
                                    slot.soundtrack = None;
                                }
                            }
                        }
                    }
                }
                if let Some(voice) = &slot.voice {
                    voice.set_paused(false);
                    voice.set_gain(mixer.gain(AudioGroup2D::Music));
                }
            }
        }
    }
}

fn restore(world: &mut World, entity: Entity, texture: Option<SpriteTexture>) {
    let _ = world.remove_one::<VideoFrame2D>(entity);
    if let Some(texture) = texture {
        let _ = world.insert_one(entity, texture);
    } else {
        let _ = world.remove_one::<SpriteTexture>(entity);
    }
}

struct FrameDecoder {
    child: Child,
    frames: mpsc::Receiver<Vec<u8>>,
}

impl FrameDecoder {
    fn open(path: &Path, video: &VideoPlayer2D, start: f32) -> Result<Self> {
        let mut command = decoder_command(path, video, start);
        let filter = format!(
            "scale={}:{}:force_original_aspect_ratio=decrease,pad={}:{}:(ow-iw)/2:(oh-ih)/2,fps={}",
            video.width, video.height, video.width, video.height, video.fps,
        );
        let mut child = command
            .args([
                "-map", "0:v:0", "-an", "-sn", "-dn", "-vf", &filter, "-threads", "1", "-pix_fmt",
                "rgba", "-f", "rawvideo", "pipe:1",
            ])
            .stdin(Stdio::null())
            .stderr(Stdio::null())
            .stdout(Stdio::piped())
            .spawn()
            .context("Starting FFmpeg. Put ffmpeg in PATH or set RUSTYFUR_FFMPEG")?;
        let mut output = child.stdout.take().context("Opening FFmpeg video output")?;
        let (producer, frames) = mpsc::sync_channel(2);
        let length = usize::from(video.width) * usize::from(video.height) * 4;
        std::thread::spawn(move || loop {
            let mut frame = vec![0; length];
            if output.read_exact(&mut frame).is_err() || producer.send(frame).is_err() {
                break;
            }
        });
        Ok(Self { child, frames })
    }
}

fn decoder_command(path: &Path, video: &VideoPlayer2D, start: f32) -> Command {
    let program = std::env::var_os("RUSTYFUR_FFMPEG").unwrap_or_else(|| "ffmpeg".into());
    let mut command = Command::new(program);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        command.creation_flags(0x0800_0000);
    }
    command.args([
        "-hide_banner",
        "-nostdin",
        "-loglevel",
        "error",
        "-protocol_whitelist",
        "file,pipe",
        "-threads",
        "1",
        "-filter_threads",
        "1",
    ]);
    if video.looping {
        command.args(["-stream_loop", "-1"]);
    }
    if start > 0.0 {
        command.args(["-ss", &start.to_string()]);
    }
    command.arg("-i").arg(path);
    command
}

impl Drop for FrameDecoder {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use glam::Vec2;
    use std::{
        thread,
        time::{Duration, Instant},
    };

    #[test]
    #[ignore = "requires a local FFmpeg executable"]
    fn video_player_decodes_frames_and_restores_the_sprite() -> Result<()> {
        let assets = tempfile::tempdir()?;
        let program = std::env::var_os("RUSTYFUR_FFMPEG").unwrap_or_else(|| "ffmpeg".into());
        let output = Command::new(program)
            .args([
                "-nostdin",
                "-v",
                "error",
                "-f",
                "lavfi",
                "-i",
                "color=red:s=32x32:r=12",
                "-f",
                "lavfi",
                "-i",
                "sine=frequency=440:sample_rate=48000",
                "-t",
                "0.5",
                "-c:v",
                "mpeg4",
            ])
            .arg(assets.path().join("clip.mp4"))
            .output()?;
        ensure!(
            output.status.success(),
            "FFmpeg fixture: {}",
            String::from_utf8_lossy(&output.stderr)
        );
        let clip_path = assets.path().join("clip.mp4");
        let mut audio = soundtrack::Decoder::open(&clip_path, &VideoPlayer2D::default(), 0.1)?;
        let audio_limit = Instant::now() + Duration::from_secs(30);
        let samples = loop {
            if let Some(source) = audio.source() {
                break source;
            }
            ensure!(Instant::now() < audio_limit, "No decoded audio samples");
            thread::sleep(Duration::from_millis(10));
        };
        assert!(samples.take(2048).any(|sample| sample.abs() > 0.02));
        let mut world = World::new();
        let entity = world.spawn((
            Sprite::solid(Vec2::ONE, [1.0; 4]),
            VideoPlayer2D {
                clip: "clip.mp4".into(),
                width: 32,
                height: 32,
                fps: 12,
                ..Default::default()
            },
            VideoPlayback2D::new(true),
        ));
        let mut system = VideoSystem2D::default();
        let deadline = Instant::now() + Duration::from_secs(30);
        while world.get::<&VideoFrame2D>(entity).is_err() {
            system.update(&mut world, assets.path(), 0.01);
            ensure!(system.slots.get(&entity).is_some_and(|slot| slot.produced || slot.decoder.is_some()), "Video decoder exited before its first frame");
            ensure!(Instant::now() < deadline, "Timed out waiting for the decoded video frame");
            thread::sleep(Duration::from_millis(10));
        }
        {
            let texture = world.get::<&SpriteTexture>(entity)?;
            let SpriteTexture::Image(frame) = &*texture else {
                panic!("Expected a decoded video frame")
            };
            assert_eq!((frame.width, frame.height), (32, 32));
            assert!(frame.rgba[0] > 200 && frame.rgba[1] < 50 && frame.rgba[2] < 50);
        }
        world.get::<&mut VideoPlayback2D>(entity)?.stop();
        system.update(&mut world, assets.path(), 0.01);
        assert!(world.get::<&VideoFrame2D>(entity).is_err());
        assert!(world.get::<&SpriteTexture>(entity).is_err());
        Ok(())
    }
}
