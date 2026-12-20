use super::{filters::BusFilters, AudioFilters2D};
use crate::components::Transform;
use crate::object_components::{
    AudioChorus2D, AudioDistortion2D, AudioEcho2D, AudioHighPass2D, AudioLowPass2D, AudioReverb2D,
    AudioReverbZone2D,
};
use glam::Vec2;
use hecs::{Entity, World};

#[derive(Clone, Copy, Default, PartialEq)]
pub(super) struct SourceEffects {
    filters: AudioFilters2D,
    distortion: Option<AudioDistortion2D>,
    echo: Option<AudioEcho2D>,
    chorus: Option<AudioChorus2D>,
    reverb: f32,
}

impl SourceEffects {
    pub(super) fn for_voice(world: &World, entity: Entity, room: f32) -> Self {
        let mut source = Self {
            filters: AudioFilters2D {
                high_pass_hz: world
                    .get::<&AudioHighPass2D>(entity)
                    .ok()
                    .map(|filter| filter.cutoff_hz),
                low_pass_hz: world
                    .get::<&AudioLowPass2D>(entity)
                    .ok()
                    .map(|filter| filter.cutoff_hz),
            },
            distortion: world
                .get::<&AudioDistortion2D>(entity)
                .ok()
                .map(|filter| *filter),
            echo: world.get::<&AudioEcho2D>(entity).ok().map(|filter| *filter),
            chorus: world
                .get::<&AudioChorus2D>(entity)
                .ok()
                .map(|filter| *filter),
            reverb: world
                .get::<&AudioReverb2D>(entity)
                .ok()
                .map_or(room, |filter| filter.wet.max(room)),
        };
        source.distortion = source
            .distortion
            .filter(|value| value.is_valid() && value.wet > 0.0);
        source.echo = source
            .echo
            .filter(|value| value.is_valid() && value.wet > 0.0);
        source.chorus = source
            .chorus
            .filter(|value| value.is_valid() && value.wet > 0.0);
        source.reverb = source.reverb.clamp(0.0, 1.0);
        source
    }
}

pub(super) fn listener_reverb(world: &World, listener: Vec2) -> f32 {
    world
        .query::<(&Transform, &AudioReverbZone2D)>()
        .iter()
        .filter(|(_, (_, zone))| zone.is_valid())
        .filter_map(|(_, (transform, zone))| {
            let distance = listener.distance(transform.position.truncate());
            (distance < zone.radius).then(|| zone.wet * (1.0 - distance / zone.radius))
        })
        .fold(0.0, f32::max)
}

#[derive(Default)]
pub(super) struct EffectState {
    filters: BusFilters,
    echo: Delay,
    chorus: Delay,
    reverb: [Delay; 3],
    phase: f32,
}

impl EffectState {
    pub(super) fn process(
        &mut self,
        samples: &mut [f32],
        channels: u16,
        sample_rate: u32,
        config: SourceEffects,
    ) {
        self.filters
            .apply(samples, channels, sample_rate, config.filters, false);
        if let Some(distortion) = config.distortion {
            let normal = distortion.drive.tanh();
            for sample in samples.iter_mut() {
                let wet = (*sample * distortion.drive).tanh() / normal;
                *sample += (wet - *sample) * distortion.wet;
            }
        }
        let channels = usize::from(channels);
        let rate = sample_rate as f32;
        if let Some(echo) = config.echo {
            let frames = (echo.delay_ms * rate / 1000.0).round().max(1.0);
            self.echo.configure(frames as usize + 2, channels);
            for frame in samples.chunks_exact_mut(channels) {
                self.echo
                    .process(frame, frames, echo.feedback, echo.wet, false);
            }
        }
        if let Some(chorus) = config.chorus {
            self.chorus
                .configure((rate * 0.045).ceil() as usize + 2, channels);
            for frame in samples.chunks_exact_mut(channels) {
                let frames = (20.0 + self.phase.sin() * chorus.depth_ms) * rate / 1000.0;
                self.chorus
                    .process(frame, frames.max(1.0), 0.0, chorus.wet, true);
                self.phase = (self.phase + std::f32::consts::TAU * chorus.rate_hz / rate)
                    % std::f32::consts::TAU;
            }
        }
        if config.reverb > 0.0 {
            let taps = [30.0, 38.0, 47.0].map(|ms| (ms * rate / 1000.0).round().max(1.0));
            for (delay, tap) in self.reverb.iter_mut().zip(taps) {
                delay.configure(tap as usize + 2, channels);
                for frame in samples.chunks_exact_mut(channels) {
                    delay.process(frame, tap, 0.55, config.reverb / 3.0, false);
                }
            }
        }
    }
}

#[derive(Default)]
struct Delay {
    samples: Vec<f32>,
    frame: usize,
    frames: usize,
}

impl Delay {
    fn configure(&mut self, frames: usize, channels: usize) {
        if self.samples.len() != frames * channels {
            self.samples.resize(frames * channels, 0.0);
            self.samples.fill(0.0);
            self.frame = 0;
            self.frames = frames;
        }
    }

    fn process(&mut self, frame: &mut [f32], delay: f32, feedback: f32, wet: f32, blend: bool) {
        let delay = delay.clamp(1.0, (self.frames - 2) as f32);
        let recent = (self.frame + self.frames - delay.floor() as usize) % self.frames;
        let older = (recent + self.frames - 1) % self.frames;
        let channels = frame.len();
        for (channel, sample) in frame.iter_mut().enumerate() {
            let a = self.samples[recent * channels + channel];
            let b = self.samples[older * channels + channel];
            let delayed = a + (b - a) * delay.fract();
            self.samples[self.frame * channels + channel] = *sample + delayed * feedback;
            if blend {
                *sample += (delayed - *sample) * wet;
            } else {
                *sample += delayed * wet;
            }
        }
        self.frame = (self.frame + 1) % self.frames;
    }
}
