//! Named mixer controls. Overrides take precedence over the current snapshot until cleared.
use super::{AudioFilters2D, AudioGroup2D, AudioMixer2D, AudioMixerChannel2D};
use anyhow::{Result, ensure};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum MixerControl2D {
    VolumeDb,
    HighPassHz,
    LowPassHz,
    EqLowDb,
    EqMidDb,
    EqHighDb,
    ThresholdDb,
    Ratio,
    AttackMs,
    ReleaseMs,
    MakeupDb,
    LimiterCeilingDb,
    LimiterReleaseMs,
}
// Finite faders are stored as gain. Preserve nonfinite snapshot values for GetFloat.
pub(super) fn fader_db(gain: f32) -> f32 {
    if gain.is_finite() {
        (20. * gain.log10()).max(-80.)
    } else {
        gain
    }
}
pub(super) fn fader_gain(db: f32) -> f32 {
    if db.is_finite() {
        10_f32.powf(db / 20.)
    } else {
        db
    }
}
impl MixerControl2D {
    pub const PARAMETERS: &'static [(&'static str, Self)] = &[
        ("Volume", Self::VolumeDb),
        ("High pass", Self::HighPassHz),
        ("Low pass", Self::LowPassHz),
        ("EQ low gain", Self::EqLowDb),
        ("EQ mid gain", Self::EqMidDb),
        ("EQ high gain", Self::EqHighDb),
        ("Compressor threshold", Self::ThresholdDb),
        ("Compressor ratio", Self::Ratio),
        ("Compressor attack", Self::AttackMs),
        ("Compressor release", Self::ReleaseMs),
        ("Compressor makeup", Self::MakeupDb),
        ("Limiter ceiling", Self::LimiterCeilingDb),
        ("Limiter release", Self::LimiterReleaseMs),
    ];
    fn range(self) -> std::ops::RangeInclusive<f32> {
        match self {
            Self::VolumeDb => -80.0..=20.0,
            Self::HighPassHz | Self::LowPassHz => AudioFilters2D::MIN_HZ..=AudioFilters2D::MAX_HZ,
            Self::EqLowDb => super::AudioEqualizer2D::GAIN_DB,
            Self::EqMidDb => super::AudioEqualizer2D::GAIN_DB,
            Self::EqHighDb => super::AudioEqualizer2D::GAIN_DB,
            Self::ThresholdDb => super::AudioCompressor2D::THRESHOLD_DB,
            Self::Ratio => super::AudioCompressor2D::RATIO,
            Self::AttackMs => super::AudioCompressor2D::ATTACK_MS,
            Self::ReleaseMs => super::AudioCompressor2D::RELEASE_MS,
            Self::MakeupDb => super::AudioCompressor2D::MAKEUP_DB,
            Self::LimiterCeilingDb => super::AudioLimiter2D::CEILING_DB,
            Self::LimiterReleaseMs => super::AudioLimiter2D::RELEASE_MS,
        }
    }
    pub(super) fn value(self, channel: &AudioMixerChannel2D) -> f32 {
        match self {
            Self::VolumeDb => fader_db(channel.volume),
            Self::HighPassHz => channel
                .filters
                .high_pass_hz
                .unwrap_or(AudioFilters2D::MIN_HZ),
            Self::LowPassHz => channel
                .filters
                .low_pass_hz
                .unwrap_or(AudioFilters2D::MAX_HZ),
            Self::EqLowDb => channel.equalizer.low_db,
            Self::EqMidDb => channel.equalizer.mid_db,
            Self::EqHighDb => channel.equalizer.high_db,
            Self::ThresholdDb => channel.compressor.threshold_db,
            Self::Ratio => channel.compressor.ratio,
            Self::AttackMs => channel.compressor.attack_ms,
            Self::ReleaseMs => channel.compressor.release_ms,
            Self::MakeupDb => channel.compressor.makeup_db,
            Self::LimiterCeilingDb => channel.limiter.ceiling_db,
            Self::LimiterReleaseMs => channel.limiter.release_ms,
        }
    }
    pub(super) fn apply(self, channel: &mut AudioMixerChannel2D, value: f32) {
        match self {
            Self::VolumeDb => channel.volume = 10_f32.powf(value / 20.),
            Self::HighPassHz => channel.filters.high_pass_hz = Some(value),
            Self::LowPassHz => channel.filters.low_pass_hz = Some(value),
            Self::EqLowDb => channel.equalizer.low_db = value,
            Self::EqMidDb => channel.equalizer.mid_db = value,
            Self::EqHighDb => channel.equalizer.high_db = value,
            Self::ThresholdDb => channel.compressor.threshold_db = value,
            Self::Ratio => channel.compressor.ratio = value,
            Self::AttackMs => channel.compressor.attack_ms = value,
            Self::ReleaseMs => channel.compressor.release_ms = value,
            Self::MakeupDb => channel.compressor.makeup_db = value,
            Self::LimiterCeilingDb => channel.limiter.ceiling_db = value,
            Self::LimiterReleaseMs => channel.limiter.release_ms = value,
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct ExposedMixerControl2D {
    pub group: AudioGroup2D,
    pub control: MixerControl2D,
}
impl AudioMixer2D {
    pub fn exposed_name(&self, group: AudioGroup2D, control: MixerControl2D) -> Option<&str> {
        self.exposed
            .iter()
            .find(|(_, b)| b.group == group && b.control == control)
            .map(|(name, _)| name.as_str())
    }
    pub fn unexpose_control(&mut self, name: &str) -> bool {
        self.overrides.remove(name);
        self.exposed.remove(name).is_some()
    }
    pub(super) fn validate_exposed_controls(&self) -> Result<()> {
        let mut seen = std::collections::HashSet::new();
        for (name, b) in &self.exposed {
            ensure!(
                !name.trim().is_empty()
                    && name.trim() == name
                    && self.channel(b.group).is_some()
                    && seen.insert((b.group, b.control)),
                "Invalid exposed mixer parameter"
            );
        }
        Ok(())
    }
    pub fn expose_control(
        &mut self,
        name: impl Into<String>,
        group: AudioGroup2D,
        control: MixerControl2D,
    ) -> Result<()> {
        let name = name.into();
        ensure!(
            !name.trim().is_empty() && name.trim() == name && self.channel(group).is_some(),
            "Invalid mixer parameter"
        );
        let target = ExposedMixerControl2D { group, control };
        ensure!(
            !self.exposed.iter().any(|(n, t)| n != &name && *t == target),
            "Mixer control already exposed"
        );
        self.overrides.remove(&name);
        self.exposed.insert(name, target);
        Ok(())
    }
    pub fn set_float(&mut self, name: &str, value: f32) -> bool {
        if !self.exposed.contains_key(name) {
            return false;
        }
        if value == f32::NEG_INFINITY {
            return self.clear_float(name);
        }
        self.overrides.insert(name.to_owned(), value);
        true
    }
    pub fn clear_float(&mut self, name: &str) -> bool {
        if !self.exposed.contains_key(name) {
            return false;
        }
        self.overrides.remove(name);
        true
    }
    pub fn get_float(&self, name: &str) -> Option<f32> {
        if let Some(&v) = self.overrides.get(name) {
            return Some(v);
        }
        let target = self.exposed.get(name)?;
        let c = self.channel(target.group)?;
        let value = target.control.value(c);
        (value != f32::NEG_INFINITY).then_some(value)
    }
    pub(super) fn effective_channel(&self, group: AudioGroup2D) -> Option<AudioMixerChannel2D> {
        let mut channel = *self.channel(group)?;
        for (name, &value) in &self.overrides {
            let Some(target) = self.exposed.get(name).filter(|v| v.group == group) else {
                continue;
            };
            // Readback preserves the override. Only values entering the DSP use its working range.
            if !value.is_nan() {
                let range = target.control.range();
                target
                    .control
                    .apply(&mut channel, value.clamp(*range.start(), *range.end()));
            }
        }
        // Keep the readable parameter state, but pass a finite gain and usable filters to DSP.
        if !channel.volume.is_finite() {
            channel.volume = 0.;
        }
        channel.filters.high_pass_hz = channel.filters.high_pass_hz.filter(|v| v.is_finite());
        channel.filters.low_pass_hz = channel.filters.low_pass_hz.filter(|v| v.is_finite());
        Some(channel)
    }
    pub fn find_matching_groups(&self, part: &str) -> Vec<AudioGroup2D> {
        self.groups()
            .filter(|&g| {
                let mut path = self
                    .chain(g)
                    .map(|id| self.group_name(id))
                    .collect::<Vec<_>>();
                path.reverse();
                path.join("/").contains(part)
            })
            .collect()
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn overrides_follow_group_ids_and_clear_to_the_current_snapshot() -> Result<()> {
        let mut mixer = AudioMixer2D::default();
        let custom = mixer.add_group("Birds")?;
        mixer.set_group_parent(custom, AudioGroup2D::Sfx)?;
        let group = AudioGroup2D::Custom(custom);
        assert!(
            mixer.find_matching_groups("Sfx/Birds").contains(&group)
                || mixer.find_matching_groups("SFX/Birds").contains(&group)
        );
        mixer.expose_control("Bird volume", group, MixerControl2D::VolumeDb)?;
        assert!(mixer.set_float("Bird volume", -20.0));
        assert!((mixer.gain(group) - 0.1).abs() < 0.00001);
        mixer.channel_mut(group).unwrap().volume = 0.25;
        assert_eq!(mixer.get_float("Bird volume"), Some(-20.0));
        assert!(mixer.clear_float("Bird volume"));
        assert_eq!(mixer.gain(group), 0.25);
        for value in [21., 1000., f32::INFINITY, f32::NAN] {
            assert!(mixer.set_float("Bird volume", value));
            assert_eq!(
                mixer.get_float("Bird volume").unwrap().to_bits(),
                value.to_bits()
            );
            assert!(mixer.gain(group).is_finite());
        }
        assert!(mixer.set_float("Bird volume", f32::NEG_INFINITY));
        assert_eq!(mixer.gain(group), 0.25);
        mixer.remove_group(custom);
        assert!(mixer.get_float("Bird volume").is_none());
        Ok(())
    }
}
