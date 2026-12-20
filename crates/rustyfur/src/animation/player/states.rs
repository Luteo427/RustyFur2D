use super::*;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum StateTime2D {
    Normalized(f64),
    Seconds(f64),
}

#[derive(Clone, Copy, Debug)]
pub struct PlayingClip2D<'a> {
    pub clip: &'a AnimationClip2D,
    pub weight: f32,
}

#[derive(Clone, Copy, Debug)]
pub struct StateInfo2D<'a> {
    pub name: &'a str,
    pub tag: &'a str,
    pub tag_hash: i32,
    pub short_name_hash: i32,
    pub full_path_hash: i32,
    pub speed: f32,
    pub speed_multiplier: f32,
    pub length: f64,
    pub elapsed: f64,
    pub normalized_time: f64,
    pub looping: bool,
}

impl Animator2D {
    fn state_index(&self, layer: usize, hash: i32) -> Option<usize> {
        let name = if layer == 0 {
            "Base Layer"
        } else {
            &self.layers.get(layer - 1)?.name
        };
        let mut prefix = crc32fast::Hasher::new();
        prefix.update(name.as_bytes());
        prefix.update(b".");
        self.clips.iter().position(|clip| {
            if Self::string_to_hash(&clip.name) == hash {
                return true;
            }
            let mut path = prefix.clone();
            path.update(clip.name.as_bytes());
            path.finalize() as i32 == hash
        })
    }

    pub fn has_state(&self, layer: usize, hash: i32) -> bool {
        self.state_index(layer, hash).is_some()
    }
}

impl AnimationPlayer2D {
    /// None selects the first matching layer. Omitting time keeps the playhead
    /// on the current state; entering a different state starts at zero.
    pub fn play_state(
        &mut self,
        animator: &Animator2D,
        hash: i32,
        layer: Option<usize>,
        time: Option<StateTime2D>,
    ) -> Result<()> {
        let lookup = |i| animator.state_index(i, hash).map(|state| (i, state));
        let (layer, state) = if hash == 0 {
            let layer = layer.unwrap_or(0);
            let current = if layer == 0 {
                self.current
            } else {
                *self.layer_clips.get(layer - 1).context("Unknown layer")?
            };
            (layer, current)
        } else {
            match layer {
                Some(i) => lookup(i),
                None => (0..=animator.layers.len()).find_map(lookup),
            }
            .context("Unknown animation state or layer")?
        };
        let clip = &animator.clips[state];
        let time = time.map(|value| match value {
            StateTime2D::Normalized(t) => t * clip.playback_duration(),
            StateTime2D::Seconds(t) => t * animator.clock_rate(layer, state, &self.parameters).abs(),
        });
        ensure!(time.is_none_or(f64::is_finite), "Invalid state time");
        let sample = |t: f64| clip.sample_time(t);
        if layer == 0 {
            if self.current != state || time.is_some() {
                self.switch_to(state);
                self.elapsed = sample(time.unwrap_or(0.));
                self.loops = Self::completed_loops(clip, time.unwrap_or(0.));
                self.entry_pending = self.elapsed == 0.;
                self.finished =
                    clip.playback == Playback2D::Once && self.elapsed >= clip.playback_duration();
            }
        } else {
            let index = layer - 1;
            if self.layer_clips[index] != state || time.is_some() {
                self.layer_fades[index] = None;
                self.layer_clips[index] = state;
                self.layer_times[index] = sample(time.unwrap_or(0.));
                self.layer_loops[index] = Self::completed_loops(clip, time.unwrap_or(0.));
            }
        }
        Ok(())
    }

    pub fn cross_fade_state(
        &mut self,
        animator: &Animator2D,
        hash: i32,
        layer: Option<usize>,
        duration: StateTime2D,
        destination: StateTime2D,
        transition_phase: f64,
    ) -> Result<()> {
        ensure!(
            (0.0..=1.0).contains(&transition_phase),
            "Invalid transition phase"
        );
        let lookup = |i| animator.state_index(i, hash).map(|state| (i, state));
        let (i, target) = match layer {
            Some(i) => lookup(i),
            None => (0..=animator.layers.len()).find_map(lookup),
        }
        .context("Unknown destination state")?;
        let (source, source_time) = if i == 0 {
            (self.current, self.elapsed)
        } else {
            (self.layer_clips[i - 1], self.layer_times[i - 1])
        };
        let previous = if i == 0 { self.fade.as_ref() } else { self.layer_fades[i - 1].as_ref() };
        let reference = if previous.is_some() { target } else { source };
        let normalized = matches!(duration, StateTime2D::Normalized(_));
        let duration = match duration {
            StateTime2D::Seconds(t) => t,
            StateTime2D::Normalized(t) => t * animator.clips[reference].playback_duration(),
        };
        ensure!(
            duration.is_finite() && duration >= 0.,
            "Invalid fade duration"
        );
        let previous_loops = if i == 0 {
            self.loops
        } else {
            self.layer_loops[i - 1]
        };
        let fade = (duration > 0. && transition_phase < 1.).then(|| {
            let mut fade = CrossFade::begin(previous, source, source_time, previous_loops, duration, transition_phase);
            fade.normalized_reference = normalized.then_some(reference);
            fade
        });
        self.play_state(animator, hash, Some(i), Some(destination))?;
        if i == 0 {
            self.fade = fade;
        } else {
            self.layer_fades[i - 1] = fade;
        }
        Ok(())
    }

    fn state_sample(&self, layer: usize, next: bool) -> Option<(usize, f64, f32)> {
        let (index, time, fade) = if layer == 0 {
            (self.current, self.elapsed, self.fade.as_ref())
        } else {
            (
                *self.layer_clips.get(layer - 1)?,
                self.layer_times[layer - 1],
                self.layer_fades[layer - 1].as_ref(),
            )
        };
        match (fade, next) {
            (Some(f), false) => Some((f.source, f.source_time, 1. - f.weight())),
            (Some(f), true) => Some((index, time, f.weight())),
            (None, false) => Some((index, time, 1.)),
            (None, true) => None,
        }
    }

    pub fn state_info<'a>(
        &self,
        animator: &'a Animator2D,
        layer: usize,
        next: bool,
    ) -> Option<StateInfo2D<'a>> {
        let (i, t, _) = self.state_sample(layer, next)?;
        let clip = animator.clips.get(i)?;
        let (loops, fade) = if layer == 0 {
            (self.loops, self.fade.as_ref())
        } else {
            (self.layer_loops[layer - 1], self.layer_fades[layer - 1].as_ref())
        };
        let loops = if next {
            loops
        } else {
            fade.map_or(loops, |f| f.source_loops)
        };
        let tags = if layer == 0 { &animator.state_tags } else { &animator.layers[layer - 1].state_tags };
        let tag = tags.get(&clip.name).map_or("", String::as_str);
        let (speed, speed_multiplier) = animator.state_rate(layer, i, &self.parameters);
        let rate = (f64::from(speed) * f64::from(speed_multiplier)).abs();
        Some(StateInfo2D {
            speed,
            speed_multiplier,
            name: &clip.name,
            tag,
            tag_hash: Animator2D::string_to_hash(tag),
            short_name_hash: Animator2D::string_to_hash(&clip.name),
            full_path_hash: {
                let mut h = crc32fast::Hasher::new();
                h.update(if layer == 0 {
                    b"Base Layer"
                } else {
                    animator.layers[layer - 1].name.as_bytes()
                });
                h.update(b".");
                h.update(clip.name.as_bytes());
                h.finalize() as i32
            },
            length: if rate == 0. { f64::INFINITY } else { clip.duration() / rate },
            elapsed: t,
            normalized_time: loops + clip.phase(t),
            looping: clip.playback == Playback2D::Loop,
        })
    }

    /// Reuse a caller-owned list. The next list is empty outside of a transition.
    pub fn clip_info_into<'a>(
        &self,
        animator: &'a Animator2D,
        layer: usize,
        next: bool,
        out: &mut Vec<PlayingClip2D<'a>>,
    ) {
        out.clear();
        let Some((i, _, weight)) = self.state_sample(layer, next) else {
            return;
        };
        let fade = if layer == 0 { &self.fade } else { &self.layer_fades[layer - 1] };
        if !next && fade.as_ref().is_some_and(|f| !f.frozen.is_empty()) {
            return;
        }
        if layer == 0 && self.fade.is_none() {
            if let Some(blend) = self.blended_clips(animator) {
                for (clip, w) in [
                    (
                        blend.first,
                        (1. - blend.weight - blend.third_weight).max(0.),
                    ),
                    (blend.second, blend.weight),
                    (blend.third, blend.third_weight),
                ] {
                    if w <= 0. {
                        continue;
                    }
                    if let Some(prior) = out.iter_mut().find(|p| std::ptr::eq(p.clip, clip)) {
                        prior.weight += w;
                    } else {
                        out.push(PlayingClip2D { clip, weight: w });
                    }
                }
                return;
            }
        }
        if let Some(clip) = animator.clips.get(i) {
            out.push(PlayingClip2D { clip, weight });
        }
    }
    pub fn clip_info<'a>(
        &self,
        animator: &'a Animator2D,
        layer: usize,
        next: bool,
    ) -> Vec<PlayingClip2D<'a>> {
        let mut clips = Vec::new();
        self.clip_info_into(animator, layer, next, &mut clips);
        clips
    }

    pub fn layer_in_transition(&self, layer: usize) -> bool {
        if layer == 0 {
            self.fade.is_some()
        } else {
            self.layer_fades.get(layer - 1).is_some_and(Option::is_some)
        }
    }

    pub fn play_named_state(
        &mut self,
        animator: &Animator2D,
        name: &str,
        layer: Option<usize>,
        time: Option<StateTime2D>,
    ) -> Result<()> {
        self.play_state(animator, Animator2D::string_to_hash(name), layer, time)
    }
}
