use super::{
    AudioCompressor2D, AudioEqualizer2D, AudioFilters2D, AudioGroup2D, AudioLimiter2D,
    AudioMixer2D, AudioMixerChannel2D,
    controls::{MixerControl2D, fader_db, fader_gain},
};
use anyhow::{Result, ensure};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// How a destination snapshot changes a parameter over the transition interval.
#[derive(Clone, Copy, Default, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum MixerTransitionCurve2D {
    #[default]
    Linear,
    Smoothstep,
    Squared,
    SquareRoot,
    Attenuation,
    BrickwallStart,
    BrickwallEnd,
}
impl MixerTransitionCurve2D {
    fn progress(self, t: f32) -> f64 {
        match self {
            Self::Linear | Self::Attenuation => f64::from(t),
            Self::Smoothstep => f64::from(t * t * (3. - 2. * t)),
            Self::Squared => f64::from(t * t),
            Self::SquareRoot => f64::from(t.sqrt()),
            Self::BrickwallStart => f64::from(t > 1e-9),
            Self::BrickwallEnd => f64::from(t >= 1. || t.is_nan()),
        }
    }
}

// The mixer represents each weighted contribution in octaves. Its log/exp
// approximations also apply to weights, including those at the endpoints.
fn mixer_log2(value: f32) -> f32 {
    let bits = value.to_bits();
    let exponent = ((bits as i32) >> 23) as f32 - 127.;
    let fraction = f32::from_bits((bits & 0x807f_ffff) | 0x3f80_0000) - 1.;
    let linear = exponent + f32::from_bits(0x3fb8_0d57) * fraction;
    linear
        + fraction
            * fraction
            * (f32::from_bits(0x3e47_0bd9) * fraction + f32::from_bits(0xbf21_dda4))
}

fn mixer_exp2(octaves: f32) -> f32 {
    let octaves = octaves.max(-127.);
    let whole = octaves.floor();
    let fraction = octaves - whole;
    let scale = f32::from_bits((whole as i32 as u32).wrapping_add(127) << 23);
    scale
        * ((1. + f32::from_bits(0x3f2e_a941) * fraction)
            + fraction * fraction * f32::from_bits(0x3ea2_ad7f))
}

fn attenuation(from: f32, to: f32, t: f32) -> f32 {
    if from == to {
        return from;
    }
    let weighted =
        |level, weight| mixer_exp2(level * f32::from_bits(0x3e2a_152d) + mixer_log2(weight));
    f32::from_bits(0x40c0_a8c2) * mixer_log2(weighted(from, 1. - t) + weighted(to, t))
}

/// Channel faders keyed by persistent mixer group IDs.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct MixerSnapshot2D {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    owner: Option<super::MixerAssetId>,
    #[serde(default, skip_serializing_if = "HashMap::is_empty")]
    pub curves: HashMap<AudioGroup2D, HashMap<MixerControl2D, MixerTransitionCurve2D>>,
    #[serde(default, skip_serializing_if = "HashMap::is_empty")]
    pub effects: HashMap<AudioGroup2D, MixerSnapshotEffects2D>,
    pub volumes: HashMap<AudioGroup2D, f32>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct MixerSnapshotEffects2D {
    pub filters: AudioFilters2D,
    pub equalizer: AudioEqualizer2D,
    pub compressor: AudioCompressor2D,
    pub limiter: AudioLimiter2D,
}
impl MixerSnapshotEffects2D {
    fn capture(c: &AudioMixerChannel2D) -> Self {
        Self {
            filters: c.filters,
            equalizer: c.equalizer,
            compressor: c.compressor,
            limiter: c.limiter,
        }
    }
    fn apply(self, c: &mut AudioMixerChannel2D) {
        c.filters = self.filters;
        c.equalizer = self.equalizer;
        c.compressor = self.compressor;
        c.limiter = self.limiter;
    }
    fn valid(self) -> bool {
        [self.filters.high_pass_hz, self.filters.low_pass_hz]
            .into_iter()
            .flatten()
            .all(|v| (AudioFilters2D::MIN_HZ..=AudioFilters2D::MAX_HZ).contains(&v))
            && self.equalizer.has_valid_settings()
            && self.compressor.has_valid_settings()
            && self.limiter.has_valid_settings()
    }
    fn blend(weighted: &[(Self, f64)]) -> Self {
        let mut result = AudioMixerChannel2D::default();
        for &(_, parameter) in MixerControl2D::PARAMETERS {
            if parameter == MixerControl2D::VolumeDb {
                continue;
            }
            let value = weighted
                .iter()
                .map(|(effects, w)| {
                    let mut c = AudioMixerChannel2D::default();
                    effects.apply(&mut c);
                    f64::from(parameter.value(&c)) * w
                })
                .sum::<f64>() as f32;
            parameter.apply(&mut result, value);
        }
        let enabled = |test: fn(&Self) -> bool| {
            weighted
                .iter()
                .filter(|(fx, _)| test(fx))
                .map(|(_, w)| w)
                .sum::<f64>()
                >= 0.5
        };
        if result.filters.high_pass_hz.is_some_and(f32::is_finite)
            && !enabled(|e| e.filters.high_pass_hz.is_some())
        {
            result.filters.high_pass_hz = None;
        }
        if result.filters.low_pass_hz.is_some_and(f32::is_finite)
            && !enabled(|e| e.filters.low_pass_hz.is_some())
        {
            result.filters.low_pass_hz = None;
        }
        result.equalizer.enabled = enabled(|e| e.equalizer.enabled);
        result.compressor.enabled = enabled(|e| e.compressor.enabled);
        result.limiter.enabled = enabled(|e| e.limiter.enabled);
        Self::capture(&result)
    }
}

impl MixerSnapshot2D {
    pub(super) fn belongs_to(&self, id: super::MixerAssetId) -> bool {
        self.owner.is_none_or(|owner| owner == id)
    }
    pub(super) fn adopt_legacy_owner(&mut self, id: super::MixerAssetId) {
        self.owner.get_or_insert(id);
    }

    pub fn transition_to(
        &self,
        mixer: &mut AudioMixer2D,
        seconds: f32,
    ) -> Result<MixerTransition2D> {
        MixerTransition2D::start_snapshot(mixer, self, seconds)
    }

    pub(super) fn valid(&self) -> bool {
        self.effects.values().all(|effect| effect.valid())
            && self
                .volumes
                .values()
                .all(|gain| (0.0..=AudioMixerChannel2D::MAX_GAIN).contains(gain))
    }

    pub fn capture(mixer: &AudioMixer2D) -> Self {
        Self {
            owner: Some(mixer.id),
            curves: HashMap::new(),
            effects: mixer
                .groups()
                .filter_map(|g| {
                    mixer
                        .channel(g)
                        .map(|c| (g, MixerSnapshotEffects2D::capture(c)))
                })
                .collect(),
            volumes: mixer
                .groups()
                .filter_map(|g| mixer.channel(g).map(|c| (g, c.volume)))
                .collect(),
        }
    }
}

struct ParameterTransition {
    group: AudioGroup2D,
    parameter: MixerControl2D,
    from: Option<f32>,
    to: Option<f32>,
    curve: MixerTransitionCurve2D,
}

impl ParameterTransition {
    fn read(parameter: MixerControl2D, channel: &AudioMixerChannel2D) -> Option<f32> {
        match parameter {
            MixerControl2D::VolumeDb => Some(channel.volume),
            MixerControl2D::HighPassHz => channel.filters.high_pass_hz,
            MixerControl2D::LowPassHz => channel.filters.low_pass_hz,
            _ => Some(parameter.value(channel)),
        }
    }

    fn apply(&self, channel: &mut AudioMixerChannel2D, t: f32) {
        let fallback = match self.parameter {
            MixerControl2D::LowPassHz => AudioFilters2D::MAX_HZ,
            MixerControl2D::HighPassHz => AudioFilters2D::MIN_HZ,
            _ => 0.,
        };
        let from = f64::from(self.from.unwrap_or(fallback));
        let progress = self.curve.progress(t);
        let target = f64::from(self.to.unwrap_or(fallback));
        let sample = if self.curve == MixerTransitionCurve2D::Attenuation {
            let from = from as f32;
            let to = target as f32;
            if from == to {
                f64::from(from)
            } else if self.parameter == MixerControl2D::VolumeDb {
                f64::from(fader_gain(attenuation(fader_db(from), fader_db(to), t)))
            } else {
                f64::from(attenuation(from, to, t))
            }
        } else if from.is_nan() {
            f64::NAN
        } else if progress == 0. {
            from
        } else if progress == 1. {
            target
        } else if target.is_nan() {
            f64::NAN
        } else if self.parameter == MixerControl2D::VolumeDb {
            // Stored faders are amplitude multipliers. Unity curves operate on the fader in dB.
            let start_db = f64::from(fader_db(from as f32));
            let end_db = f64::from(fader_db(target as f32));
            f64::from(fader_gain(
                (start_db + (end_db - start_db) * progress) as f32,
            ))
        } else {
            from + (target - from) * progress
        };
        let value = sample as f32;
        let enabled = (1. - progress) * f64::from(self.from.is_some())
            + progress * f64::from(self.to.is_some());
        match self.parameter {
            MixerControl2D::VolumeDb => channel.volume = value,
            MixerControl2D::HighPassHz => {
                channel.filters.high_pass_hz = (enabled >= 0.5).then_some(value)
            }
            MixerControl2D::LowPassHz => {
                channel.filters.low_pass_hz = (enabled >= 0.5).then_some(value)
            }
            control => control.apply(channel, value),
        }
    }
}

pub struct MixerTransition2D {
    overrides: Vec<ParameterTransition>,

    effects: Vec<(AudioGroup2D, MixerSnapshotEffects2D, MixerSnapshotEffects2D)>,
    progress: f32,
    duration: f32,
}

impl MixerTransition2D {
    /// Blend target faders using normalized nonnegative weights. A missing
    /// channel contributes its current value. An empty duration applies immediately.
    pub fn start(
        mixer: &mut AudioMixer2D,
        targets: &[(&MixerSnapshot2D, f32)],
        duration: f32,
    ) -> Result<Self> {
        match targets {
            [(snapshot, w)] if w.is_finite() && *w > 0. => {
                Self::start_snapshot(mixer, snapshot, duration)
            }
            _ => Self::transition_to_snapshots(mixer, targets, duration),
        }
    }

    /// The destination snapshot supplies a curve for each parameter.
    pub fn start_snapshot(
        mixer: &mut AudioMixer2D,
        snapshot: &MixerSnapshot2D,
        duration: f32,
    ) -> Result<Self> {
        Self::build(mixer, &[(snapshot, 1.)], duration, Some(snapshot))
    }

    /// Unity's array overload interpolates the weighted parameter values linearly,
    /// even for a one-element array whose snapshot has a transition override.
    pub fn transition_to_snapshots(
        mixer: &mut AudioMixer2D,
        targets: &[(&MixerSnapshot2D, f32)],
        duration: f32,
    ) -> Result<Self> {
        Self::build(mixer, targets, duration, None)
    }

    fn build(
        mixer: &mut AudioMixer2D,
        targets: &[(&MixerSnapshot2D, f32)],
        duration: f32,
        single: Option<&MixerSnapshot2D>,
    ) -> Result<Self> {
        ensure!(
            targets.iter().all(|(s, _)| s.valid()),
            "Invalid snapshot parameters"
        );
        ensure!(
            targets.iter().all(|(s, _)| s.belongs_to(mixer.id)),
            "Snapshot belongs to a different mixer"
        );
        let duration = if duration < 0. { 0. } else { duration };
        let targets: Vec<_> = targets.iter().copied().filter(|(_, w)| *w > 0.).collect();
        // Unity computes the reciprocal and each normalized weight in single precision.
        let inverse_sum = targets.iter().map(|(_, w)| *w).sum::<f32>().recip();
        let targets: Vec<_> = targets
            .into_iter()
            .map(|(snapshot, weight)| (snapshot, weight * inverse_sum))
            .collect();
        let effects = mixer
            .groups()
            .filter_map(|g| {
                if !targets.is_empty() && !targets.iter().any(|(s, _)| s.effects.contains_key(&g)) {
                    return None;
                }
                let from = MixerSnapshotEffects2D::capture(mixer.channel(g)?);
                let weighted = targets
                    .iter()
                    .map(|(s, w)| (s.effects.get(&g).copied().unwrap_or(from), f64::from(*w)))
                    .collect::<Vec<_>>();
                Some((g, from, MixerSnapshotEffects2D::blend(&weighted)))
            })
            .collect();
        let mut overrides = Vec::new();
        for group in mixer.groups() {
            let Some(channel) = mixer.channel(group) else {
                continue;
            };
            for &(_, parameter) in MixerControl2D::PARAMETERS {
                let curve = single
                    .and_then(|s| s.curves.get(&group))
                    .and_then(|curves| curves.get(&parameter))
                    .copied();
                if parameter != MixerControl2D::VolumeDb && curve.is_none() {
                    continue;
                }
                let from = ParameterTransition::read(parameter, channel);
                let to = if parameter == MixerControl2D::VolumeDb {
                    let gain = channel.volume;
                    if let Some(snapshot) = single {
                        Some(snapshot.volumes.get(&group).copied().unwrap_or(gain))
                    } else {
                        let db = targets
                            .iter()
                            .map(|(snapshot, weight)| {
                                fader_db(snapshot.volumes.get(&group).copied().unwrap_or(gain))
                                    * weight
                            })
                            .sum::<f32>();
                        Some(if db.is_finite() && db <= -80. {
                            0.
                        } else {
                            fader_gain(db)
                        })
                    }
                } else if let Some(fx) = single.and_then(|s| s.effects.get(&group)) {
                    let mut target = AudioMixerChannel2D::default();
                    fx.apply(&mut target);
                    ParameterTransition::read(parameter, &target)
                } else {
                    from
                };
                let curve = curve.unwrap_or_default();
                overrides.push(ParameterTransition {
                    group,
                    parameter,
                    from,
                    to,
                    curve,
                });
            }
        }
        let mut fade = Self {
            overrides,
            effects,
            progress: 0.,
            duration,
        };
        fade.advance(mixer, 0.0);
        Ok(fade)
    }
    /// Returns true once the final fader positions have been written.
    pub fn advance(&mut self, mixer: &mut AudioMixer2D, dt: f32) -> bool {
        if self.duration == 0. {
            self.progress = 1.;
        } else if dt.is_finite() && dt > 0. {
            self.progress += dt / self.duration;
            if self.progress > 1. {
                self.progress = 1.;
            }
        }
        let t = self.progress;
        for &(group, from, to) in &self.effects {
            if let Some(channel) = mixer.channel_mut(group) {
                let fx = if t == 1. && from.valid() {
                    to
                } else if t == 0. {
                    from
                } else {
                    MixerSnapshotEffects2D::blend(&[(from, 1. - f64::from(t)), (to, f64::from(t))])
                };
                fx.apply(channel);
            }
        }
        for parameter in &self.overrides {
            if let Some(channel) = mixer.channel_mut(parameter.group) {
                parameter.apply(channel, t);
            }
        }
        t >= 1.0
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn attenuation_matches_synchronized_unity_progress() -> Result<()> {
        for row in include_str!("testdata/unity_attenuation_progress.tsv")
            .lines()
            .skip(1)
        {
            let fields: Vec<_> = row.split('\t').collect();
            let from: f32 = fields[0].parse()?;
            let to: f32 = fields[1].parse()?;
            let progress: f32 = fields[2].parse()?;
            let expected: f32 = fields[3].parse()?;
            let mut mixer = AudioMixer2D::default();
            mixer.master.volume = fader_gain(from);
            let mut target = MixerSnapshot2D::capture(&mixer);
            target.volumes.insert(AudioGroup2D::Master, fader_gain(to));
            target
                .curves
                .entry(AudioGroup2D::Master)
                .or_default()
                .insert(
                    MixerControl2D::VolumeDb,
                    MixerTransitionCurve2D::Attenuation,
                );
            let mut fade = target.transition_to(&mut mixer, 1.)?;
            fade.advance(&mut mixer, progress);
            let actual = fader_db(mixer.master.volume);
            assert!((actual - expected).abs() < 2e-5, "{row}: {actual}");
        }
        Ok(())
    }
    #[test]
    fn attenuation_endpoints_match_unity() -> Result<()> {
        let mut mixer = AudioMixer2D::default();
        for row in include_str!("testdata/unity_attenuation_endpoints.tsv")
            .lines()
            .skip(1)
        {
            let (target, measured) = row.split_once('\t').unwrap();
            let mut snapshot = MixerSnapshot2D::capture(&mixer);
            snapshot
                .volumes
                .insert(AudioGroup2D::Master, fader_gain(target.parse()?));
            snapshot
                .curves
                .entry(AudioGroup2D::Master)
                .or_default()
                .insert(
                    MixerControl2D::VolumeDb,
                    MixerTransitionCurve2D::Attenuation,
                );
            let mut fade = snapshot.transition_to(&mut mixer, 0.005)?;
            assert!(fade.advance(&mut mixer, 0.08));
            let actual = fader_db(mixer.master.volume);
            assert!(
                (actual - measured.parse::<f32>()?).abs() < 0.00002,
                "{row}: {actual}"
            );
        }
        Ok(())
    }
    #[test]
    fn readback_matches_unity_at_both_ends_of_weight_range() -> Result<()> {
        for line in include_str!("testdata/unity_snapshot_weight_limits.tsv")
            .lines()
            .skip(1)
        {
            let fields: Vec<_> = line.split('\t').collect();
            let mut mixer = AudioMixer2D::default();
            mixer.expose_control("Gain", AudioGroup2D::Master, MixerControl2D::VolumeDb)?;
            mixer.master.volume = fader_gain(-12.);
            let low = MixerSnapshot2D::capture(&mixer);
            mixer.master.volume = fader_gain(12.);
            let high = MixerSnapshot2D::capture(&mixer);
            let tiny = f32::from_bits(1);
            let targets = match fields[0] {
                "MaxPair" => vec![(&high, f32::MAX), (&low, f32::MAX)],
                "MaxSingle" => vec![(&low, f32::MAX)],
                "TinyPair" => vec![(&high, tiny), (&low, tiny)],
                "TinySingle" => vec![(&low, tiny)],
                "UnequalMax" => vec![(&high, f32::MAX), (&low, f32::MAX / 2.)],
                _ => panic!("{line}"),
            };
            let mut fade = MixerTransition2D::transition_to_snapshots(&mut mixer, &targets, 1.)?;
            fade.advance(&mut mixer, fields[1].parse()?);
            let actual = mixer.get_float("Gain");
            assert_eq!(actual.is_some(), fields[3] == "True", "{line}: {actual:?}");
            if let Some(actual) = actual {
                let native: f32 = fields[2].parse()?;
                assert!(
                    (actual - native).abs() < 0.1 || (actual.is_nan() && native.is_nan()),
                    "{line}: {actual}"
                );
            }
            assert!(mixer.gain(AudioGroup2D::Master).is_finite());
        }
        Ok(())
    }
    #[test]
    fn nonfinite_weights_and_durations_follow_fresh_unity_mixers() -> Result<()> {
        for line in include_str!("testdata/unity_snapshot_nonfinite.tsv")
            .lines()
            .skip(1)
        {
            let fields: Vec<_> = line.split('\t').collect();
            let mut mixer = AudioMixer2D::default();
            mixer.master.volume = 10_f32.powf(-12. / 20.);
            let dest = MixerSnapshot2D::capture(&mixer);
            mixer.master.volume = 10_f32.powf(12. / 20.);
            let (weight, time) = match fields[0] {
                "NaNWeight" => (f32::NAN, 1.),
                "InfWeight" => (f32::INFINITY, 1.),
                "NegInfWeight" => (f32::NEG_INFINITY, 1.),
                "NaNTime" => (1., f32::NAN),
                "InfTime" => (1., f32::INFINITY),
                "NegInfTime" => (1., f32::NEG_INFINITY),
                _ => panic!("{line}"),
            };
            mixer.expose_control("Gain", AudioGroup2D::Master, MixerControl2D::VolumeDb)?;
            mixer.expose_control("Ratio", AudioGroup2D::Master, MixerControl2D::Ratio)?;
            let mut fade =
                MixerTransition2D::transition_to_snapshots(&mut mixer, &[(&dest, weight)], time)?;
            fade.advance(&mut mixer, fields[1].parse()?);
            let native: f32 = fields[2].parse()?;
            let actual = mixer.get_float("Gain").unwrap();
            if native.is_nan() {
                assert!(
                    actual.is_nan() && mixer.get_float("Ratio").unwrap().is_nan(),
                    "{line}"
                );
                assert_eq!(mixer.gain(AudioGroup2D::Master), 0.);
                assert!(mixer.set_float("Gain", -6.));
                assert_eq!(mixer.get_float("Gain"), Some(-6.));
                assert!(mixer.gain(AudioGroup2D::Master).is_finite());
                mixer.clear_float("Gain");
                assert!(mixer.get_float("Gain").unwrap().is_nan());
                // In Play Mode the nonfinite starting value survives both forms of retarget.
                let mut next = if time.is_nan() {
                    dest.transition_to(&mut mixer, 0.)?
                } else {
                    MixerTransition2D::transition_to_snapshots(&mut mixer, &[(&dest, 1.)], 1.)?
                };
                next.advance(&mut mixer, 1.1);
                assert!(mixer.get_float("Gain").unwrap().is_nan());
                assert!(mixer.get_float("Ratio").unwrap().is_nan());
            } else {
                assert!((actual - native).abs() < 0.1, "{line}: {actual}");
            }
        }
        Ok(())
    }
    #[test]
    fn foreign_snapshot_is_rejected_even_with_zero_weight() -> Result<()> {
        let other = AudioMixer2D::default();
        let foreign = MixerSnapshot2D::capture(&other);
        let mut mixer = AudioMixer2D::default();
        mixer.master.volume = 0.25;
        let local = MixerSnapshot2D::capture(&mixer);
        for weight in [0., 1.] {
            assert!(
                MixerTransition2D::transition_to_snapshots(
                    &mut mixer,
                    &[(&local, 1.), (&foreign, weight)],
                    0.
                )
                .is_err()
            );
            assert_eq!(mixer.master.volume, 0.25);
        }
        let mut preview = mixer.clone();
        assert!(
            local
                .transition_to(&mut preview, 0.)?
                .advance(&mut preview, 0.)
        );
        Ok(())
    }
    #[test]
    fn empty_weights_and_nonpositive_durations_match_unity() -> Result<()> {
        for (reference, is_numeric) in [
            (include_str!("testdata/unity_snapshot_empty.tsv"), false),
            (
                include_str!("testdata/unity_snapshot_empty_numeric.tsv"),
                true,
            ),
        ] {
            for line in reference.lines().skip(1) {
                let fields: Vec<_> = line.split('\t').collect();
                let mut mixer = AudioMixer2D::default();
                mixer.master.volume = 10_f32.powf(-12. / 20.);
                mixer.master.compressor.ratio = 1.;
                let target = MixerSnapshot2D::capture(&mixer);
                mixer.master.compressor.ratio = 2.;
                mixer.master.volume = 10_f32.powf(12. / 20.);
                let mut fade = match fields[0] {
                    "Zero" => MixerTransition2D::transition_to_snapshots(
                        &mut mixer,
                        &[(&target, 0.)],
                        1.,
                    )?,
                    "Negative" => MixerTransition2D::transition_to_snapshots(
                        &mut mixer,
                        &[(&target, -1.)],
                        1.,
                    )?,
                    "Empty" => MixerTransition2D::transition_to_snapshots(&mut mixer, &[], 1.)?,
                    "NegativeDurationDirect" => target.transition_to(&mut mixer, -1.)?,
                    "NegativeDurationArray" => MixerTransition2D::transition_to_snapshots(
                        &mut mixer,
                        &[(&target, 1.)],
                        -1.,
                    )?,
                    "Instant" => target.transition_to(&mut mixer, 0.)?,
                    _ => panic!("{line}"),
                };
                fade.advance(&mut mixer, fields[1].parse()?);
                let actual = if is_numeric {
                    mixer.master.compressor.ratio
                } else {
                    20. * mixer.master.volume.log10()
                };
                assert!(
                    (actual - fields[2].parse::<f32>()?).abs() < 0.1,
                    "{line}: {actual}"
                );
            }
        }
        Ok(())
    }
    #[test]
    fn retargets_from_current_gain_above_and_below_zero_db() -> Result<()> {
        for line in include_str!("testdata/unity_snapshot_retarget.tsv")
            .lines()
            .skip(1)
        {
            let fields: Vec<_> = line.split('\t').collect();
            let mut mixer = AudioMixer2D::default();
            mixer.master.volume = 10_f32.powf(12. / 20.);
            let loud = MixerSnapshot2D::capture(&mixer);
            let mut source = loud.clone();
            source.volumes.insert(AudioGroup2D::Master, 0.1);
            let mut fade = MixerTransition2D::start_snapshot(&mut mixer, &source, 1.)?;
            if fields[0] != "Default" {
                let interrupt_db: f32 = fields[1].parse()?;
                fade.advance(&mut mixer, (12. - interrupt_db) / 32.);
                let mut squared = source.clone();
                squared
                    .volumes
                    .insert(AudioGroup2D::Master, 10_f32.powf(-12. / 20.));
                squared
                    .curves
                    .entry(AudioGroup2D::Master)
                    .or_default()
                    .insert(MixerControl2D::VolumeDb, MixerTransitionCurve2D::Squared);
                fade = if fields[0] == "RetargetSingleAfter" {
                    MixerTransition2D::start_snapshot(&mut mixer, &squared, 1.)?
                } else {
                    MixerTransition2D::transition_to_snapshots(
                        &mut mixer,
                        &[(&squared, 0.75), (&loud, 0.25)],
                        1.,
                    )?
                };
            }
            fade.advance(&mut mixer, fields[2].parse()?);
            let actual = 20. * mixer.master.volume.log10();
            assert!(
                (actual - fields[3].parse::<f32>()?).abs() < 0.1,
                "{line}: {actual}"
            );
        }
        Ok(())
    }
    #[test]
    fn weighted_and_direct_entry_points_follow_unity_play_mode_samples() -> Result<()> {
        use MixerTransitionCurve2D::*;
        for line in include_str!("testdata/unity_snapshot_mixes.tsv")
            .lines()
            .skip(1)
        {
            let fields: Vec<_> = line.split('\t').collect();
            let (suite, case) = fields[0].split_once('/').unwrap();
            let mut mixer = AudioMixer2D::default();
            let mut make = |db: f32, curve: Option<MixerTransitionCurve2D>| {
                mixer.master.volume = 10_f32.powf(db / 20.);
                let mut s = MixerSnapshot2D::capture(&mixer);
                if let Some(curve) = curve {
                    s.curves
                        .entry(AudioGroup2D::Master)
                        .or_default()
                        .insert(MixerControl2D::VolumeDb, curve);
                }
                s
            };
            let source = make(-20., None);
            let sq = make(-12., Some(Squared));
            let jump = make(0., Some(BrickwallStart));
            let linear = make(0., Some(Linear));
            mixer.master.volume = if suite == "weights" { 1. } else { 0.1 };
            let targets = match (suite, case) {
                ("mixed", "SquaredFirst") => vec![(&sq, 0.5), (&jump, 0.5)],
                ("mixed", "StartFirst") => vec![(&jump, 0.5), (&sq, 0.5)],
                ("mixed", "SquaredZero") => vec![(&sq, 0.), (&jump, 1.)],
                ("mixed", "StartZero") => vec![(&sq, 1.), (&jump, 0.)],
                ("mixed", "SquaredMajority") => vec![(&sq, 0.75), (&jump, 0.25)],
                ("mixed", "SquaredMinority") => vec![(&sq, 0.25), (&jump, 0.75)],
                ("mixed", "BothLinear") => vec![(&source, 0.5), (&linear, 0.5)],
                ("single-array", "SingleSquared") => vec![(&sq, 1.)],
                ("single-array", "SingleJump") => vec![(&jump, 1.)],
                ("single-array", "Half") => vec![(&jump, 0.5)],
                ("single-array", "Double") => vec![(&jump, 2.)],
                ("single-array", "Duplicate") => vec![(&jump, 0.5), (&jump, 0.5)],
                ("weights", "Default") => vec![],
                ("weights", "Quarter") => vec![(&source, 0.25)],
                ("weights", "Double") => vec![(&source, 2.)],
                ("weights", "Zero") => vec![(&source, 0.)],
                ("weights", "Negative") => vec![(&source, -1.)],
                ("weights", "NegativeMix") => vec![(&source, -1.), (&sq, 2.)],
                _ => panic!("{line}"),
            };
            let mut fade = if case == "Default" {
                MixerTransition2D::start_snapshot(&mut mixer, &source, 1.)?
            } else {
                MixerTransition2D::transition_to_snapshots(&mut mixer, &targets, 1.)?
            };
            fade.advance(&mut mixer, fields[1].parse()?);
            let actual = 20. * mixer.master.volume.log10();
            assert!(
                (actual - fields[2].parse::<f32>()?).abs() < 0.1,
                "{line}: {actual}"
            );
        }
        Ok(())
    }
    #[test]
    fn snapshot_faders_follow_unity_play_mode_samples() -> Result<()> {
        use MixerTransitionCurve2D::*;
        for line in include_str!("testdata/unity_snapshot_curves.tsv")
            .lines()
            .skip(1)
        {
            let mut fields = line.split('\t');
            let parameter = fields.next().unwrap();
            let curve = match fields.next().unwrap() {
                "Lerp" => Linear,
                "Squared" => Squared,
                "SquareRoot" => SquareRoot,
                "Smoothstep" => Smoothstep,
                "BrickwallStart" => BrickwallStart,
                "BrickwallEnd" => BrickwallEnd,
                "Attenuation" => Attenuation,
                other => panic!("{other}"),
            };
            let seconds = fields.next().unwrap().parse()?;
            let reference: f32 = fields.next().unwrap().parse()?;
            let mut mixer = AudioMixer2D::default();
            mixer.master.volume = if parameter == "extremes" { 10. } else { 1. };
            mixer.master.compressor.ratio = 2.;
            let mut target = MixerSnapshot2D::capture(&mixer);
            let control = if parameter == "numeric" {
                MixerControl2D::Ratio
            } else {
                MixerControl2D::VolumeDb
            };
            target
                .curves
                .entry(AudioGroup2D::Master)
                .or_default()
                .insert(control, curve);
            mixer.master.volume = if parameter == "extremes" { 0.0001 } else { 0.1 };
            mixer.master.compressor.ratio = 1.;
            let mut fade = target.transition_to(&mut mixer, 1.)?;
            fade.advance(&mut mixer, seconds);
            let actual = if parameter == "numeric" {
                mixer.master.compressor.ratio
            } else {
                20. * mixer.master.volume.log10()
            };
            assert!((actual - reference).abs() < 0.1, "{line}: {actual}");
        }
        Ok(())
    }
    #[test]
    fn snapshot_curves_are_per_destination_group_and_parameter() -> Result<()> {
        use MixerControl2D::{HighPassHz, Ratio, VolumeDb};
        use MixerTransitionCurve2D::{BrickwallEnd, BrickwallStart};
        let group = AudioGroup2D::Master;
        let mut mixer = AudioMixer2D::default();
        mixer.master.volume = 0.;
        mixer.master.filters.high_pass_hz = Some(350.);
        mixer.master.compressor.ratio = 12.;
        mixer.save_snapshot("Quiet");
        mixer.find_snapshot_mut("Quiet").unwrap().curves.insert(
            group,
            HashMap::from([
                (VolumeDb, BrickwallStart),
                (HighPassHz, BrickwallStart),
                (Ratio, BrickwallEnd),
            ]),
        );
        mixer.save_snapshot("Quiet");
        let restored: AudioMixer2D = ron::from_str(&ron::to_string(&mixer)?)?;
        let quiet = restored.find_snapshot("Quiet").unwrap();
        mixer.master.volume = 1.;
        mixer.master.filters.high_pass_hz = None;
        mixer.master.compressor.ratio = 2.;
        let mut fade = MixerTransition2D::start(&mut mixer, &[(quiet, 1.)], 2.)?;
        assert_eq!(mixer.master.volume, 1.);
        assert!(!fade.advance(&mut mixer, 2e-9));
        assert_eq!(mixer.master.volume, 1.);
        assert!(!fade.advance(&mut mixer, 2e-9));
        assert_eq!(
            (
                mixer.master.volume,
                mixer.master.filters.high_pass_hz,
                mixer.master.compressor.ratio
            ),
            (0., Some(350.), 2.)
        );
        assert!(!fade.advance(&mut mixer, 1.9));
        assert_eq!(mixer.master.compressor.ratio, 2.);
        assert!(fade.advance(&mut mixer, 0.2));
        assert_eq!(mixer.master.compressor.ratio, 12.);
        let mut loud = quiet.clone();
        loud.curves.clear();
        loud.volumes.insert(group, 1.);
        mixer.master.volume = 0.5;
        let mut fade = MixerTransition2D::start(&mut mixer, &[(quiet, 1.), (&loud, 3.)], 1.)?;
        assert_eq!(mixer.master.volume, 0.5);
        assert!(!fade.advance(&mut mixer, 0.5));
        assert!((mixer.master.volume - 0.05_f32.sqrt()).abs() < 1e-6);
        assert!(fade.advance(&mut mixer, 0.5));
        assert!((mixer.master.volume - 0.1).abs() < 1e-6);
        Ok(())
    }
    #[test]
    fn snapshot_effects_retarget_under_an_exposed_master_parameter() -> Result<()> {
        let mut mixer = AudioMixer2D::default();
        mixer.master.compressor.enabled = true;
        mixer.master.compressor.ratio = 2.;
        mixer.master.filters.high_pass_hz = Some(100.);
        let low = MixerSnapshot2D::capture(&mixer);
        mixer.master.compressor.ratio = 10.;
        mixer.master.filters.high_pass_hz = Some(500.);
        mixer.expose_control("Ratio", AudioGroup2D::Master, MixerControl2D::Ratio)?;
        assert!(mixer.set_float("Ratio", 12.));
        let mut fade = MixerTransition2D::start(&mut mixer, &[(&low, 1.)], 2.)?;
        assert!(!fade.advance(&mut mixer, 1.));
        assert_eq!(mixer.master.filters.high_pass_hz, Some(300.));
        assert_eq!(mixer.master.compressor.ratio, 6.);
        assert_eq!(
            mixer
                .effective_channel(AudioGroup2D::Master)
                .unwrap()
                .compressor
                .ratio,
            12.
        );
        assert!(mixer.clear_float("Ratio"));
        assert_eq!(mixer.get_float("Ratio"), Some(6.));
        assert!(fade.advance(&mut mixer, 1.));
        assert_eq!(mixer.get_float("Ratio"), Some(2.));
        let legacy: MixerSnapshot2D = ron::from_str("(volumes:{Master:0.25})")?;
        MixerTransition2D::start(&mut mixer, &[(&legacy, 1.)], 0.)?;
        assert_eq!(mixer.master.volume, 0.25);
        assert_eq!(mixer.master.compressor.ratio, 2.);
        Ok(())
    }
    #[test]
    fn fader_snapshots_interpolate_and_can_be_retargeted() -> Result<()> {
        let mut mixer = AudioMixer2D::default();
        mixer.save_snapshot("Gameplay");
        let saved = ron::to_string(&mixer)?;
        let restored: AudioMixer2D = ron::from_str(&saved)?;
        let loud = restored.find_snapshot("Gameplay").unwrap().clone();
        assert!(restored.find_snapshot("Missing").is_none());
        let mut quiet = loud.clone();
        quiet.volumes.insert(AudioGroup2D::Music, 0.);
        let mut fade = MixerTransition2D::start(&mut mixer, &[(&quiet, 1.)], 2.)?;
        assert!(!fade.advance(&mut mixer, 1.));
        assert!((mixer.music.volume - 0.01).abs() < 1e-6);
        let mut cross = MixerTransition2D::start(&mut mixer, &[(&quiet, 1.), (&loud, 3.)], 1.)?;
        assert!(cross.advance(&mut mixer, 2.));
        assert!((mixer.music.volume - 0.1).abs() < 1e-6);
        Ok(())
    }
}
