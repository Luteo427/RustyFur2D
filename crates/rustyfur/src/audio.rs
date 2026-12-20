pub mod controls;
pub mod pcm;
mod snapshot;
use crate::{
    assets::{relative_asset_path, valid_asset_path},
    components::Transform,
};
use anyhow::{Context, Result, ensure};
use glam::{Vec2, Vec3};
use hecs::{Entity, World};
use rodio::{
    Decoder, Device, DeviceTrait, OutputStream, Sink, Source,
    cpal::{self, traits::HostTrait},
    source::ChannelVolume,
};
use serde::{Deserialize, Serialize};
pub use snapshot::{MixerSnapshot2D, MixerTransition2D, MixerTransitionCurve2D};
use std::{
    collections::{HashMap, HashSet},
    fs::{self, File},
    io::{self, BufReader, Write},
    ops::RangeInclusive,
    path::{Path, PathBuf},
    sync::{Arc, Mutex},
    time::Duration,
};

mod compressor;
mod delay;
mod equalizer;
mod filters;
mod limiter;
mod output_mix;
mod source_effects;
use output_mix::{MixInput, VoiceRoute, VoiceSettings};
use source_effects::SourceEffects;

fn sample_peak(samples: &[f32]) -> f32 {
    samples
        .iter()
        .fold(0.0, |peak, sample| peak.max(sample.abs()))
}

fn gain_step(sample_rate: u32, milliseconds: f32) -> f32 {
    -(-1000.0 / (sample_rate as f32 * milliseconds)).exp_m1()
}

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct AudioClip2D(String);

impl AudioClip2D {
    pub fn from_asset_path(root: &Path, path: &Path) -> Result<Self> {
        let clip = Self(relative_asset_path(root, path)?);
        clip.validate()?;
        Ok(clip)
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }

    pub fn is_audio_file(path: &Path) -> bool {
        path.extension().is_some_and(|extension| {
            ["wav", "ogg", "mp3"]
                .into_iter()
                .any(|name| extension.eq_ignore_ascii_case(name))
        })
    }

    pub fn validate(&self) -> Result<()> {
        ensure!(
            valid_asset_path(&self.0) && Self::is_audio_file(Path::new(&self.0)),
            "Expected a WAV, OGG or MP3 path relative to Assets"
        );
        Ok(())
    }

    pub fn path_in(&self, root: &Path) -> Result<PathBuf> {
        self.validate()?;
        let root = root
            .canonicalize()
            .context("Assets folder is unavailable")?;
        let path = root
            .join(&self.0)
            .canonicalize()
            .with_context(|| format!("Missing audio clip {}", self.0))?;
        ensure!(
            path.is_file() && path.starts_with(root),
            "Audio clip is outside Assets or unavailable"
        );
        Ok(path)
    }

    pub fn check(&self, root: &Path) -> Result<()> {
        let path = self.path_in(root)?;
        let mut decoder = decode(&path)?;
        ensure!(
            decoder.next().is_some(),
            "Audio clip has no samples: {}",
            self.0
        );
        Ok(())
    }
}

fn decode(path: &Path) -> Result<Decoder<BufReader<File>>> {
    Decoder::new(BufReader::new(File::open(path)?))
        .with_context(|| format!("Decoding {}", path.display()))
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum AudioGroup2D {
    #[default]
    Master,
    Music,
    Sfx,
    Ui,
    Custom(AudioGroupId),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct AudioGroupId([u8; 16]);

/// Windowed linear sample peaks after source, listener and mixer gain.
/// Master includes the sum of all groups. A value of 1.0 represents 0 dBFS.
pub type AudioMixerPeaks = HashMap<AudioGroup2D, f32>;

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct AudioFilters2D {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub high_pass_hz: Option<f32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub low_pass_hz: Option<f32>,
}

impl AudioFilters2D {
    pub const MIN_HZ: f32 = 20.0;
    pub const MAX_HZ: f32 = 20_000.0;

    fn is_bypassed(&self) -> bool {
        self.high_pass_hz.is_none() && self.low_pass_hz.is_none()
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct AudioEqualizer2D {
    pub enabled: bool,
    pub low_db: f32,
    pub mid_db: f32,
    pub high_db: f32,
}

impl AudioEqualizer2D {
    pub const GAIN_DB: RangeInclusive<f32> = -12.0..=12.0;

    fn has_valid_settings(self) -> bool {
        [self.low_db, self.mid_db, self.high_db]
            .into_iter()
            .all(|gain| Self::GAIN_DB.contains(&gain))
    }

    fn is_default(&self) -> bool {
        *self == Self::default()
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct AudioCompressor2D {
    pub enabled: bool,
    pub threshold_db: f32,
    pub ratio: f32,
    pub attack_ms: f32,
    pub release_ms: f32,
    pub makeup_db: f32,
}

impl Default for AudioCompressor2D {
    fn default() -> Self {
        Self {
            enabled: false,
            threshold_db: -18.0,
            ratio: 4.0,
            attack_ms: 10.0,
            release_ms: 100.0,
            makeup_db: 0.0,
        }
    }
}

impl AudioCompressor2D {
    pub const THRESHOLD_DB: RangeInclusive<f32> = -60.0..=0.0;
    pub const RATIO: RangeInclusive<f32> = 1.0..=20.0;
    pub const ATTACK_MS: RangeInclusive<f32> = 0.1..=100.0;
    pub const RELEASE_MS: RangeInclusive<f32> = 10.0..=1000.0;
    pub const MAKEUP_DB: RangeInclusive<f32> = 0.0..=24.0;

    fn has_valid_settings(self) -> bool {
        Self::THRESHOLD_DB.contains(&self.threshold_db)
            && Self::RATIO.contains(&self.ratio)
            && Self::ATTACK_MS.contains(&self.attack_ms)
            && Self::RELEASE_MS.contains(&self.release_ms)
            && Self::MAKEUP_DB.contains(&self.makeup_db)
    }

    fn is_default(&self) -> bool {
        *self == Self::default()
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct AudioLimiter2D {
    pub enabled: bool,
    pub ceiling_db: f32,
    pub release_ms: f32,
}

impl Default for AudioLimiter2D {
    fn default() -> Self {
        Self {
            enabled: false,
            ceiling_db: -1.0,
            release_ms: 100.0,
        }
    }
}

impl AudioLimiter2D {
    pub const CEILING_DB: RangeInclusive<f32> = -24.0..=0.0;
    pub const RELEASE_MS: RangeInclusive<f32> = 10.0..=1000.0;

    fn has_valid_settings(self) -> bool {
        Self::CEILING_DB.contains(&self.ceiling_db) && Self::RELEASE_MS.contains(&self.release_ms)
    }

    fn is_default(&self) -> bool {
        *self == Self::default()
    }
}

impl AudioGroup2D {
    pub const ALL: [Self; 4] = [Self::Master, Self::Music, Self::Sfx, Self::Ui];

    pub fn name(self) -> &'static str {
        match self {
            Self::Master => "Master",
            Self::Music => "Music",
            Self::Sfx => "SFX",
            Self::Ui => "UI",
            Self::Custom(_) => "Custom",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct AudioMixerChannel2D {
    pub volume: f32,
    pub mute: bool,
    pub solo: bool,
    #[serde(skip_serializing_if = "AudioFilters2D::is_bypassed")]
    pub filters: AudioFilters2D,
    #[serde(skip_serializing_if = "AudioEqualizer2D::is_default")]
    pub equalizer: AudioEqualizer2D,
    #[serde(skip_serializing_if = "AudioCompressor2D::is_default")]
    pub compressor: AudioCompressor2D,
    #[serde(skip_serializing_if = "AudioLimiter2D::is_default")]
    pub limiter: AudioLimiter2D,
}

impl AudioMixerChannel2D {
    /// Unity mixer faders reach +20 dB above unity gain.
    pub const MAX_GAIN: f32 = 10.;
}
impl Default for AudioMixerChannel2D {
    fn default() -> Self {
        Self {
            volume: 1.0,
            mute: false,
            solo: false,
            filters: AudioFilters2D::default(),
            equalizer: AudioEqualizer2D::default(),
            compressor: AudioCompressor2D::default(),
            limiter: AudioLimiter2D::default(),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
struct CustomAudioGroup {
    id: AudioGroupId,
    name: String,
    channel: AudioMixerChannel2D,
    #[serde(default)]
    parent: AudioGroup2D,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
struct MixerAssetId([u64; 2]);

impl Default for MixerAssetId {
    fn default() -> Self {
        use std::{hash::{BuildHasher, RandomState}, sync::{OnceLock,atomic::{AtomicU64, Ordering}}};
        static SESSION: OnceLock<u64> = OnceLock::new();
        static NEXT: AtomicU64 = AtomicU64::new(1);
        let session = *SESSION.get_or_init(|| RandomState::new().hash_one(std::process::id()));
        Self([session, NEXT.fetch_add(1, Ordering::Relaxed)])
    }
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct AudioMixer2D {
    id: MixerAssetId,
    #[serde(default, skip_serializing_if = "std::collections::BTreeMap::is_empty")]
    exposed: std::collections::BTreeMap<String, controls::ExposedMixerControl2D>,
    #[serde(skip)]
    overrides: std::collections::BTreeMap<String, f32>,
    #[serde(default, skip_serializing_if = "std::collections::BTreeMap::is_empty")]
    snapshots: std::collections::BTreeMap<String, MixerSnapshot2D>,
    pub master: AudioMixerChannel2D,
    pub music: AudioMixerChannel2D,
    pub sfx: AudioMixerChannel2D,
    pub ui: AudioMixerChannel2D,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    custom_groups: Vec<CustomAudioGroup>,
}

impl AudioMixer2D {
    pub const FILE_NAME: &str = "audio_mixer.rfmix";

    pub fn snapshot_names(&self) -> impl Iterator<Item = &str> {
        self.snapshots.keys().map(String::as_str)
    }
    pub fn find_snapshot(&self, name: &str) -> Option<&MixerSnapshot2D> {
        self.snapshots.get(name)
    }
    pub fn find_snapshot_mut(&mut self, name: &str) -> Option<&mut MixerSnapshot2D> {
        self.snapshots.get_mut(name)
    }
    pub fn save_snapshot(&mut self, name: impl Into<String>) {
        let name = name.into();
        let mut snapshot = MixerSnapshot2D::capture(self);
        if let Some(previous) = self.snapshots.get_mut(&name) {
            snapshot.curves = std::mem::take(&mut previous.curves);
        }
        self.snapshots.insert(name, snapshot);
    }
    pub fn groups(&self) -> impl Iterator<Item = AudioGroup2D> + '_ {
        AudioGroup2D::ALL.into_iter().chain(
            self.custom_groups
                .iter()
                .map(|group| AudioGroup2D::Custom(group.id)),
        )
    }

    pub fn group_name(&self, group: AudioGroup2D) -> &str {
        match group {
            AudioGroup2D::Custom(id) => self
                .custom_groups
                .iter()
                .find(|group| group.id == id)
                .map_or("Missing group (Master)", |group| group.name.as_str()),
            _ => group.name(),
        }
    }

    pub fn add_group(&mut self, name: &str) -> Result<AudioGroupId> {
        let name = name.trim();
        self.check_group_name(name, None)?;
        let mut bytes = [0; 16];
        getrandom::fill(&mut bytes)
            .map_err(|error| anyhow::anyhow!("Generating audio group ID: {error}"))?;
        let id = AudioGroupId(bytes);
        ensure!(
            self.channel(AudioGroup2D::Custom(id)).is_none(),
            "Duplicate audio group ID"
        );
        self.custom_groups.push(CustomAudioGroup {
            id,
            name: name.to_owned(),
            channel: Default::default(),
            parent: AudioGroup2D::Master,
        });
        Ok(id)
    }

    pub fn rename_group(&mut self, id: AudioGroupId, name: &str) -> Result<()> {
        let name = name.trim();
        self.check_group_name(name, Some(id))?;
        let group = self
            .custom_groups
            .iter_mut()
            .find(|group| group.id == id)
            .context("Audio group no longer exists")?;
        group.name = name.to_owned();
        Ok(())
    }

    pub fn remove_group(&mut self, id: AudioGroupId) {
        let removed = AudioGroup2D::Custom(id);
        let parent = self.parent_group(removed);
        for group in &mut self.custom_groups {
            if group.parent == removed {
                group.parent = parent;
            }
        }
        self.custom_groups.retain(|group| group.id != id);
        for snapshot in self.snapshots.values_mut() {
            snapshot.volumes.remove(&removed);
            snapshot.effects.remove(&removed);
            snapshot.curves.remove(&removed);
        }
        self.exposed.retain(|_, binding| binding.group != removed);
        self.overrides
            .retain(|name, _| self.exposed.contains_key(name));
    }

    pub fn parent_group(&self, group: AudioGroup2D) -> AudioGroup2D {
        match group {
            AudioGroup2D::Custom(id) => self
                .custom_groups
                .iter()
                .find(|group| group.id == id)
                .map_or(AudioGroup2D::Master, |group| group.parent),
            _ => AudioGroup2D::Master,
        }
    }

    pub fn set_group_parent(&mut self, group: AudioGroupId, parent: AudioGroup2D) -> Result<()> {
        let child = AudioGroup2D::Custom(group);
        ensure!(
            self.channel(parent).is_some() && !self.chain(parent).any(|ancestor| ancestor == child),
            "Audio group output must exist and must not create a cycle"
        );
        let entry = self
            .custom_groups
            .iter_mut()
            .find(|entry| entry.id == group)
            .context("Audio group no longer exists")?;
        entry.parent = parent;
        Ok(())
    }

    fn chain(&self, group: AudioGroup2D) -> impl Iterator<Item = AudioGroup2D> + '_ {
        std::iter::successors(Some(group), |&group| {
            (group != AudioGroup2D::Master).then(|| self.parent_group(group))
        })
        .take(self.custom_groups.len() + 2)
    }

    pub(super) fn bus_order(&self) -> Vec<AudioGroup2D> {
        let mut groups: Vec<_> = self
            .groups()
            .filter(|group| *group != AudioGroup2D::Master)
            .collect();
        groups.sort_by_key(|&group| std::cmp::Reverse(self.chain(group).count()));
        groups
    }

    pub(super) fn route_gain(&self, group: AudioGroup2D) -> f32 {
        self.chain(group)
            .filter_map(|group| self.effective_channel(group))
            .map(|channel| if channel.mute { 0.0 } else { channel.volume })
            .product()
    }

    fn check_group_name(&self, name: &str, except: Option<AudioGroupId>) -> Result<()> {
        ensure!(
            !name.is_empty() && name.chars().count() <= 64 && !name.chars().any(char::is_control),
            "Enter an audio group name with 1 to 64 characters"
        );
        let normalized = name.to_lowercase();
        ensure!(
            !AudioGroup2D::ALL
                .iter()
                .any(|group| group.name().to_lowercase() == normalized)
                && !self.custom_groups.iter().any(
                    |group| Some(group.id) != except && group.name.to_lowercase() == normalized
                ),
            "An audio group named {name} already exists"
        );
        Ok(())
    }

    pub fn channel(&self, group: AudioGroup2D) -> Option<&AudioMixerChannel2D> {
        match group {
            AudioGroup2D::Master => Some(&self.master),
            AudioGroup2D::Music => Some(&self.music),
            AudioGroup2D::Sfx => Some(&self.sfx),
            AudioGroup2D::Ui => Some(&self.ui),
            AudioGroup2D::Custom(id) => self
                .custom_groups
                .iter()
                .find(|group| group.id == id)
                .map(|group| &group.channel),
        }
    }

    pub fn channel_mut(&mut self, group: AudioGroup2D) -> Option<&mut AudioMixerChannel2D> {
        match group {
            AudioGroup2D::Master => Some(&mut self.master),
            AudioGroup2D::Music => Some(&mut self.music),
            AudioGroup2D::Sfx => Some(&mut self.sfx),
            AudioGroup2D::Ui => Some(&mut self.ui),
            AudioGroup2D::Custom(id) => self
                .custom_groups
                .iter_mut()
                .find(|group| group.id == id)
                .map(|group| &mut group.channel),
        }
    }

    pub fn gain(&self, group: AudioGroup2D) -> f32 {
        let solo = self
            .groups()
            .filter(|group| *group != AudioGroup2D::Master)
            .any(|group| self.channel(group).is_some_and(|channel| channel.solo));
        if solo
            && !self
                .chain(group)
                .filter(|group| *group != AudioGroup2D::Master)
                .any(|group| self.channel(group).is_some_and(|channel| channel.solo))
        {
            return 0.0;
        }
        self.route_gain(group)
    }

    fn validate(&self) -> Result<()> {
        self.validate_exposed_controls()?;
        let mut ids = HashSet::new();
        for group in &self.custom_groups {
            ensure!(ids.insert(group.id), "Duplicate audio group ID");
            ensure!(
                group.name.trim() == group.name,
                "Audio group names must be trimmed"
            );
            self.check_group_name(&group.name, Some(group.id))?;
            ensure!(
                self.channel(group.parent).is_some()
                    && !self
                        .chain(group.parent)
                        .any(|ancestor| ancestor == AudioGroup2D::Custom(group.id)),
                "Invalid output for audio group {}",
                group.name
            );
        }
        for (name,snapshot) in &self.snapshots {
            ensure!(snapshot.valid() && snapshot.belongs_to(self.id), "Invalid values or owner in snapshot {name}");
            ensure!(snapshot.volumes.keys().chain(snapshot.effects.keys()).chain(snapshot.curves.keys()).all(|group|self.channel(*group).is_some()),"Unknown mixer group in snapshot {name}");
        }
        for group in self.groups() {
            let channel = self.channel(group).expect("Listed mixer group");
            ensure!(
                (0.0..=AudioMixerChannel2D::MAX_GAIN).contains(&channel.volume),
                "Invalid {} mixer volume",
                self.group_name(group),
            );
            for (filter, cutoff) in [
                ("high-pass", channel.filters.high_pass_hz),
                ("low-pass", channel.filters.low_pass_hz),
            ] {
                ensure!(
                    cutoff.is_none_or(
                        |hz| (AudioFilters2D::MIN_HZ..=AudioFilters2D::MAX_HZ).contains(&hz)
                    ),
                    "Invalid {} {filter} cutoff",
                    self.group_name(group),
                );
            }
            ensure!(
                channel.equalizer.has_valid_settings(),
                "Invalid {} equalizer settings",
                self.group_name(group),
            );
            ensure!(
                channel.compressor.has_valid_settings(),
                "Invalid {} compressor settings",
                self.group_name(group),
            );
            ensure!(
                channel.limiter.has_valid_settings(),
                "Invalid {} limiter settings",
                self.group_name(group),
            );
        }
        Ok(())
    }

    pub fn load(root: &Path) -> Result<Self> {
        let path = root.join(Self::FILE_NAME);
        let read = || -> Result<Self> {
            let text = match fs::read_to_string(&path) {
                Ok(text) => text,
                Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(Self::default()),
                Err(error) => return Err(error.into()),
            };
            let mut mixer: Self = ron::from_str(&text)?;
            for snapshot in mixer.snapshots.values_mut() {
                snapshot.adopt_legacy_owner(mixer.id);
            }
            mixer.validate()?;
            Ok(mixer)
        };
        read().with_context(|| format!("Loading {}", path.display()))
    }

    pub fn save(&self, root: &Path) -> Result<()> {
        self.validate()?;
        let path = root.join(Self::FILE_NAME);
        let text = ron::ser::to_string_pretty(self, Default::default())?;
        let mut file = tempfile::NamedTempFile::new_in(root)?;
        file.write_all(text.as_bytes())?;
        file.as_file().sync_all()?;
        file.persist(path)?;
        Ok(())
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct AudioSource2D {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub clip: Option<AudioClip2D>,
    pub group: AudioGroup2D,
    pub volume: f32,
    pub pitch: f32,
    pub play_on_awake: bool,
    pub looped: bool,
    pub spatial: bool,
    pub min_distance: f32,
    pub max_distance: f32,
}

impl Default for AudioSource2D {
    fn default() -> Self {
        Self {
            clip: None,
            group: AudioGroup2D::Master,
            volume: 1.0,
            pitch: 1.0,
            play_on_awake: true,
            looped: false,
            spatial: false,
            min_distance: 1.0,
            max_distance: 16.0,
        }
    }
}

impl AudioSource2D {
    pub fn validate(&self) -> Result<()> {
        if let Some(clip) = &self.clip {
            clip.validate()?;
        }
        ensure!(
            (0.0..=1.0).contains(&self.volume),
            "Invalid Audio Source volume"
        );
        ensure!(
            (0.25..=4.0).contains(&self.pitch),
            "Invalid Audio Source pitch"
        );
        ensure!(
            self.min_distance.is_finite()
                && self.min_distance >= 0.01
                && self.max_distance.is_finite()
                && self.max_distance > self.min_distance,
            "Audio Source maximum distance must exceed its minimum distance"
        );
        Ok(())
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct AudioListener2D {
    pub volume: f32,
    pub priority: i32,
}

impl Default for AudioListener2D {
    fn default() -> Self {
        Self {
            volume: 1.0,
            priority: 0,
        }
    }
}

impl AudioListener2D {
    pub fn validate(&self) -> Result<()> {
        ensure!(
            (0.0..=1.0).contains(&self.volume),
            "Invalid Audio Listener volume"
        );
        Ok(())
    }
}

/// Runtime playback request. Each call to play restarts the source.
pub struct AudioPlayback2D {
    revision: u64,
    requested: bool,
    delay: Duration,
    schedule: [Option<f64>; 2],
    stops: u64,
    shots: Vec<(AudioClip2D, f32)>,
    paused: bool,
}

impl AudioPlayback2D {
    pub fn new(play_on_awake: bool) -> Self {
        Self {
            revision: 0,
            requested: play_on_awake,
            delay: Duration::ZERO,
            schedule: [None; 2],
            stops: 0,
            shots: Vec::new(),
            paused: false,
        }
    }

    pub fn play(&mut self) {
        self.revision = self.revision.wrapping_add(1);
        self.delay = Duration::ZERO;
        self.schedule = [None; 2];
        self.requested = true;
        self.paused = false;
    }

    /// Legacy sample delay uses a 44,100 Hz reference clock regardless of output or clip rate.
    pub fn play_after_samples(&mut self,samples:u64) {
        const RATE:u64=44_100;
        let nanos=((samples%RATE)*1_000_000_000+RATE/2)/RATE;
        self.play_delayed(Duration::new(samples/RATE,nanos as u32));
    }

    /// Absolute seconds on AudioSystem2D's output mixer clock.
    pub fn play_scheduled(&mut self, time: f64) -> Result<()> {
        ensure!(time.is_finite() && time >= 0., "Invalid playback time");
        self.play();
        self.schedule[0] = Some(time);
        Ok(())
    }
    pub fn set_scheduled_start_time(&mut self, time: f64) -> Result<()> {
        ensure!(
            time.is_finite() && time >= 0. && self.schedule[1].is_none_or(|end| time <= end),
            "Invalid playback start"
        );
        self.schedule[0] = Some(time);
        Ok(())
    }
    pub fn set_scheduled_end_time(&mut self, time: f64) -> Result<()> {
        ensure!(
            time.is_finite() && time >= 0. && self.schedule[0].is_none_or(|start| start <= time),
            "Invalid playback end"
        );
        self.schedule[1] = Some(time);
        Ok(())
    }

    pub fn play_delayed(&mut self, delay: Duration) {
        self.play();
        self.delay = delay;
    }

    /// Enqueues an independent, non-looping voice on this source's mixer group.
    pub fn play_one_shot(&mut self, clip: AudioClip2D, volume_scale: f32) -> Result<()> {
        clip.validate()?;
        ensure!(
            volume_scale.is_finite() && volume_scale >= 0.0,
            "Invalid one-shot volume scale"
        );
        self.shots.push((clip, volume_scale));
        Ok(())
    }

    pub fn pause(&mut self) {
        self.paused = true;
    }

    pub fn unpause(&mut self) {
        self.paused = false;
    }

    pub fn stop(&mut self) {
        self.revision = self.revision.wrapping_add(1);
        self.stops = self.stops.wrapping_add(1);
        self.shots.clear();
        self.requested = false;
        self.paused = false;
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AudioTransport {
    Stopped,
    Paused,
    Playing,
}

#[derive(Default)]
pub struct AudioSystem2D {
    output: AudioOutput,
    slots: HashMap<Entity, PlaybackSlot>,
}

struct PlaybackSlot {
    stops: u64,
    shots: Vec<(Voice, f32)>,
    revision: u64,
    voice: Option<Voice>,
}

#[derive(Default)]
enum AudioOutput {
    #[default]
    NotOpened,
    Ready {
        _stream: OutputStream,
        input: MixInput,
    },
    Unavailable,
}

impl AudioOutput {
    fn open(mixer: &AudioMixer2D, paused: bool) -> Result<Self> {
        let host = cpal::default_host();
        let default = host
            .default_output_device()
            .context("No audio output device")?;
        Self::open_device(&default, mixer, paused).or_else(|default_error| {
            host.output_devices()
                .ok()
                .and_then(|mut devices| {
                    devices.find_map(|device| Self::open_device(&device, mixer, paused).ok())
                })
                .ok_or(default_error)
        })
    }

    fn open_device(device: &Device, mixer: &AudioMixer2D, paused: bool) -> Result<Self> {
        let format = device.default_output_config()?;
        let (input, source) = MixInput::new(format.channels(), format.sample_rate().0);
        input.set_processing(mixer, paused);
        let (_stream, handle) = OutputStream::try_from_device_config(device, format)?;
        handle.play_raw(source).context("Starting the audio mix")?;
        Ok(Self::Ready { _stream, input })
    }

    fn sink(
        &mut self,
        route: &VoiceRoute,
        mixer: &AudioMixer2D,
        paused: bool,
    ) -> Result<Option<Sink>> {
        if matches!(self, Self::NotOpened) {
            *self = Self::Unavailable;
            *self = Self::open(mixer, paused).context("Opening the default audio output")?;
        }
        match self {
            Self::Ready { input, .. } => Ok(Some(input.sink(route)?)),
            _ => Ok(None),
        }
    }
}

struct Voice {
    sink: Sink,
    pan: Option<Arc<Mutex<[f32; 2]>>>,
    route: VoiceRoute,
}

pub struct MediaVoice {
    sink: Sink,
    _route: VoiceRoute,
}

impl MediaVoice {
    pub fn set_paused(&self, paused: bool) {
        if paused {
            self.sink.pause();
        } else {
            self.sink.play();
        }
    }
    pub fn set_gain(&self, gain: f32) {
        self.sink.set_volume(gain);
    }
}

#[derive(Clone, Copy)]
struct ListenerPose {
    position: Vec2,
    right: Vec2,
    volume: f32,
}

fn active_listener(world: &World, fallback: Vec2) -> ListenerPose {
    world
        .query::<(&AudioListener2D, &Transform)>()
        .iter()
        .max_by_key(|(entity, (listener, _))| (listener.priority, std::cmp::Reverse(*entity)))
        .map_or(
            ListenerPose {
                position: fallback,
                right: Vec2::X,
                volume: 1.0,
            },
            |(_, (listener, transform))| {
                let right = (transform.rotation * Vec3::X)
                    .truncate()
                    .try_normalize()
                    .unwrap_or(Vec2::X);
                ListenerPose {
                    position: transform.position.truncate(),
                    right,
                    volume: listener.volume,
                }
            },
        )
}

impl Voice {
    fn start(
        path: &Path,
        config: &AudioSource2D,
        delay: Duration,
        schedule: [Option<f64>; 2],
        open_sink: impl FnOnce(&VoiceRoute) -> Result<Option<Sink>>,
    ) -> Result<Option<Self>> {
        // Open and decode before opening the output, so a damaged clip is reported on headless systems too.
        ensure!(decode(path)?.next().is_some(), "Audio clip has no samples");
        let finite = if config.looped {
            None
        } else {
            Some(decode(path)?)
        };
        let looped = if config.looped {
            Some(
                Decoder::new_looped(BufReader::new(File::open(path)?))
                    .with_context(|| format!("Opening loop {}", path.display()))?,
            )
        } else {
            None
        };
        let route = VoiceSettings::route(config.group);
        route.lock().unwrap().schedule = schedule;
        let Some(sink) = open_sink(&route)? else {
            return Ok(None);
        };
        sink.pause();
        let pan = config.spatial.then(|| Arc::new(Mutex::new([0.0, 0.0])));
        let voice = Self { sink, pan, route };
        if let Some(source) = finite {
            voice.append(delay::DelayedClip::new(source,delay));
        }
        if let Some(source) = looped {
            voice.append(delay::DelayedClip::new(source,delay));
        }
        Ok(Some(voice))
    }

    fn append<S: Source<Item = i16> + Send + 'static>(&self, source: S) {
        if let Some(pan) = &self.pan {
            let scale = 1.0 / f32::from(source.channels().max(1));
            let pan = Arc::clone(pan);
            let source = ChannelVolume::new(
                source.convert_samples::<f32>().amplify(scale),
                vec![0.0, 0.0],
            )
            .periodic_access(Duration::from_millis(10), move |source| {
                if let Ok(gains) = pan.lock() {
                    source.set_volume(0, gains[0]);
                    source.set_volume(1, gains[1]);
                }
            });
            self.sink.append(source);
        } else {
            self.sink.append(source);
        }
    }

    fn update(
        &self,
        config: &AudioSource2D,
        position: Vec2,
        listener: ListenerPose,
        paused: bool,
        mixer: &AudioMixer2D,
        effects: SourceEffects,
    ) {
        let group = if mixer.channel(config.group).is_some() {
            config.group
        } else {
            AudioGroup2D::Master
        };
        if let Ok(mut route) = self.route.lock() {
            route.group = group;
            route.effects = effects;
        }
        let mut gain = config.volume * listener.volume * mixer.gain(group);
        if let Some(pan) = &self.pan {
            let (attenuation, gains) = spatial_gain(position, listener, config);
            gain *= attenuation;
            if let Ok(mut current) = pan.lock() {
                *current = gains;
            }
        }
        self.sink.set_volume(gain);
        self.sink.set_speed(config.pitch);
        if paused {
            self.sink.pause();
        } else {
            self.sink.play();
        }
    }
}

fn spatial_gain(position: Vec2, listener: ListenerPose, config: &AudioSource2D) -> (f32, [f32; 2]) {
    let delta = position - listener.position;
    let distance = delta.length();
    if !distance.is_finite() {
        return (0.0, [0.0, 0.0]);
    }
    let attenuation = ((config.max_distance - distance)
        / (config.max_distance - config.min_distance))
        .clamp(0.0, 1.0);
    let pan = (delta.dot(listener.right) / distance.max(config.min_distance)).clamp(-1.0, 1.0);
    let (right, left) = ((pan + 1.0) * std::f32::consts::FRAC_PI_4).sin_cos();
    (attenuation, [left.max(0.0), right.max(0.0)])
}

impl AudioSystem2D {
    /// Time through the last block prepared by the output mixer. Stopping resets the clock.
    pub fn dsp_time(&self) -> f64 {
        match &self.output {
            AudioOutput::Ready { input, .. } => input.dsp_time(),
            _ => 0.,
        }
    }

    /// Starts a procedural or buffered PCM source on the requested mixer group.
    pub fn play_pcm(
        &mut self,
        clip: &pcm::PcmClip2D,
        looping: bool,
        group: AudioGroup2D,
        mixer: &AudioMixer2D,
    ) -> Result<Option<MediaVoice>> {
        clip.load()?;
        let route = VoiceSettings::route(group);
        Ok(self.output.sink(&route, mixer, false)?.map(|sink| {
            sink.set_volume(mixer.gain(group));
            sink.append(clip.source(looping));
            MediaVoice {
                sink,
                _route: route,
            }
        }))
    }
    pub(crate) fn play_media(
        &mut self,
        samples: impl Source<Item = f32> + Send + 'static,
        mixer: &AudioMixer2D,
    ) -> Result<Option<MediaVoice>> {
        let route = VoiceSettings::route(AudioGroup2D::Music);
        Ok(self.output.sink(&route, mixer, false)?.map(|sink| {
            sink.set_volume(mixer.gain(AudioGroup2D::Music));
            sink.append(samples);
            MediaVoice {
                sink,
                _route: route,
            }
        }))
    }
    pub fn read_mixer_peaks(&self, target: &mut AudioMixerPeaks) {
        target.clear();
        if let AudioOutput::Ready { input, .. } = &self.output {
            input.read_peaks(target);
        }
    }

    pub fn update(
        &mut self,
        world: &World,
        root: &Path,
        fallback_listener: Vec2,
        transport: AudioTransport,
    ) {
        self.update_with_mixer(
            world,
            root,
            fallback_listener,
            transport,
            &AudioMixer2D::default(),
        );
    }

    pub fn update_with_mixer(
        &mut self,
        world: &World,
        root: &Path,
        fallback_listener: Vec2,
        transport: AudioTransport,
        mixer: &AudioMixer2D,
    ) {
        if transport == AudioTransport::Stopped {
            self.slots.clear();
            self.output = AudioOutput::NotOpened;
            return;
        }
        let listener = active_listener(world, fallback_listener);
        let output = &mut self.output;
        let paused = transport == AudioTransport::Paused;
        if let AudioOutput::Ready { input, .. } = output {
            input.set_processing(mixer, paused);
        }
        sync_voices(
            &mut self.slots,
            world,
            root,
            listener,
            paused,
            mixer,
            |route| output.sink(route, mixer, paused),
        );
    }
}

fn sync_voices(
    slots: &mut HashMap<Entity, PlaybackSlot>,
    world: &World,
    root: &Path,
    listener: ListenerPose,
    paused: bool,
    mixer: &AudioMixer2D,
    mut open_sink: impl FnMut(&VoiceRoute) -> Result<Option<Sink>>,
) {
    let room = source_effects::listener_reverb(world, listener.position);
    slots.retain(|&entity, _| {
        world.get::<&AudioPlayback2D>(entity).is_ok() && world.get::<&AudioSource2D>(entity).is_ok()
    });
    for (entity, (config, playback, transform)) in world
        .query::<(&AudioSource2D, &mut AudioPlayback2D, Option<&Transform>)>()
        .iter()
    {
        let slot = slots.entry(entity).or_insert_with(|| PlaybackSlot {
            revision: playback.revision.wrapping_sub(1),
            voice: None,
            stops: playback.stops,
            shots: Vec::new(),
        });
        if slot.stops != playback.stops {
            slot.shots.clear();
            slot.stops = playback.stops;
        }
        if slot.revision != playback.revision {
            slot.voice = None;
            slot.revision = playback.revision;
            if let Some(clip) = config.clip.as_ref().filter(|_| playback.requested) {
                match clip.path_in(root).and_then(|path| {
                    Voice::start(
                        &path,
                        config,
                        playback.delay,
                        playback.schedule,
                        &mut open_sink,
                    )
                }) {
                    Ok(voice) => slot.voice = voice,
                    Err(error) => log::warn!("Audio Source {}: {error:#}", clip.as_str()),
                }
            }
        }
        let position = transform.map_or(listener.position, |t| t.position.truncate());
        let effects = SourceEffects::for_voice(world, entity, room);
        for (clip, gain) in playback.shots.drain(..) {
            let single = AudioSource2D {
                looped: false,
                ..config.clone()
            };
            match clip.path_in(root).and_then(|path| {
                Voice::start(&path, &single, Duration::ZERO, [None; 2], &mut open_sink)
            }) {
                Ok(Some(voice)) => slot.shots.push((voice, gain)),
                Ok(None) => {}
                Err(error) => log::warn!("One-shot {}: {error:#}", clip.as_str()),
            }
        }
        slot.shots.retain(|(voice, gain)| {
            if voice.sink.empty() {
                return false;
            }
            voice.update(
                config,
                position,
                listener,
                paused || playback.paused,
                mixer,
                effects,
            );
            voice.sink.set_volume(voice.sink.volume() * gain);
            true
        });
        if let Some(voice) = &slot.voice {
            let ended = voice.route.lock().is_ok_and(|mut route| {
                route.schedule = playback.schedule;
                route.ended
            });
            if ended || voice.sink.empty() && effects == SourceEffects::default() {
                slot.voice = None;
            } else {
                voice.update(
                    config,
                    position,
                    listener,
                    paused || playback.paused,
                    mixer,
                    effects,
                );
            }
        }
    }
}

pub fn play_audio_source(world: &World, entity: Entity) -> Result<()> {
    let mut playback = world.get::<&mut AudioPlayback2D>(entity)?;
    playback.play();
    Ok(())
}

pub fn stop_audio_source(world: &World, entity: Entity) -> Result<()> {
    let mut playback = world.get::<&mut AudioPlayback2D>(entity)?;
    playback.stop();
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn write_wav(path: &Path, samples: &[i16]) -> Result<()> {
        let payload = u32::try_from(samples.len() * 2)?;
        let mut data = Vec::new();
        data.extend(b"RIFF");
        data.extend((36 + payload).to_le_bytes());
        data.extend(b"WAVEfmt ");
        data.extend(16_u32.to_le_bytes());
        data.extend(1_u16.to_le_bytes()); // PCM
        data.extend(1_u16.to_le_bytes()); // mono
        data.extend(8_000_u32.to_le_bytes());
        data.extend(16_000_u32.to_le_bytes());
        data.extend(2_u16.to_le_bytes());
        data.extend(16_u16.to_le_bytes());
        data.extend(b"data");
        data.extend(payload.to_le_bytes());
        data.extend(samples.iter().flat_map(|sample| sample.to_le_bytes()));
        std::fs::write(path, data)?;
        Ok(())
    }

    #[test]
    fn legacy_play_restarts_voice_and_converts_reference_samples() {
        let mut voice=AudioPlayback2D::new(false);
        voice.play_after_samples(44_100);
        assert_eq!(voice.delay,Duration::from_secs(1));
        voice.pause();
        voice.play_after_samples(22_050);
        assert_eq!(voice.delay,Duration::from_millis(500));
        assert!(voice.requested && !voice.paused);
        voice.play_after_samples(u64::MAX);
        assert_eq!(voice.delay.as_secs(),u64::MAX/44_100);
        voice.play();
        assert_eq!(voice.delay,Duration::ZERO);
    }

    #[test]
    fn buffered_clip_reloads_audio_from_its_source_asset() -> Result<()> {
        let dir = tempfile::tempdir()?;
        let path = dir.path().join("clip.wav");
        write_wav(&path, &[0, 8192, -8192, 0])?;
        let asset = AudioClip2D::from_asset_path(dir.path(), &path)?;
        let clip = pcm::PcmClip2D::from_asset(&asset, dir.path())?;
        assert_eq!(
            (clip.frames(), clip.channels(), clip.sample_rate()),
            (4, 1, 8000)
        );
        let original: Vec<_> = clip.source(false).collect();
        assert!((original[1] - 0.25).abs() < 0.001);
        clip.set_data(1, &[1.0])?;
        clip.unload();
        let mut missing = clip.source(false);
        assert!(missing.next().is_none() && missing.next().is_none());
        clip.load()?;
        assert_eq!(clip.source(false).collect::<Vec<_>>(), original);
        Ok(())
    }
    #[test]
    fn queues_start_pause_stop_and_restart_without_an_audio_device() -> Result<()> {
        let root = tempfile::tempdir()?;
        let path = root.path().join("Tone.wav");
        write_wav(&path, &[8000; 8])?;
        let clip = AudioClip2D::from_asset_path(root.path(), &path)?;
        clip.check(root.path())?;
        let mut mixer = AudioMixer2D::default();
        let group = AudioGroup2D::Custom(mixer.add_group("Footsteps")?);
        let mut world = World::new();
        let source = world.spawn((
            AudioSource2D {
                clip: Some(clip),
                volume: 0.5,
                looped: true,
                group,
                ..Default::default()
            },
            AudioPlayback2D::new(false),
        ));
        let listener = active_listener(&world, Vec2::ZERO);
        let mut slots = HashMap::new();
        let mut output = Vec::new();
        let mut sync = |slots: &mut HashMap<Entity, PlaybackSlot>,
                        world: &World,
                        paused,
                        mixer: &AudioMixer2D| {
            sync_voices(slots, world, root.path(), listener, paused, mixer, |_| {
                let (sink, stream) = Sink::new_idle();
                output.push(stream);
                Ok(Some(sink))
            });
        };
        sync(&mut slots, &world, false, &mixer);
        assert!(slots[&source].voice.is_none());
        play_audio_source(&world, source)?;
        sync(&mut slots, &world, true, &mixer);
        assert!(slots[&source].voice.as_ref().unwrap().sink.is_paused());
        sync(&mut slots, &world, false, &mixer);
        let voice = slots[&source].voice.as_ref().unwrap();
        assert!(!voice.sink.is_paused());
        assert_eq!(voice.sink.volume(), 0.5);
        world.get::<&mut AudioPlayback2D>(source)?.pause();
        sync(&mut slots, &world, false, &mixer);
        assert!(slots[&source].voice.as_ref().unwrap().sink.is_paused());
        world.get::<&mut AudioPlayback2D>(source)?.unpause();
        sync(&mut slots, &world, true, &mixer);
        assert!(slots[&source].voice.as_ref().unwrap().sink.is_paused());
        sync(&mut slots, &world, false, &mixer);
        assert!(!slots[&source].voice.as_ref().unwrap().sink.is_paused());
        mixer.master.volume = 0.5;
        mixer.channel_mut(group).unwrap().volume = 0.25;
        sync(&mut slots, &world, false, &mixer);
        assert_eq!(slots[&source].voice.as_ref().unwrap().sink.volume(), 0.0625);
        mixer.channel_mut(group).unwrap().mute = true;
        sync(&mut slots, &world, false, &mixer);
        assert_eq!(slots[&source].voice.as_ref().unwrap().sink.volume(), 0.0);
        mixer.channel_mut(group).unwrap().mute = false;
        stop_audio_source(&world, source)?;
        sync(&mut slots, &world, false, &mixer);
        assert!(slots[&source].voice.is_none());
        play_audio_source(&world, source)?;
        sync(&mut slots, &world, false, &mixer);
        assert_eq!(output.len(), 2);
        let samples: Vec<_> = output[1].by_ref().take(64).collect();
        assert!(samples.iter().filter(|sample| sample.abs() > 0.001).count() > 8);
        let shot = world.get::<&AudioSource2D>(source)?.clip.clone().unwrap();
        world
            .get::<&mut AudioPlayback2D>(source)?
            .play_one_shot(shot.clone(), 0.5)?;
        world
            .get::<&mut AudioPlayback2D>(source)?
            .play_one_shot(shot, 0.25)?;
        let mut streams = Vec::new();
        sync_voices(
            &mut slots,
            &world,
            root.path(),
            listener,
            false,
            &mixer,
            |_| {
                let (sink, stream) = Sink::new_idle();
                streams.push(stream);
                Ok(Some(sink))
            },
        );
        assert_eq!(slots[&source].shots.len(), 2);
        stop_audio_source(&world, source)?;
        sync_voices(
            &mut slots,
            &world,
            root.path(),
            listener,
            false,
            &mixer,
            |_| Ok(None),
        );
        assert!(slots[&source].shots.is_empty());
        world.despawn(source)?;
        sync_voices(
            &mut slots,
            &world,
            root.path(),
            listener,
            false,
            &mixer,
            |_| panic!("Recreated despawned audio source"),
        );
        assert!(slots.is_empty());
        Ok(())
    }

    #[test]
    fn mixer_routing_survives_reload_and_keeps_old_sources_on_master() -> Result<()> {
        use AudioGroup2D::*;
        let root = tempfile::tempdir()?;
        fs::write(
            root.path().join(AudioMixer2D::FILE_NAME),
            "(music:(volume:1.0))",
        )?;
        let mut mixer = AudioMixer2D::load(root.path())?;
        assert!(mixer.music.filters.is_bypassed());
        assert!(!mixer.music.compressor.enabled);
        assert!(!mixer.music.limiter.enabled);
        assert!(!mixer.music.equalizer.enabled);
        let source: AudioSource2D = ron::from_str("(volume: 0.5)")?;
        assert_eq!(source.group, Master);
        assert_eq!(mixer.gain(Master), 1.0);
        mixer.master.volume = 0.5;
        mixer.music.volume = 0.25;
        mixer.sfx.solo = true;
        mixer.ui.solo = true;
        mixer.ui.mute = true;
        assert_eq!(mixer.gain(Music), 0.0);
        assert_eq!(mixer.gain(Master), 0.0);
        assert_eq!(mixer.gain(Ui), 0.0);
        assert_eq!(mixer.gain(Sfx), 0.5);
        mixer.save(root.path())?;
        mixer.master.mute = true;
        assert_eq!(mixer.gain(Sfx), 0.0);
        mixer.save(root.path())?;
        assert_eq!(AudioMixer2D::load(root.path())?, mixer);
        mixer.master.volume = AudioMixerChannel2D::MAX_GAIN + 0.1;
        assert!(mixer.save(root.path()).is_err());
        assert_eq!(AudioMixer2D::load(root.path())?.master.volume, 0.5);
        fs::write(
            root.path().join(AudioMixer2D::FILE_NAME),
            "(sfx:(volume: -0.2))",
        )?;
        assert!(AudioMixer2D::load(root.path()).is_err());
        fs::write(
            root.path().join(AudioMixer2D::FILE_NAME),
            "(master:(filters:(low_pass_hz:Some(25000.0))))",
        )?;
        assert!(AudioMixer2D::load(root.path()).is_err());
        fs::write(
            root.path().join(AudioMixer2D::FILE_NAME),
            "(master:(compressor:(enabled:true,attack_ms:0.0)))",
        )?;
        assert!(AudioMixer2D::load(root.path()).is_err());
        fs::write(
            root.path().join(AudioMixer2D::FILE_NAME),
            "(master:(limiter:(enabled:true,ceiling_db:1.0)))",
        )?;
        assert!(AudioMixer2D::load(root.path()).is_err());
        fs::write(
            root.path().join(AudioMixer2D::FILE_NAME),
            "(master:(equalizer:(enabled:true,low_db:16.0)))",
        )?;
        assert!(AudioMixer2D::load(root.path()).is_err());
        Ok(())
    }

    #[test]
    fn custom_group_references_survive_rename_and_removal_does_not_reuse_them() -> Result<()> {
        let root = tempfile::tempdir()?;
        let mut mixer = AudioMixer2D::default();
        mixer.master.volume = 0.5;
        let id = mixer.add_group(" Footsteps ")?;
        let route = AudioGroup2D::Custom(id);
        let channel = mixer.channel_mut(route).unwrap();
        channel.volume = 0.25;
        channel.solo = true;
        let source = AudioSource2D {
            group: route,
            ..Default::default()
        };
        let scene_route = ron::to_string(&source)?;
        assert!(mixer.add_group("footsteps").is_err());
        assert!(mixer.rename_group(id, "music").is_err());
        mixer.rename_group(id, "Foley")?;
        mixer.save(root.path())?;
        let mut mixer = AudioMixer2D::load(root.path())?;
        let source: AudioSource2D = ron::from_str(&scene_route)?;
        assert_eq!(mixer.group_name(source.group), "Foley");
        assert_eq!(mixer.gain(source.group), 0.125);
        assert_eq!(mixer.gain(AudioGroup2D::Music), 0.0);
        mixer.remove_group(id);
        assert_ne!(mixer.add_group("Foley")?, id);
        assert_eq!(mixer.gain(source.group), mixer.gain(AudioGroup2D::Master));
        assert_eq!(mixer.gain(source.group), 0.5);
        mixer.music.solo = true;
        assert_eq!(mixer.gain(source.group), 0.0);
        assert!(mixer.channel_mut(source.group).is_none());
        Ok(())
    }

    #[test]
    fn listener_priority_rotation_and_distance_control_the_mix() {
        let mut world = World::new();
        world.spawn((AudioListener2D::default(), Transform::default()));
        world.spawn((
            AudioListener2D {
                volume: 0.6,
                priority: 3,
            },
            Transform {
                position: Vec3::X,
                rotation: glam::Quat::from_rotation_z(std::f32::consts::PI),
                ..Default::default()
            },
        ));
        let listener = active_listener(&world, Vec2::new(99.0, 99.0));
        assert_eq!(listener.position, Vec2::X);
        assert_eq!(listener.volume, 0.6);
        let config = AudioSource2D {
            min_distance: 1.0,
            max_distance: 5.0,
            spatial: true,
            ..Default::default()
        };
        let (gain, pan) = spatial_gain(Vec2::new(4.0, 0.0), listener, &config);
        assert!((gain - 0.5).abs() < 0.001);
        assert!(pan[0] > 0.99 && pan[1] < 0.01);
        assert_eq!(spatial_gain(Vec2::new(6.0, 0.0), listener, &config).0, 0.0);
        let (gain, pan) = spatial_gain(listener.position, listener, &config);
        assert_eq!(gain, 1.0);
        assert!((pan[0] - pan[1]).abs() < 0.001);
    }

    #[test]
    fn clip_rejects_invalid_paths_and_empty_audio() -> Result<()> {
        let root = tempfile::tempdir()?;
        let path = root.path().join("Empty.wav");
        write_wav(&path, &[])?;
        assert!(
            AudioClip2D::from_asset_path(root.path(), &path)?
                .check(root.path())
                .is_err()
        );
        let unsafe_path: AudioClip2D = ron::from_str(r#""../Other.wav""#)?;
        assert!(unsafe_path.validate().is_err());
        let corrupt = root.path().join("Broken.ogg");
        std::fs::write(&corrupt, b"not an OGG")?;
        assert!(
            AudioClip2D::from_asset_path(root.path(), &corrupt)?
                .check(root.path())
                .is_err()
        );
        Ok(())
    }
}
