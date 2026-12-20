mod root_motion;
use super::*;
use std::collections::VecDeque;

struct ClipBlend<'a> {
    first: &'a AnimationClip2D,
    second: &'a AnimationClip2D,
    phase: f64,
    weight: f32,
    third: &'a AnimationClip2D,
    third_weight: f32,
}

impl Animator2D {
    fn speed_settings(&self, layer: usize, index: usize) -> Option<&StateSpeed2D> {
        let speeds = if layer == 0 { &self.state_speeds } else { &self.layers[layer - 1].state_speeds };
        speeds.get(&self.clips[index].name)
    }

    fn state_rate(&self, layer: usize, index: usize, parameters: &[f64]) -> (f32, f32) {
        let Some(settings) = self.speed_settings(layer, index) else { return (1., 1.); };
        let multiplier = settings.parameter.as_deref()
            .and_then(|name| self.parameter_index(name))
            .map_or(1., |i| parameters[i] as f32);
        (settings.speed, multiplier)
    }

    fn clock_rate(&self, layer: usize, index: usize, parameters: &[f64]) -> f64 {
        let (speed, multiplier) = self.state_rate(layer, index, parameters);
        f64::from(speed.abs()) * f64::from(multiplier)
    }

    // Negative authored speed reverses the pose without reversing the state clock.
    fn pose_time(&self, layer: usize, index: usize, time: f64) -> f64 {
        if self.speed_settings(layer, index).is_some_and(|s| s.speed < 0.) {
            self.clips[index].playback_duration() - time
        } else {
            time
        }
    }
}

#[derive(Clone)]
struct CrossFade {
    // Previous destinations sampled at the instant each transition was interrupted.
    frozen: Vec<(usize, f64, f32)>,
    normalized_reference: Option<usize>,
    awaiting_evaluation: bool,
    source: usize,
    source_time: f64,
    source_loops: f64,
    time: f64,
    duration: f64,
}
impl CrossFade {
    fn begin(previous: Option<&Self>, source: usize, source_time: f64, source_loops: f64, duration: f64, phase: f64) -> Self {
        let mut fade = Self {
            frozen: Vec::new(),
            normalized_reference: None,
            awaiting_evaluation: true,
            source, source_time, source_loops, duration, time: duration * phase,
        };
        if let Some(old) = previous {
            fade.source = old.source;
            fade.source_time = old.source_time;
            fade.source_loops = old.source_loops;
            fade.frozen.clone_from(&old.frozen);
            fade.frozen.push((source, source_time, old.weight()));
        }
        fade
    }

    fn advance(&mut self, animator: &Animator2D, layer: usize, parameters: &[f64], dt: f64) {
        if self.frozen.is_empty() || self.awaiting_evaluation {
            AnimationPlayer2D::advance_state_clock(
                &animator.clips[self.source], &mut self.source_time, &mut self.source_loops,
                dt * animator.clock_rate(layer, self.source, parameters),
            );
        }
        let rate = self.normalized_reference.map_or(1., |index| animator.clock_rate(layer, index, parameters).abs());
        self.time += dt * rate;
    }

    fn accumulate_source(&self, animator: &Animator2D, layer: usize, pose: &mut super::property::Pose) {
        let mut remaining = 1. - self.weight();
        for &(index, time, fraction) in self.frozen.iter().rev() {
            super::property::accumulate(pose, &animator.clips[index], animator.pose_time(layer, index, time) as f32, remaining * fraction);
            remaining *= 1. - fraction;
        }
        super::property::accumulate(pose, &animator.clips[self.source], animator.pose_time(layer, self.source, self.source_time) as f32, remaining);
    }

    fn weight(&self) -> f32 {
        (self.time / self.duration).clamp(0., 1.) as f32
    }
}

/// Transient playback state. Recreate it when replacing the authored controller
/// or changing its clip list. The active clip and time are never saved.
#[derive(Clone)]
pub struct AnimationPlayer2D {
    /// Select sprite references by transition weight instead of blending their texels.
    pub discrete_sprite_transitions: bool,
    /// Route root LocalX, LocalY and LocalAngle curves to script deltas instead of the Transform.
    pub extract_root_motion: bool,
    root_delta: glam::Vec3,
    fade: Option<CrossFade>,
    layer_fades: Vec<Option<CrossFade>>,
    current: usize,
    loops: f64,
    layer_loops: Vec<f64>,
    elapsed: f64,
    finished: bool,
    parameters: Vec<f64>,
    ordered_events: Vec<Vec<usize>>,
    property_rest:super::property::Rest,
    layer_times: Vec<f64>,
    layer_clips: Vec<usize>,
    layer_weights: Vec<f32>,
    pending_events: VecDeque<AnimationEventOccurrence2D>,
    emitted_this_step: usize,
    entry_pending: bool,
}

impl AnimationPlayer2D {
    pub fn new(animator: &Animator2D) -> Result<Self> {
        animator.validate()?;
        Ok(Self {
            discrete_sprite_transitions: false,
            extract_root_motion: false,
            root_delta: glam::Vec3::ZERO,
            fade: None,
            layer_fades: vec![None; animator.layers.len()],
            current: animator
                .clip_index(&animator.start_clip)
                .expect("Validated start clip"),
            elapsed: 0.0,
            loops: 0.,
            layer_loops: vec![0.; animator.layers.len()],
            finished: false,
            parameters: animator
                .parameters
                .iter()
                .map(|parameter| match parameter.kind {
                    AnimatorParameterKind2D::Bool { default } => f64::from(u8::from(default)),
                    AnimatorParameterKind2D::Trigger => 0.0,
                    AnimatorParameterKind2D::Float { default } => f64::from(default),
                    AnimatorParameterKind2D::Integer { default } => f64::from(default),
                })
                .collect(),
            layer_times: vec![0.0; animator.layers.len()],
            layer_clips: animator
                .layers
                .iter()
                .map(|layer| {
                    animator
                        .clip_index(&layer.clip)
                        .expect("Validated layer clip")
                })
                .collect(),
            layer_weights: animator.layers.iter().map(|l| l.weight).collect(),
            property_rest:Default::default(),
            ordered_events: animator
                .clips
                .iter()
                .map(|clip| {
                    let mut indices: Vec<_> = (0..clip.events.len()).collect();
                    indices.sort_by(|&a,&b| clip.events[a].time(clip.animation.frame_seconds).total_cmp(&clip.events[b].time(clip.animation.frame_seconds)));
                    indices
                })
                .collect(),
            pending_events: VecDeque::new(),
            emitted_this_step: 0,
            entry_pending: true,
        })
    }

    pub fn current_clip<'a>(&self, animator: &'a Animator2D) -> &'a str {
        &animator.clips[self.current].name
    }

    pub fn is_finished(&self) -> bool {
        self.finished
    }

    /// Switch clips by name. Request a restart to replay the current clip.
    pub fn play(&mut self, animator: &Animator2D, name: &str, restart: bool) -> Result<bool> {
        let index = animator
            .clip_index(name)
            .with_context(|| format!("Unknown animation clip {name}"))?;
        if self.current == index && !restart {
            return Ok(false);
        }
        self.switch_to(index);
        Ok(true)
    }

    pub fn rebind(&mut self, animator: &Animator2D) -> Result<()> {
        let mut rebound = Self::new(animator)?;
        rebound.extract_root_motion = self.extract_root_motion;
        rebound.discrete_sprite_transitions = self.discrete_sprite_transitions;
        *self = rebound;
        Ok(())
    }
    pub fn play_in_fixed_time(
        &mut self,
        animator: &Animator2D,
        name: &str,
        offset: f64,
    ) -> Result<()> {
        anyhow::ensure!(offset.is_finite() && offset >= 0., "Invalid clip offset");
        self.play(animator, name, true)?;
        let clip = &animator.clips[self.current];
        let offset = offset * animator.clock_rate(0, self.current, &self.parameters).abs();
        self.loops = Self::completed_loops(clip, offset);
        self.elapsed = Self::clip_time(clip, offset);
        self.entry_pending = self.elapsed == 0.;
        self.finished = clip.playback == Playback2D::Once && self.elapsed >= clip.playback_duration();
        Ok(())
    }
    fn completed_loops(clip: &AnimationClip2D, time: f64) -> f64 {
        if clip.playback == Playback2D::Loop {
            clip.phase(time).floor()
        } else {
            clip.phase(time - clip.sample_time(time))
        }
    }

    fn advance_state_clock(clip: &AnimationClip2D, sampled: &mut f64, cycles: &mut f64, dt: f64) {
        let mut time = *sampled + dt;
        if clip.playback == Playback2D::Once {
            time += *cycles * clip.playback_duration();
            *cycles = 0.;
        }
        *cycles += Self::completed_loops(clip, time);
        *sampled = clip.sample_time(time);
    }

    fn clip_time(clip: &AnimationClip2D, t: f64) -> f64 {
        clip.sample_time(t)
    }
    pub fn cross_fade_fixed(
        &mut self,
        animator: &Animator2D,
        name: &str,
        duration: f64,
        destination_time: f64,
    ) -> Result<()> {
        anyhow::ensure!(
            duration.is_finite() && duration >= 0.,
            "Invalid fade duration"
        );
        let fade = CrossFade::begin(self.fade.as_ref(), self.current, self.elapsed, self.loops, duration, 0.);
        self.play_in_fixed_time(animator, name, destination_time)?;
        self.fade = (duration > 0.).then_some(fade);
        Ok(())
    }
    pub fn cross_fade(
        &mut self,
        animator: &Animator2D,
        name: &str,
        normalized_duration: f64,
        destination_phase: f64,
    ) -> Result<()> {
        let target = animator
            .clip_index(name)
            .context("Unknown destination clip")?;
        let reference = if self.fade.is_some() { target } else { self.current };
        let duration = normalized_duration * animator.clips[reference].playback_duration();
        ensure!(duration.is_finite() && duration >= 0. && destination_phase.is_finite(), "Invalid fade time");
        let mut fade = CrossFade::begin(self.fade.as_ref(), self.current, self.elapsed, self.loops, duration, 0.);
        fade.normalized_reference = Some(reference);
        let clip = &animator.clips[target];
        let offset = destination_phase * clip.playback_duration();
        ensure!(offset.is_finite(), "Invalid destination time");
        self.switch_to(target);
        self.elapsed = clip.sample_time(offset);
        self.loops = Self::completed_loops(clip, offset);
        self.entry_pending = self.elapsed == 0.;
        self.fade = (duration > 0.).then_some(fade);
        Ok(())
    }
    pub fn in_transition(&self) -> bool {
        self.fade.is_some()
    }
    pub fn next_clip<'a>(&self, animator: &'a Animator2D) -> Option<(&'a str, f64, f32)> {
        self.fade.as_ref()
            .map(|f| (self.current_clip(animator), self.elapsed, f.weight()))
    }

    fn switch_to(&mut self, index: usize) {
        self.fade = None;
        self.current = index;
        self.loops = 0.;
        self.elapsed = 0.0;
        self.finished = false;
        self.entry_pending = true;
    }

    pub fn parameter_value(&self, animator: &Animator2D, name: &str) -> Option<bool> {
        let index = animator.parameter_index(name)?;
        matches!(
            animator.parameters[index].kind,
            AnimatorParameterKind2D::Bool { .. } | AnimatorParameterKind2D::Trigger
        )
        .then_some(self.parameters[index] != 0.0)
    }

    pub fn parameter_number(&self, animator: &Animator2D, name: &str) -> Option<f64> {
        let index = animator.parameter_index(name)?;
        matches!(
            animator.parameters[index].kind,
            AnimatorParameterKind2D::Float { .. } | AnimatorParameterKind2D::Integer { .. }
        )
        .then_some(self.parameters[index])
    }

    pub fn set_float(&mut self, animator: &Animator2D, name: &str, value: f32) -> Result<()> {
        self.set_number(
            animator,
            name,
            f64::from(value),
            AnimatorParameterKind2D::Float { default: 0.0 },
        )
    }

    pub fn set_integer(&mut self, animator: &Animator2D, name: &str, value: i32) -> Result<()> {
        self.set_number(
            animator,
            name,
            f64::from(value),
            AnimatorParameterKind2D::Integer { default: 0 },
        )
    }

    fn set_number(
        &mut self,
        animator: &Animator2D,
        name: &str,
        value: f64,
        kind: AnimatorParameterKind2D,
    ) -> Result<()> {
        let index = animator
            .parameter_index(name)
            .with_context(|| format!("Unknown Animator parameter {name}"))?;
        ensure!(
            value.is_finite()
                && std::mem::discriminant(&animator.parameters[index].kind)
                    == std::mem::discriminant(&kind),
            "Invalid number or wrong type for Animator parameter {name}"
        );
        self.parameters[index] = value;
        Ok(())
    }

    pub fn set_bool(&mut self, animator: &Animator2D, name: &str, value: bool) -> Result<()> {
        self.set_parameter(animator, name, value, AnimatorTest2D::IsTrue)
    }

    pub fn set_trigger(&mut self, animator: &Animator2D, name: &str, pending: bool) -> Result<()> {
        self.set_parameter(animator, name, pending, AnimatorTest2D::Triggered)
    }

    fn set_parameter(
        &mut self,
        animator: &Animator2D,
        name: &str,
        value: bool,
        test: AnimatorTest2D,
    ) -> Result<()> {
        let index = animator
            .parameter_index(name)
            .with_context(|| format!("Unknown Animator parameter {name}"))?;
        ensure!(
            test.accepts(animator.parameters[index].kind),
            "Wrong type for Animator parameter {name}"
        );
        self.parameters[index] = f64::from(u8::from(value));
        Ok(())
    }

    fn apply_transitions(&mut self, animator: &Animator2D, allow_base: bool) {
        let mut consumed = Vec::new();
        let mut next = |current: usize, graph: &[AnimatorTransition2D]| {
            let current = &animator.clips[current].name;
            let transition = graph.iter().find(|transition| {
                transition.from == *current
                    && transition.conditions.iter().all(|condition| {
                        animator
                            .parameter_index(&condition.parameter)
                            .is_some_and(|index| {
                                let value = self.parameters[index];
                                match condition.test {
                                    AnimatorTest2D::IsTrue | AnimatorTest2D::Triggered => {
                                        value != 0.0
                                    }
                                    AnimatorTest2D::IsFalse => value == 0.0,
                                    AnimatorTest2D::Greater(threshold) => value > threshold,
                                    AnimatorTest2D::Less(threshold) => value < threshold,
                                    AnimatorTest2D::Equals(threshold) => value == threshold,
                                }
                            })
                    })
            })?;
            for condition in &transition.conditions {
                if condition.test == AnimatorTest2D::Triggered {
                    consumed.extend(animator.parameter_index(&condition.parameter));
                }
            }
            animator.clip_index(&transition.to)
        };
        let base = if allow_base {
            next(self.current, &animator.transitions)
        } else {
            None
        };
        for (i, layer) in animator.layers.iter().enumerate() {
            if self.layer_fades[i].is_some() {
                continue;
            }
            if let Some(clip) = next(self.layer_clips[i], &layer.transitions) {
                self.layer_clips[i] = clip;
                self.layer_times[i] = 0.0;
                self.layer_loops[i] = 0.;
            }
        }
        for i in consumed {
            self.parameters[i] = 0.0;
        }
        if let Some(clip) = base {
            self.switch_to(clip);
        }
    }

    pub fn current_layer_clip<'a>(&self, animator: &'a Animator2D, name: &str) -> Option<&'a str> {
        let i = animator
            .layers
            .iter()
            .position(|layer| layer.name == name)?;
        Some(&animator.clips[self.layer_clips[i]].name)
    }

    fn sprite_sample(&self, animator: &Animator2D) -> (usize, f64) {
        let layer = self.sprite_layer(animator);
        let (index, time, transition) = match layer {
            Some(i) => (self.layer_clips[i], self.layer_times[i], &self.layer_fades[i]),
            None => (self.current, self.elapsed, &self.fade),
        };
        if self.discrete_sprite_transitions {
            if let Some(fade) = transition.as_ref().filter(|f| f.weight() <= 0.5) {
                let (index, time) = fade.frozen.iter().rev()
                    .find(|sample| sample.2 > 0.5)
                    .map_or((fade.source, fade.source_time), |&(clip, t, _)| (clip, t));
                return (index, animator.pose_time(layer.map_or(0, |i| i + 1), index, time));
            }
        }
        (index, animator.pose_time(layer.map_or(0, |i| i + 1), index, time))
    }

    pub fn frame(&self, animator: &Animator2D) -> [f32; 4] {
        let (index, time) = self.sprite_sample(animator);
        animator.clips[index].animation.sprite_frame_at(time)
    }

    pub fn sampled_sprite_frame(&self, animator: &Animator2D) -> Option<[f32; 4]> {
        let (index, time) = self.sprite_sample(animator);
        let clip = &animator.clips[index];
        (!clip.sprite_curve_cleared).then(|| clip.animation.sprite_frame_at(time))
    }

    fn sprite_layer(&self, animator: &Animator2D) -> Option<usize> {
        animator
            .layers
            .iter()
            .enumerate()
            .rfind(|(i, l)| l.sprite_frames && !animator.clips[self.layer_clips[*i]].sprite_curve_cleared && !l.additive && self.layer_weights[*i] >= 0.5)
            .map(|(i, _)| i)
    }

    pub fn play_layer(
        &mut self,
        animator: &Animator2D,
        layer: &str,
        clip: &str,
        restart: bool,
    ) -> Result<bool> {
        let layer = animator
            .layers
            .iter()
            .position(|l| l.name == layer)
            .context("Unknown animation layer")?;
        let clip = animator
            .clip_index(clip)
            .context("Unknown animation clip")?;
        if !restart && self.layer_clips[layer] == clip {
            return Ok(false);
        }
        self.layer_fades[layer] = None;
        self.layer_clips[layer] = clip;
        self.layer_times[layer] = 0.0;
        self.layer_loops[layer] = 0.;
        Ok(true)
    }
    fn blended_clips<'a>(&self, animator: &'a Animator2D) -> Option<ClipBlend<'a>> {
        let state = &animator.clips[self.current];
        let tree = state.blend.as_ref()?;
        let value = self.parameter_number(animator, &tree.parameter)?;
        let phase = state.phase(animator.pose_time(0, self.current, self.elapsed)).clamp(0.0, 1.0);
        if let Some(plane) = &tree.plane {
            let y = self.parameter_number(animator, &plane.parameter_y)?;
            let (indices, weights) = tree.sample_plane(plane, glam::DVec2::new(value, y))?;
            let clip = |i: usize| {
                animator
                    .clip_index(&tree.points[i].clip)
                    .map(|i| &animator.clips[i])
            };
            return Some(ClipBlend {
                first: clip(indices[0])?,
                second: clip(indices[1])?,
                third: clip(indices[2])?,
                phase,
                weight: weights[1],
                third_weight: weights[2],
            });
        }
        let right = tree
            .points
            .partition_point(|point| f64::from(point.value) < value);
        let first = &tree.points[right.saturating_sub(1).min(tree.points.len() - 1)];
        let second = &tree.points[right.min(tree.points.len() - 1)];

        let weight = if second.value > first.value {
            ((value - f64::from(first.value)) / (f64::from(second.value) - f64::from(first.value)))
                .clamp(0.0, 1.0) as f32
        } else {
            0.0
        };
        Some(ClipBlend {
            first: &animator.clips[animator.clip_index(&first.clip)?],
            second: &animator.clips[animator.clip_index(&second.clip)?],
            third: state,
            third_weight: 0.0,
            phase,
            weight,
        })
    }

    #[cfg(test)]
    pub(crate) fn sprite_blend(&self, animator: &Animator2D) -> Option<SpriteBlend> {
        self.sprite_blend_with_default(animator, [0., 0., 1., 1.])
    }
    pub(crate) fn sprite_blend_with_default(&self, animator: &Animator2D, fallback: [f32; 4]) -> Option<SpriteBlend> {
        let source = if let Some(i) = self.sprite_layer(animator) {
            Some((
                self.layer_fades[i].as_ref()?,
                self.layer_clips[i],
                self.layer_times[i],
            ))
        } else {
            self.fade.as_ref().map(|f| (f, self.current, self.elapsed))
        };
        if let Some((f, target, time)) = source {
            if self.discrete_sprite_transitions {
                return None;
            }
            let get = |idx: usize, time: f64| {
                if animator.clips[idx].sprite_curve_cleared {return fallback;}
                let a = &animator.clips[idx].animation;
                a.sprite_frame_at(animator.pose_time(self.sprite_layer(animator).map_or(0, |i| i + 1), idx, time))
            };
            let first = get(f.source, f.source_time);
            let (third, third_weight) = f.frozen.last().map_or((first, 0.), |&(index, t, w)| {
                (get(index, t), w * (1. - f.weight()))
            });
            return Some(SpriteBlend {
                first,
                second: get(target, time),
                weight: f.weight(),
                third,
                third_weight,
            });
        }
        let blend = self.blended_clips(animator)?;
        let frame = |clip: &AnimationClip2D| {
            if clip.sprite_curve_cleared {return fallback;}
            if clip.animation.legacy_frame_ticks.is_some() { return clip.animation.sprite_frame_at(blend.phase * clip.duration()); }
            let frames = &clip.animation.frames;
            frames[((blend.phase * frames.len() as f64) as usize).min(frames.len() - 1)]
        };
        Some(SpriteBlend {
            first: frame(blend.first),
            second: frame(blend.second),
            weight: blend.weight,
            third: frame(blend.third),
            third_weight: blend.third_weight,
        })
    }

    /// Take the queued frame events in playback order.
    pub fn drain_events(&mut self) -> impl Iterator<Item = AnimationEventOccurrence2D> + '_ {
        self.pending_events.drain(..)
    }

    fn rewind(&mut self, clip: &AnimationClip2D, delta: f64, reversed: bool) {
        let duration = clip.playback_duration();
        let start = self.elapsed + self.loops * duration;
        let end = start + delta;
        if !clip.events.is_empty() && duration > 0. {
            let mut events = Vec::new();
            for (index, event) in clip.events.iter().enumerate() {
                let t = event.time(clip.animation.frame_seconds);
                if !(0. ..=duration).contains(&t) { continue; }
                let mut at = if reversed { duration - t } else { t };
                if clip.playback == Playback2D::Loop {
                    at += (((start - at) / duration).ceil() - 1.) * duration;
                }
                if at >= end && at < start {
                    events.push((at, index));
                }
            }
            events.sort_by(|a, b| b.0.total_cmp(&a.0));
            let mut offset = 0.;
            while !events.is_empty() && self.emitted_this_step < EVENT_CAPACITY {
                for &(at, index) in &events {
                    if at - offset < end || self.emitted_this_step >= EVENT_CAPACITY { return; }
                    self.enqueue_event(clip, index);
                }
                if clip.playback != Playback2D::Loop { break; }
                offset += duration;
            }
        }
    }

    fn enqueue_event(&mut self, clip: &AnimationClip2D, index: usize) {
        if self.pending_events.len() == EVENT_CAPACITY {
            self.pending_events.pop_front();
        }
        self.pending_events.push_back(AnimationEventOccurrence2D {
            clip: clip.name.clone(),
            event: clip.events[index].clone(),
        });
        self.emitted_this_step += 1;
    }

    fn emit_between(&mut self, clip: &AnimationClip2D, reversed: bool, from: f64, through: f64) {
        if clip.events.is_empty() { return; }
        let duration = clip.playback_duration();
        let event_time = |index: usize| {
            let time = clip.events[index].time(clip.animation.frame_seconds);
            if reversed { duration - time } else { time }
        };
        let ordered = &mut self.ordered_events[self.current];
        if ordered.len() != clip.events.len() || !ordered.windows(2).all(|p| event_time(p[0]) <= event_time(p[1])) {
            ordered.clear();
            ordered.extend(0..clip.events.len());
            ordered.sort_by(|&a,&b| event_time(a).total_cmp(&event_time(b)));
        }
        if ordered.is_empty() || self.emitted_this_step >= EVENT_CAPACITY { return; }
        let start = ordered.partition_point(|&i| event_time(i) < 0. || event_time(i) <= from);
        let end = ordered.partition_point(|&i| event_time(i) <= through);
        for &index in ordered[start..end]
            .iter()
            .take(EVENT_CAPACITY - self.emitted_this_step)
        {
            if self.pending_events.len() == EVENT_CAPACITY {
                self.pending_events.pop_front();
            }
            self.pending_events.push_back(AnimationEventOccurrence2D {
                clip: clip.name.clone(),
                event: clip.events[index].clone(),
            });
            self.emitted_this_step += 1;
        }
    }

    fn advance_loop(&mut self, clip: &AnimationClip2D, reversed: bool, time: f64, duration: f64) {
        if time < duration {
            self.emit_between(clip, reversed, self.elapsed, time);
            self.elapsed = time;
            return;
        }

        self.loops += (time / duration).floor();
        let remainder = time % duration;
        if !clip.events.is_empty() {
            self.emit_between(clip, reversed, self.elapsed, duration);
            let whole_loops = (((time - remainder) / duration).round() as usize).saturating_sub(1);
            for _ in 0..whole_loops.min(EVENT_CAPACITY - self.emitted_this_step) {
                self.emit_between(clip, reversed, -1.0, duration);
                if self.emitted_this_step == EVENT_CAPACITY {
                    break;
                }
            }
            self.emit_between(clip, reversed, -1.0, remainder);
        }
        self.elapsed = remainder;
    }

    pub fn layer_weight(&self, animator: &Animator2D, name: &str) -> Option<f32> {
        let i = animator.layers.iter().position(|l| l.name == name)?;
        self.layer_weights.get(i).copied()
    }

    pub fn set_layer_weight(
        &mut self,
        animator: &Animator2D,
        name: &str,
        weight: f32,
    ) -> Result<()> {
        ensure!(weight.is_finite(), "Invalid animation layer weight");
        let i = animator
            .layers
            .iter()
            .position(|l| l.name == name)
            .context("Unknown animation layer")?;
        self.layer_weights[i] = weight;
        Ok(())
    }

    pub fn advance(&mut self, animator: &Animator2D, dt: f32) -> [f32; 4] {
        self.step(animator, dt, false)
    }

    // An Animator evaluation samples the destination at its requested offset first.
    // The direct clock API advances from an already established pose.
    fn step(&mut self, animator: &Animator2D, dt: f32, evaluate: bool) -> [f32; 4] {
        let mut motion = (self.extract_root_motion && dt.is_finite() && dt != 0.)
            .then(|| root_motion::Snapshot::capture(self));
        let frame = self.step_clock(animator, dt, evaluate, &mut motion);
        self.root_delta = motion.map_or(glam::Vec3::ZERO, |snapshot| snapshot.finish(self, animator));
        frame
    }

    pub fn delta_position(&self) -> glam::Vec2 {
        self.root_delta.truncate()
    }

    /// Radians swept around Z in the most recent evaluation.
    pub fn delta_rotation(&self) -> f32 {
        self.root_delta.z
    }

    fn step_clock(&mut self, animator: &Animator2D, dt: f32, evaluate: bool,
        motion: &mut Option<root_motion::Snapshot>) -> [f32; 4] {
        self.emitted_this_step = 0;
        if !dt.is_finite() || (!evaluate && dt < 0.0) {
            return self.frame(animator);
        }
        if dt == 0. {
            for fade in self.fade.iter_mut().chain(self.layer_fades.iter_mut().flatten()) {
                fade.awaiting_evaluation = false;
            }
            return self.frame(animator);
        }
        let allow_base = self.fade.is_none();
        let entering = evaluate && self.fade.as_ref().is_some_and(|fade| fade.awaiting_evaluation);
        if let Some(f) = &mut self.fade {
            f.awaiting_evaluation &= evaluate;
            f.advance(animator, 0, &self.parameters, f64::from(dt));
            f.awaiting_evaluation = false;
            if f.time >= f.duration {
                self.fade = None;
            }
        }
        self.apply_transitions(animator, allow_base);
        for (i, slot) in self.layer_fades.iter_mut().enumerate() {
            let entering_layer = evaluate && slot.as_ref().is_some_and(|f| f.awaiting_evaluation);
            if let Some(f) = slot {
                f.awaiting_evaluation &= evaluate;
                f.advance(animator, i + 1, &self.parameters, f64::from(dt));
                f.awaiting_evaluation = false;
                if f.time >= f.duration {
                    *slot = None;
                }
            }
            if entering_layer { continue; }
            let index = self.layer_clips[i];
            let clip = &animator.clips[index];
            Self::advance_state_clock(clip, &mut self.layer_times[i], &mut self.layer_loops[i],
                f64::from(dt) * animator.clock_rate(i + 1, index, &self.parameters));
        }
        if entering { return self.frame(animator); }
        let mut rate = animator.clock_rate(0, self.current, &self.parameters);
        let dt = f64::from(dt) * rate;
        if dt < 0. {
            let clip = &animator.clips[self.current];
            let reversed = animator.speed_settings(0, self.current).is_some_and(|s| s.speed < 0.);
            self.rewind(clip, dt, reversed);
            Self::advance_state_clock(clip, &mut self.elapsed, &mut self.loops, dt);
            self.finished = clip.playback == Playback2D::Once && self.elapsed >= clip.playback_duration();
            self.entry_pending = false;
            return self.frame(animator);
        }
        if self.finished {
            self.loops += animator.clips[self.current].phase(dt);
            return self.frame(animator);
        }

        let mut time = self.elapsed + dt;
        if animator.clips[self.current].playback == Playback2D::Once && self.loops < 0. {
            let clip = &animator.clips[self.current];
            time += self.loops * clip.playback_duration();
            self.loops = Self::completed_loops(clip, time.min(0.));
            if time < 0. { return self.frame(animator); }
        }
        let mut visited: Vec<(usize, f64)> = Vec::new();
        let mut cycle = None;
        loop {
            let clip = &animator.clips[self.current];
            let duration = clip.playback_duration();
            let reversed = animator.speed_settings(0, self.current).is_some_and(|s| s.speed < 0.);
            if rate == 0. || time < 0. {
                if time < 0. {
                    self.rewind(clip, time, reversed);
                    Self::advance_state_clock(clip, &mut self.elapsed, &mut self.loops, time);
                    self.entry_pending = false;
                }
                break;
            }
            if std::mem::take(&mut self.entry_pending) {
                self.emit_between(clip, reversed, -1.0, 0.0);
            }
            if clip.playback == Playback2D::Loop {
                if duration > 0. { self.advance_loop(clip, reversed, time, duration); } else { self.elapsed = 0.; }
                break;
            }
            if time < duration {
                self.emit_between(clip, reversed, self.elapsed, time);
                self.elapsed = time;
                break;
            }
            let Some(next) = clip
                .on_complete
                .as_deref()
                .and_then(|name| animator.clip_index(name))
            else {
                self.emit_between(clip, reversed, self.elapsed, duration);
                self.elapsed = duration;
                self.loops = clip.phase(time - duration);
                self.finished = true;
                break;
            };

            // A cycle's duration stays the same even when the event budget
            // is reached partway around it.
            if cycle.is_none() {
                if let Some(start) = visited.iter().position(|(index, _)| *index == self.current) {
                    let chain = &visited[start..];
                    let duration = chain.iter().map(|(_, duration)| duration).sum::<f64>();
                    let silent = chain
                        .iter()
                        .all(|(index, _)| animator.clips[*index].events.is_empty());
                    cycle = Some((duration, silent, start));
                } else {
                    visited.push((self.current, duration / rate));
                }
            }
            if let Some((duration, silent, start)) = cycle {
                if duration == 0. { self.elapsed = 0.; break; }
                if silent || self.emitted_this_step >= EVENT_CAPACITY {
                    if let Some(snapshot) = motion {
                        snapshot.skip(animator, &visited[start..], (time / (duration * rate)).floor());
                    }
                    time %= duration * rate;
                    visited.clear();
                    cycle = None;
                    continue;
                }
            }

            self.emit_between(clip, reversed, self.elapsed, duration);
            let remaining = (time - duration) / rate;
            if let Some(snapshot) = motion {
                snapshot.complete(animator, self.current, next);
            }
            self.switch_to(next);
            rate = animator.clock_rate(0, next, &self.parameters);
            time = remaining * rate;
        }
        self.frame(animator)
    }
}

pub fn update_animators(world: &mut World, dt: f32) {
    update_animators_with_events(world, dt, |_, _, _| {});
}

/// Observe frame events produced by this step without draining the game queue.
pub fn update_animators_with_events(
    world: &mut World,
    dt: f32,
    mut observe: impl FnMut(Entity, Option<&str>, &AnimationEventOccurrence2D),
) {
    let mut pending = Vec::new();
    let mut collect = |owner: Entity, name: Option<&str>, event: &AnimationEventOccurrence2D| {
        observe(owner, name, event);
        pending.push((owner, event.clone()));
    };
    super::legacy::update(world, dt, &mut collect);
    evaluate_players(world, None, dt, collect);
    for (owner, event) in pending {
        event.dispatch(world, owner);
    }
}

/// Evaluate only this controller, including its bones and property tracks.
pub fn update_animator(world: &World, entity: Entity, dt: f32) -> Result<()> {
    ensure!(dt.is_finite(), "Invalid animator delta");
    let owner = world.entity(entity)?;
    ensure!(owner.has::<Animator2D>() && owner.has::<AnimationPlayer2D>(), "Missing animator");
    let mut pending = Vec::new();
    evaluate_players(world, Some(entity), dt, |_, _, event| pending.push(event.clone()));
    for event in pending {
        event.dispatch(world, entity);
    }
    Ok(())
}

/// Reset the controller and immediately sample its starting pose on the current hierarchy.
pub fn rebind_animator(world: &World, entity: Entity) -> Result<()> {
    {
        let animator = world.get::<&Animator2D>(entity)?;
        let mut player = world.get::<&mut AnimationPlayer2D>(entity)?;
        let mut rebound = AnimationPlayer2D::new(&animator)?;
        rebound.extract_root_motion = player.extract_root_motion;
        rebound.discrete_sprite_transitions = player.discrete_sprite_transitions;
        super::property::restore(world, entity, &player.property_rest);
        *player = rebound;
    }
    update_animator(world, entity, 0.)
}

fn evaluate_players(
    world: &World,
    target: Option<Entity>,
    dt: f32,
    mut observe: impl FnMut(Entity, Option<&str>, &AnimationEventOccurrence2D),
) {
    for (entity, (sprite, animator, player, name, skin)) in world.query::<(
        Option<&mut Sprite>,
        &Animator2D,
        &mut AnimationPlayer2D,
        Option<&String>,
        Option<&mut crate::rig2d::SkinnedSprite2D>,
    )>().without::<&crate::motion::InactiveSceneObject>().iter() {
        if target.is_some_and(|selected| entity != selected) { continue; }
        player.step(animator, dt, true);
        if player.extract_root_motion {
            if let Ok(transform) = world.get::<&crate::components::Transform>(entity) {
                let translation = transform.rotation * player.delta_position().extend(0.);
                player.root_delta.x = translation.x;
                player.root_delta.y = translation.y;
            }
        }
        if let (Some(sprite),Some(frame))=(sprite,player.sampled_sprite_frame(animator)) {sprite.uv=frame;}
        if let Some(skin) = skin {
            if let Some(f) = &player.fade {
                skin.animate(&animator.clips[f.source].bones, animator.pose_time(0, f.source, f.source_time) as f32, None);
                for &(index, time, fraction) in &f.frozen {
                    skin.mix_pose(&animator.clips[index].bones, animator.pose_time(0, index, time) as f32, fraction);
                }
                skin.mix_pose(&animator.clips[player.current].bones, animator.pose_time(0, player.current, player.elapsed) as f32, f.weight());
            } else if let Some(blend) = player.blended_clips(animator) {
                skin.animate(
                    &blend.first.bones,
                    (blend.phase * blend.first.playback_duration()) as f32,
                    Some((
                        &blend.second.bones,
                        (blend.phase * blend.second.playback_duration()) as f32,
                        if blend.third_weight < 1.0 {
                            blend.weight / (1.0 - blend.third_weight)
                        } else {
                            0.0
                        },
                    )),
                );
                if blend.third_weight > 0.0 {
                    skin.mix_pose(
                        &blend.third.bones,
                        (blend.phase * blend.third.playback_duration()) as f32,
                        blend.third_weight,
                    );
                }
            } else {
                skin.animate(
                    &animator.clips[player.current].bones,
                    animator.pose_time(0, player.current, player.elapsed) as f32,
                    None,
                );
            }
            for (i, layer) in animator.layers.iter().enumerate() {
                let clip = &animator.clips[player.layer_clips[i]];
                if let Some(f) = &player.layer_fades[i] {
                    skin.apply_fading_layer(
                        (&animator.clips[f.source].bones, animator.pose_time(i + 1, f.source, f.source_time) as f32),
                        f.frozen.iter().map(|&(index, time, fraction)| {
                            (animator.clips[index].bones.as_slice(), animator.pose_time(i + 1, index, time) as f32, fraction)
                        }).chain(std::iter::once((clip.bones.as_slice(), animator.pose_time(i + 1, player.layer_clips[i], player.layer_times[i]) as f32, f.weight()))),
                        player.layer_weights[i],
                        layer,
                    );
                } else {
                    skin.apply_layer(
                        &clip.bones,
                        animator.pose_time(i + 1, player.layer_clips[i], player.layer_times[i]) as f32,
                        player.layer_weights[i],
                        layer,
                    );
                }
            }
        }
        for event in player
            .pending_events
            .iter()
            .skip(player.pending_events.len() - player.emitted_this_step)
        {
            observe(entity, name.map(String::as_str), event);
        }
    }
    for (entity,(animator,player)) in world.query::<(&Animator2D,&mut AnimationPlayer2D)>().without::<&crate::motion::InactiveSceneObject>().iter(){
        if target.is_some_and(|selected| entity != selected) { continue; }
        if !animator.clips.iter().any(|clip|!clip.properties.is_empty()){continue;}
        use super::property::{accumulate,layer,apply};
        let mut pose=Default::default();
        if let Some(f)=&player.fade{
            f.accumulate_source(animator, 0, &mut pose);
            accumulate(&mut pose,&animator.clips[player.current],animator.pose_time(0, player.current, player.elapsed) as f32,f.weight());
        }else if let Some(blend)=player.blended_clips(animator){
            for (clip,weight) in [(blend.first,1.-blend.weight-blend.third_weight),(blend.second,blend.weight),(blend.third,blend.third_weight)]{
                accumulate(&mut pose,clip,(clip.playback_duration()*blend.phase)as f32,weight);
            }
        }else{accumulate(&mut pose,&animator.clips[player.current],animator.pose_time(0, player.current, player.elapsed) as f32,1.);}
        for (i,settings) in animator.layers.iter().enumerate(){
            let mut group=Default::default();let clip=&animator.clips[player.layer_clips[i]];
            if let Some(f)=&player.layer_fades[i]{
                f.accumulate_source(animator, i + 1, &mut group);accumulate(&mut group,clip,animator.pose_time(i + 1, player.layer_clips[i], player.layer_times[i]) as f32,f.weight());
            }else{accumulate(&mut group,clip,animator.pose_time(i + 1, player.layer_clips[i], player.layer_times[i]) as f32,1.);}
            layer(&mut pose,group,player.layer_weights[i],settings.additive);
        }
        if player.extract_root_motion {
            pose.retain(|(path, key), _| !path.is_empty() || root_motion::channel(key).is_none());
        }
        apply(world,entity,&pose,&mut player.property_rest);
    }

}

/// Play a named clip on a scene entity. Returns whether its playback was reset.
pub fn play_clip(world: &World, entity: Entity, name: &str, restart: bool) -> Result<bool> {
    let animator = world.get::<&Animator2D>(entity)?;
    let mut player = world.get::<&mut AnimationPlayer2D>(entity)?;
    let changed = player.play(&animator, name, restart)?;
    if changed {
        if let (Ok(mut sprite),Some(frame))=(world.get::<&mut Sprite>(entity),player.sampled_sprite_frame(&animator)){sprite.uv = frame;}
    }
    Ok(changed)
}

/// Change a boolean that is checked at the next animation update.
pub fn set_animator_bool(world: &World, entity: Entity, name: &str, value: bool) -> Result<()> {
    let animator = world.get::<&Animator2D>(entity)?;
    world
        .get::<&mut AnimationPlayer2D>(entity)?
        .set_bool(&animator, name, value)
}

/// Queue a trigger until a matching transition consumes it.
pub fn fire_animator_trigger(world: &World, entity: Entity, name: &str) -> Result<()> {
    let animator = world.get::<&Animator2D>(entity)?;
    world
        .get::<&mut AnimationPlayer2D>(entity)?
        .set_trigger(&animator, name, true)
}

mod states;
pub use states::{PlayingClip2D, StateInfo2D, StateTime2D};
