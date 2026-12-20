use super::source_effects::{EffectState, SourceEffects};
use super::{
    AudioCompressor2D, AudioEqualizer2D, AudioFilters2D, AudioGroup2D, AudioLimiter2D,
    AudioMixer2D, AudioMixerPeaks, compressor::Compressor, equalizer::Equalizer,
    filters::BusFilters, limiter::Limiter, sample_peak,
};
use rodio::{Sink, Source, queue::SourcesQueueOutput, source::UniformSourceIterator};
use std::{
    collections::HashMap,
    sync::{Arc, Mutex, Weak, mpsc},
    time::Duration,
};

use std::sync::atomic::{AtomicU64, Ordering};

const BLOCK_FRAMES: usize = 256;

pub(super) type VoiceRoute = Arc<Mutex<VoiceSettings>>;

#[derive(Clone, Copy, Default)]
pub(super) struct VoiceSettings {
    pub group: AudioGroup2D,
    pub effects: SourceEffects,
    pub schedule: [Option<f64>; 2],
    pub ended: bool,
}

impl VoiceSettings {
    pub(super) fn route(group: AudioGroup2D) -> VoiceRoute {
        Arc::new(Mutex::new(Self {
            group,
            ..Default::default()
        }))
    }
}

pub(super) struct MixInput {
    clock: Arc<AtomicU64>,
    voices: mpsc::Sender<VoiceInput>,
    peaks: Arc<Mutex<AudioMixerPeaks>>,
    processing: Arc<Mutex<MixProcessing>>,

    sample_rate: u32,
}

struct VoiceInput {
    pending: Option<SourcesQueueOutput<f32>>,
    samples: Option<UniformSourceIterator<SourcesQueueOutput<f32>, f32>>,
    route: Weak<Mutex<VoiceSettings>>,
    settings: VoiceSettings,
    effect_state: EffectState,
    scratch: Vec<f32>,
}

pub(super) struct MixSource {
    clock: Arc<AtomicU64>,
    incoming: mpsc::Receiver<VoiceInput>,
    voices: Vec<VoiceInput>,
    buses: HashMap<AudioGroup2D, BusBlock>,
    block: Vec<f32>,
    cursor: usize,
    pending_peaks: AudioMixerPeaks,
    peaks: Arc<Mutex<AudioMixerPeaks>>,
    processing: Arc<Mutex<MixProcessing>>,
    active_processing: MixProcessing,
    master_effects: BusEffects,
    channels: u16,
    sample_rate: u32,
}

struct BusBlock {
    samples: Vec<f32>,
    active: bool,
    effects: BusEffects,
}

#[derive(Default)]
struct MixProcessing {
    master: GroupProcessing,
    groups: HashMap<AudioGroup2D, GroupProcessing>,
    order: Vec<AudioGroup2D>,
}

#[derive(Clone, Copy, Default)]
struct GroupProcessing {
    filters: AudioFilters2D,
    equalizer: AudioEqualizer2D,
    compressor: AudioCompressor2D,
    limiter: AudioLimiter2D,
    silent: bool,
    parent: AudioGroup2D,
}

#[derive(Default)]
struct BusEffects {
    filters: BusFilters,
    equalizer: Equalizer,
    compressor: Compressor,
    limiter: Limiter,
}

impl BusEffects {
    fn apply(
        &mut self,
        samples: &mut [f32],
        channels: u16,
        rate: u32,
        processing: GroupProcessing,
    ) {
        self.filters.apply(
            samples,
            channels,
            rate,
            processing.filters,
            processing.silent,
        );
        self.equalizer.apply(
            samples,
            channels,
            rate,
            processing.equalizer,
            processing.silent,
        );
        self.compressor.apply(
            samples,
            channels,
            rate,
            processing.compressor,
            processing.silent,
        );
        self.limiter.apply(
            samples,
            channels,
            rate,
            processing.limiter,
            processing.silent,
        );
    }
}

impl MixInput {
    pub(super) fn new(channels: u16, sample_rate: u32) -> (Self, MixSource) {
        let (voices, incoming) = mpsc::channel();
        let peaks = Arc::new(Mutex::new(AudioMixerPeaks::new()));
        let processing = Arc::new(Mutex::new(MixProcessing::default()));
        let clock = Arc::new(AtomicU64::new(0));
        let input = Self {
            clock: clock.clone(),
            voices,
            peaks: Arc::clone(&peaks),
            processing: Arc::clone(&processing),

            sample_rate,
        };
        let block_samples = usize::from(channels) * BLOCK_FRAMES;
        let source = MixSource {
            clock,
            incoming,
            voices: Vec::new(),
            buses: HashMap::new(),
            block: vec![0.0; block_samples],
            cursor: block_samples,
            pending_peaks: AudioMixerPeaks::new(),
            peaks,
            processing,
            active_processing: MixProcessing::default(),
            master_effects: BusEffects::default(),
            channels,
            sample_rate,
        };
        (input, source)
    }

    pub(super) fn dsp_time(&self) -> f64 {
        self.clock.load(Ordering::Relaxed) as f64 / f64::from(self.sample_rate)
    }

    pub(super) fn sink(&self, route: &VoiceRoute) -> anyhow::Result<Sink> {
        let (sink, output) = Sink::new_idle();
        self.voices
            .send(VoiceInput {
                pending: Some(output),
                samples: None,
                route: Arc::downgrade(route),
                settings: *route
                    .lock()
                    .map_err(|_| anyhow::anyhow!("Audio route unavailable"))?,
                effect_state: EffectState::default(),
                scratch: Vec::new(),
            })
            .map_err(|_| anyhow::anyhow!("The audio mix output is disconnected"))?;
        Ok(sink)
    }

    pub(super) fn read_peaks(&self, target: &mut AudioMixerPeaks) {
        if let Ok(mut peaks) = self.peaks.lock() {
            std::mem::swap(target, &mut peaks);
        }
    }

    pub(super) fn set_processing(&self, mixer: &AudioMixer2D, paused: bool) {
        if let Ok(mut processing) = self.processing.lock() {
            let master = mixer
                .effective_channel(AudioGroup2D::Master)
                .expect("master group");
            processing.master = GroupProcessing {
                filters: master.filters,
                equalizer: master.equalizer,
                compressor: master.compressor,
                limiter: master.limiter,
                silent: paused || master.mute || master.volume == 0.0,
                parent: AudioGroup2D::Master,
            };
            processing.groups.clear();
            processing.order = mixer.bus_order();
            for group in mixer
                .groups()
                .filter(|&group| group != AudioGroup2D::Master)
            {
                let channel = mixer.effective_channel(group).expect("Listed mixer group");
                processing.groups.insert(
                    group,
                    GroupProcessing {
                        filters: channel.filters,
                        equalizer: channel.equalizer,
                        compressor: channel.compressor,
                        limiter: channel.limiter,
                        silent: paused || mixer.route_gain(group) == 0.0,
                        parent: mixer.parent_group(group),
                    },
                );
            }
        }
    }
}

impl MixSource {
    fn mix_block(&mut self) {
        if let Ok(processing) = self.processing.try_lock() {
            self.active_processing.master = processing.master;
            self.active_processing.groups.clone_from(&processing.groups);
            self.active_processing.order.clone_from(&processing.order);
        }
        self.block.fill(0.0);
        for bus in self.buses.values_mut() {
            bus.active = false;
        }
        self.voices.extend(self.incoming.try_iter());
        let block_start = self.clock.fetch_add(BLOCK_FRAMES as u64, Ordering::Relaxed);
        self.voices.retain_mut(|voice| {
            let Some(route) = voice.route.upgrade() else {
                return false;
            };
            if let Ok(settings) = route.try_lock() {
                voice.settings = *settings;
            }
            let offset = |time: f64| -> usize {
                let frame = (time * f64::from(self.sample_rate)).round() as u64;
                frame.saturating_sub(block_start).min(BLOCK_FRAMES as u64) as usize
                    * usize::from(self.channels)
            };
            let [start, end] = voice.settings.schedule;
            let first = start.map_or(0, offset);
            let last = end.map_or(self.block.len(), offset);
            if last == 0 {
                if let Ok(mut settings) = route.try_lock() {
                    settings.ended = true;
                }
                return true;
            }
            if first >= last {
                return true;
            }
            // The converter reads ahead during construction. Delay it until the scheduled
            // window so a newly-created sink does not buffer silence before the clip is queued.
            if let Some(output) = voice.pending.take() {
                voice.samples = Some(UniformSourceIterator::new(
                    output,
                    self.channels,
                    self.sample_rate,
                ));
            }
            let samples = voice
                .samples
                .as_mut()
                .expect("active voice owns a converter");
            let group = self
                .buses
                .entry(voice.settings.group)
                .or_insert_with(|| BusBlock {
                    samples: vec![0.0; self.block.len()],
                    active: false,
                    effects: BusEffects::default(),
                });
            if !group.active {
                group.samples.fill(0.0);
                group.active = true;
            }
            if voice.settings.effects == SourceEffects::default() {
                for (mixed, sample) in group.samples[first..last].iter_mut().zip(&mut *samples) {
                    *mixed += sample;
                }
            } else {
                voice.scratch.resize(last - first, 0.0);
                for sample in &mut voice.scratch {
                    *sample = samples.next().unwrap_or_default();
                }
                voice.effect_state.process(
                    &mut voice.scratch,
                    self.channels,
                    self.sample_rate,
                    voice.settings.effects,
                );
                for (mixed, &sample) in group.samples[first..last].iter_mut().zip(&voice.scratch) {
                    *mixed += sample;
                }
            }
            true
        });
        for &group in &self.active_processing.order {
            let Some(mut bus) = self.buses.remove(&group) else {
                continue;
            };
            if bus.active {
                let processing = self.active_processing.groups[&group];
                bus.effects.apply(
                    &mut bus.samples,
                    self.channels,
                    self.sample_rate,
                    processing,
                );
                record_peak(&mut self.pending_peaks, group, sample_peak(&bus.samples));
                if processing.parent == AudioGroup2D::Master {
                    add_samples(&mut self.block, &bus.samples);
                } else {
                    let parent = self
                        .buses
                        .entry(processing.parent)
                        .or_insert_with(|| BusBlock {
                            samples: vec![0.0; self.block.len()],
                            active: false,
                            effects: BusEffects::default(),
                        });
                    if !parent.active {
                        parent.samples.fill(0.0);
                        parent.active = true;
                    }
                    add_samples(&mut parent.samples, &bus.samples);
                }
                self.buses.insert(group, bus);
            }
        }
        self.buses.retain(|_, bus| bus.active);
        for (&group, bus) in &mut self.buses {
            if self.active_processing.groups.contains_key(&group) {
                continue;
            }
            if group != AudioGroup2D::Master {
                let processing = self
                    .active_processing
                    .groups
                    .get(&group)
                    .copied()
                    .unwrap_or_default();
                bus.effects.apply(
                    &mut bus.samples,
                    self.channels,
                    self.sample_rate,
                    processing,
                );
                record_peak(&mut self.pending_peaks, group, sample_peak(&bus.samples));
            }
            add_samples(&mut self.block, &bus.samples);
        }
        let master = self.active_processing.master;
        self.master_effects
            .apply(&mut self.block, self.channels, self.sample_rate, master);
        record_peak(
            &mut self.pending_peaks,
            AudioGroup2D::Master,
            sample_peak(&self.block),
        );
        if let Ok(mut peaks) = self.peaks.try_lock() {
            for (group, level) in self.pending_peaks.drain() {
                record_peak(&mut peaks, group, level);
            }
        }
        self.cursor = 0;
    }
}

fn add_samples(into: &mut [f32], from: &[f32]) {
    for (sample, &source) in into.iter_mut().zip(from) {
        *sample += source;
    }
}

fn record_peak(peaks: &mut AudioMixerPeaks, group: AudioGroup2D, level: f32) {
    let peak = peaks.entry(group).or_default();
    *peak = peak.max(level);
}

impl Iterator for MixSource {
    type Item = f32;

    fn next(&mut self) -> Option<f32> {
        if self.cursor == self.block.len() {
            self.mix_block();
        }
        let sample = self.block[self.cursor];
        self.cursor += 1;
        Some(sample)
    }
}

impl Source for MixSource {
    fn current_frame_len(&self) -> Option<usize> {
        None
    }

    fn channels(&self) -> u16 {
        self.channels
    }

    fn sample_rate(&self) -> u32 {
        self.sample_rate
    }

    fn total_duration(&self) -> Option<Duration> {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rodio::buffer::SamplesBuffer;

    const CHANNELS: u16 = 2;
    const SAMPLE_RATE: u32 = 48_000;
    const BLOCK_SAMPLES: usize = BLOCK_FRAMES * CHANNELS as usize;

    #[test]
    fn undefined_snapshot_gain_is_silent_until_exposed_gain_is_set() -> anyhow::Result<()> {
        use crate::audio::{MixerSnapshot2D, MixerTransition2D, controls::MixerControl2D};
        let mut mixer = AudioMixer2D::default();
        let group = AudioGroup2D::Master;
        mixer.expose_control("Gain", group, MixerControl2D::VolumeDb)?;
        let dest = MixerSnapshot2D::capture(&mixer);
        let mut fade =
            MixerTransition2D::transition_to_snapshots(&mut mixer, &[(&dest, f32::INFINITY)], 1.)?;
        fade.advance(&mut mixer, 0.5);
        let (input, mut output) = MixInput::new(CHANNELS, SAMPLE_RATE);
        let route = VoiceSettings::route(group);
        let sink = input.sink(&route)?;
        sink.append(SamplesBuffer::new(
            CHANNELS,
            SAMPLE_RATE,
            vec![0.5; BLOCK_SAMPLES * 4],
        ));
        input.set_processing(&mixer, false);
        sink.set_volume(mixer.gain(group));
        assert!(output.by_ref().take(BLOCK_SAMPLES).all(|s| s == 0.));
        assert!(mixer.get_float("Gain").unwrap().is_nan());
        assert!(mixer.set_float("Gain", 0.));
        input.set_processing(&mixer, false);
        sink.set_volume(mixer.gain(group));
        assert_eq!(output.nth(BLOCK_SAMPLES * 2 - 1), Some(0.5));
        Ok(())
    }

    #[test]
    fn scheduled_voice_starts_and_stops_inside_a_mix_block() -> anyhow::Result<()> {
        let (input, mut out) = MixInput::new(1, 1000);
        let route = VoiceSettings::route(AudioGroup2D::Master);
        route.lock().unwrap().schedule = [Some(0.010), Some(0.013)];
        let sink = input.sink(&route)?;
        sink.append(SamplesBuffer::new(1, 1000, vec![0.5; 500]));
        let first = out.by_ref().take(20).collect::<Vec<_>>();
        assert_eq!(&first[..10], &[0.; 10]);
        assert_eq!(&first[10..13], &[0.5; 3]);
        assert_eq!(&first[13..], &[0.; 7]);
        assert_eq!(input.dsp_time(), 0.256);
        Ok(())
    }
    #[test]
    fn nested_bus_sums_into_its_parent_and_rejects_feedback() -> anyhow::Result<()> {
        let mut mixer = AudioMixer2D::default();
        let parent_id = mixer.add_group("Effects")?;
        let child_id = mixer.add_group("Footsteps")?;
        let parent = AudioGroup2D::Custom(parent_id);
        let child = AudioGroup2D::Custom(child_id);
        mixer.set_group_parent(child_id, parent)?;
        assert!(mixer.set_group_parent(parent_id, child).is_err());

        let (input, mut output) = MixInput::new(CHANNELS, SAMPLE_RATE);
        let parent_route = VoiceSettings::route(parent);
        let child_route = VoiceSettings::route(child);
        let parent_sink = input.sink(&parent_route)?;
        let child_sink = input.sink(&child_route)?;
        for (sink, amplitude) in [(&parent_sink, 0.25), (&child_sink, 0.5)] {
            sink.append(SamplesBuffer::new(
                CHANNELS,
                SAMPLE_RATE,
                vec![amplitude; BLOCK_SAMPLES * 8],
            ));
        }
        input.set_processing(&mixer, false);
        assert_eq!(output.nth(BLOCK_SAMPLES * 2 - 1), Some(0.75));
        let mut peaks = AudioMixerPeaks::new();
        input.read_peaks(&mut peaks);
        assert_eq!(peaks[&child], 0.5);
        assert_eq!(peaks[&parent], 0.75);

        mixer.channel_mut(parent).unwrap().mute = true;
        input.set_processing(&mixer, false);
        assert_eq!(mixer.gain(child), 0.0);
        assert_eq!(output.nth(BLOCK_SAMPLES * 2 - 1), Some(0.0));
        Ok(())
    }

    #[test]
    fn meters_measure_summed_samples_and_follow_live_routes_and_gain() -> anyhow::Result<()> {
        let (input, mut output) = MixInput::new(CHANNELS, SAMPLE_RATE);
        let sfx_route = VoiceSettings::route(AudioGroup2D::Sfx);
        let music_route = VoiceSettings::route(AudioGroup2D::Music);
        let first = input.sink(&sfx_route)?;
        let second = input.sink(&sfx_route)?;
        let music = input.sink(&music_route)?;
        for (sink, amplitude) in [(&first, 0.625_f32), (&second, 0.625), (&music, -0.125)] {
            sink.append(SamplesBuffer::new(
                CHANNELS,
                SAMPLE_RATE,
                vec![amplitude; BLOCK_SAMPLES * 100],
            ));
        }
        let mut peaks = AudioMixerPeaks::new();
        let mixed: Vec<_> = output.by_ref().take(BLOCK_SAMPLES * 12).collect();
        input.read_peaks(&mut peaks);
        assert_eq!(mixed.last(), Some(&1.125));
        assert_eq!(peaks[&AudioGroup2D::Master], 1.125);
        assert_eq!(peaks[&AudioGroup2D::Sfx], 1.25);
        assert_eq!(peaks[&AudioGroup2D::Music], 0.125);

        sfx_route.lock().unwrap().group = AudioGroup2D::Ui;
        second.set_volume(0.0);
        // Let Rodio apply the volume control before starting the next measurement window.
        output.by_ref().take(BLOCK_SAMPLES * 12).for_each(drop);
        peaks.clear();
        input.read_peaks(&mut peaks);
        output.by_ref().take(BLOCK_SAMPLES * 12).for_each(drop);
        peaks.clear();
        input.read_peaks(&mut peaks);
        assert_eq!(peaks[&AudioGroup2D::Master], 0.5);
        assert_eq!(peaks[&AudioGroup2D::Ui], 0.625);
        assert!(!peaks.contains_key(&AudioGroup2D::Sfx));

        drop((sfx_route, music_route));
        assert!(output.take(BLOCK_SAMPLES).all(|sample| sample == 0.0));
        Ok(())
    }

    #[test]
    fn filters_process_group_and_master_in_order_and_bypass_live() -> anyhow::Result<()> {
        let (input, mut output) = MixInput::new(CHANNELS, SAMPLE_RATE);
        let route = VoiceSettings::route(AudioGroup2D::Music);
        let sink = input.sink(&route)?;
        let samples = (0..SAMPLE_RATE).flat_map(|frame| {
            let phase = std::f32::consts::TAU * frame as f32 / SAMPLE_RATE as f32;
            [0.8 * (100.0 * phase).sin(), 0.8 * (8_000.0 * phase).sin()]
        });
        sink.append(SamplesBuffer::new(
            CHANNELS,
            SAMPLE_RATE,
            samples.collect::<Vec<_>>(),
        ));

        let mut stereo_peaks = || {
            let window = output
                .by_ref()
                .take(BLOCK_SAMPLES * 16)
                .skip(BLOCK_SAMPLES * 8);
            let mut peaks = [0.0_f32; 2];
            for (index, sample) in window.enumerate() {
                let channel = index % 2;
                peaks[channel] = peaks[channel].max(sample.abs());
            }
            peaks
        };
        let mut mixer = AudioMixer2D::default();
        let bypassed = stereo_peaks();
        assert!(bypassed[0] > 0.75 && bypassed[1] > 0.65, "{bypassed:?}");

        mixer.music.filters.low_pass_hz = Some(1_000.0);
        input.set_processing(&mixer, false);
        let low_passed = stereo_peaks();
        assert!(
            low_passed[0] > 0.75 && low_passed[1] < 0.12,
            "{low_passed:?}"
        );

        mixer.master.filters.high_pass_hz = Some(1_000.0);
        input.set_processing(&mixer, false);
        let band_passed = stereo_peaks();
        assert!((0.05..0.12).contains(&band_passed[0]), "{band_passed:?}");
        assert!((0.05..0.12).contains(&band_passed[1]), "{band_passed:?}");

        input.set_processing(&mixer, true);
        assert_eq!(stereo_peaks(), [0.0; 2]);
        input.set_processing(&AudioMixer2D::default(), false);
        let restored = stereo_peaks();
        assert!(restored[0] > 0.75 && restored[1] > 0.65, "{restored:?}");
        Ok(())
    }

    #[test]
    fn compressor_tracks_live_bypass_and_master_sees_the_group_output() -> anyhow::Result<()> {
        let (input, mut output) = MixInput::new(CHANNELS, SAMPLE_RATE);
        let route = VoiceSettings::route(AudioGroup2D::Sfx);
        let voice = input.sink(&route)?;
        voice.append(SamplesBuffer::new(
            CHANNELS,
            SAMPLE_RATE,
            [0.8_f32, 0.2].repeat(SAMPLE_RATE as usize),
        ));
        let mut last_frame = || {
            let left = output.nth(BLOCK_SAMPLES * 16 - 2).unwrap();
            [left, output.next().unwrap()]
        };
        assert_eq!(last_frame(), [0.8, 0.2]);

        let mut mixer = AudioMixer2D::default();
        mixer.sfx.compressor = AudioCompressor2D {
            enabled: true,
            threshold_db: -12.0,
            attack_ms: 1.0,
            ..Default::default()
        };
        input.set_processing(&mixer, false);
        let sfx = last_frame();
        // An input of -1.94 dBFS becomes -9.49 dBFS above a -12 dBFS threshold at 4:1.
        assert!((sfx[0] - 0.3355).abs() < 0.001, "{sfx:?}");
        assert!((sfx[0] - sfx[1] * 4.0).abs() < 0.0001, "{sfx:?}");

        mixer.master.compressor = AudioCompressor2D {
            threshold_db: -24.0,
            ..mixer.sfx.compressor
        };
        input.set_processing(&mixer, false);
        let master = last_frame();
        assert!((master[0] - 0.0958).abs() < 0.001, "{master:?}");

        mixer.master.compressor.enabled = false;
        mixer.sfx.compressor.enabled = false;
        input.set_processing(&mixer, false);
        assert_eq!(last_frame(), [0.8, 0.2]);
        Ok(())
    }

    #[test]
    fn limiter_caps_subgroup_and_combined_master_peaks() -> anyhow::Result<()> {
        let (input, mut output) = MixInput::new(CHANNELS, SAMPLE_RATE);
        let sfx = VoiceSettings::route(AudioGroup2D::Sfx);
        let music = VoiceSettings::route(AudioGroup2D::Music);
        let first = input.sink(&sfx)?;
        let second = input.sink(&music)?;
        for voice in [&first, &second] {
            voice.append(SamplesBuffer::new(
                CHANNELS,
                SAMPLE_RATE,
                [-0.8_f32, 0.4].repeat(BLOCK_SAMPLES * 16),
            ));
        }
        let mut mixer = AudioMixer2D::default();
        mixer.sfx.limiter = AudioLimiter2D {
            enabled: true,
            ceiling_db: -6.0,
            ..Default::default()
        };
        mixer.master.limiter.enabled = true;
        input.set_processing(&mixer, false);

        let master_ceiling = 10.0_f32.powf(-1.0 / 20.0);
        let group_ceiling = 10.0_f32.powf(-6.0 / 20.0);
        assert!(
            output
                .by_ref()
                .take(BLOCK_SAMPLES * 8)
                .all(|sample| sample.abs() <= master_ceiling)
        );
        let mut peaks = AudioMixerPeaks::new();
        input.read_peaks(&mut peaks);
        assert!((peaks[&AudioGroup2D::Sfx] - group_ceiling).abs() < 0.0001);
        assert!((peaks[&AudioGroup2D::Master] - master_ceiling).abs() < 0.0001);

        mixer.master.limiter.enabled = false;
        input.set_processing(&mixer, false);
        let left = output.nth(BLOCK_SAMPLES * 8 - 2).unwrap();
        assert!((left + 0.8 + group_ceiling).abs() < 0.0001);
        Ok(())
    }

    #[test]
    fn equalizer_updates_live_on_group_and_master_without_bleeding_channels() -> anyhow::Result<()>
    {
        let (input, mut output) = MixInput::new(CHANNELS, SAMPLE_RATE);
        let route = VoiceSettings::route(AudioGroup2D::Music);
        let voice = input.sink(&route)?;
        let samples = (0..SAMPLE_RATE).flat_map(|frame| {
            let phase = std::f32::consts::TAU * 1000.0 * frame as f32 / SAMPLE_RATE as f32;
            [0.25 * phase.sin(), 0.0]
        });
        voice.append(SamplesBuffer::new(
            CHANNELS,
            SAMPLE_RATE,
            samples.collect::<Vec<_>>(),
        ));

        let mut level = || {
            let window = output
                .by_ref()
                .take(BLOCK_SAMPLES * 16)
                .skip(BLOCK_SAMPLES * 8);
            let mut left_peak: f32 = 0.0;
            for (index, sample) in window.enumerate() {
                if index % 2 == 0 {
                    left_peak = left_peak.max(sample.abs());
                } else {
                    assert_eq!(sample, 0.0);
                }
            }
            left_peak
        };
        assert!((level() - 0.25).abs() < 0.002);
        let mut mixer = AudioMixer2D::default();
        mixer.music.equalizer = AudioEqualizer2D {
            enabled: true,
            mid_db: 6.0,
            ..Default::default()
        };
        input.set_processing(&mixer, false);
        assert!((level() - 0.4988).abs() < 0.002);
        mixer.master.equalizer = AudioEqualizer2D {
            enabled: true,
            mid_db: -6.0,
            ..Default::default()
        };
        input.set_processing(&mixer, false);
        assert!((level() - 0.25).abs() < 0.002);
        mixer.music.equalizer.enabled = false;
        input.set_processing(&mixer, false);
        assert!((level() - 0.1253).abs() < 0.002);
        Ok(())
    }
}
