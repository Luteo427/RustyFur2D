//! Named clip playback on an ECS sprite, independent of an animator controller.
use super::*;
use std::collections::BTreeMap;
use std::sync::Arc;
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum LegacyPlayMode {
    #[default]
    SameLayer,
    All,
}
#[derive(Clone)]
struct State {
    clip: Arc<AnimationClip2D>,
    layer: i32,
    time: f64,
    playing: bool,
    entering: bool,
    weight: f32,
    fade: Option<(f32, f32, f64, f64)>,
}
impl State {
    fn stop(&mut self) {
        self.time = 0.;
        self.playing = false;
        self.entering = true;
        self.weight = 0.;
        self.fade = None;
    }
    fn blend(&mut self, target: f32, seconds: f64) {
        if seconds == 0. {
            self.weight = target;
            self.fade = None;
            if target == 0. {
                self.stop();
            }
        } else {
            self.fade = Some((self.weight, target, 0., seconds));
        }
    }
}
#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct LegacyAnimationAsset2D {
    pub asset: String,
    pub default_clip: String,
    pub autoplay: bool,
}
impl LegacyAnimationAsset2D {
    pub(crate) fn load(&self, root: &std::path::Path) -> Result<LegacyAnimation2D> {
        let mut player = LegacyAnimation2D::default();
        if self.asset.is_empty() {
            return Ok(player);
        }
        ensure!(
            crate::assets::valid_asset_path(&self.asset),
            "Invalid clip library path"
        );
        let root = root.canonicalize()?;
        let path = root.join(&self.asset).canonicalize()?;
        ensure!(
            path.starts_with(&root),
            "Clip library outside asset directory"
        );
        let library = Animator2D::load_asset(&path)?;
        for clip in library.clips {
            let name = clip.name.clone();
            player.add_clip(Arc::new(clip), &name, None, false)?;
        }
        let name = if self.default_clip.is_empty() {
            &library.start_clip
        } else {
            &self.default_clip
        };
        player.set_default(Some(name))?;
        if self.autoplay {
            player.play(None, Default::default());
        }
        Ok(player)
    }
}
#[derive(Clone,Default)]
pub struct LegacyAnimation2D {
    property_rest:super::property::Rest,
    states: BTreeMap<String, State>,
    default_clip: Option<String>,
}
impl LegacyAnimation2D {
    pub fn add_clip(
        &mut self,
        source: Arc<AnimationClip2D>,
        name: &str,
        frames: Option<(usize, usize)>,
        add_loop_frame: bool,
    ) -> Result<Arc<AnimationClip2D>> {
        let frames = frames
            .map(|(first, last)| -> Result<_> { Ok((i32::try_from(first)?, i32::try_from(last)?)) })
            .transpose()?;
        self.add_clip_range(source, name, frames, add_loop_frame)
    }

    /// Register a named clip using signed source-frame coordinates.
    pub fn add_clip_range(
        &mut self,
        source: Arc<AnimationClip2D>,
        name: &str,
        frames: Option<(i32, i32)>,
        add_loop_frame: bool,
    ) -> Result<Arc<AnimationClip2D>> {
        ensure!(!name.trim().is_empty(), "Empty animation name");
        source.animation.validate_clip()?;
        let frames = match frames {
            Some((i32::MIN, i32::MAX)) if !add_loop_frame => None,
            _ => frames,
        };
        let clip = if name == source.name && frames.is_none() && !add_loop_frame {
            source
        } else {
            let mut clone = (*source).clone();
            clone.name = name.into();
            if frames.is_some() || add_loop_frame {
                let (first, last) = match frames {
                    Some((a, b)) => (a.min(b), a.max(b)),
                    None => (0, i32::try_from(clone.animation.last_frame_tick())?),
                };
                let step = clone.animation.frame_seconds;
                clone
                    .animation
                    .crop_sprite_frames(first, last, add_loop_frame);
                // Frame-authored events keep their source time even beyond the cropped sprite keys.
                for event in &mut clone.events {
                    if event.seconds.is_none() {
                        event.seconds = Some(event.frame as f32 * step);
                    }
                }
                let start = first as f32 * step;
                let end = last as f32 * step;
                let repeat = add_loop_frame.then_some(step);
                clone.properties.retain_mut(|track| {
                    track.curve = track.curve.clip_range(start, end, repeat);
                    !track.curve.keys().is_empty()
                });
                clone.bones.retain_mut(|track| {
                    track.keys = super::curve::slice::clip_keys(&track.keys, start, end, repeat);
                    !track.keys.is_empty()
                });
            }
            Arc::new(clone)
        };
        self.states.insert(
            name.into(),
            State {
                clip: clip.clone(),
                layer: 0,
                time: 0.,
                playing: false,
                entering: true,
                weight: 0.,
                fade: None,
            },
        );
        Ok(clip)
    }
    pub fn set_default(&mut self, name: Option<&str>) -> Result<()> {
        ensure!(
            name.is_none_or(|n| self.states.contains_key(n)),
            "Unknown default clip"
        );
        self.default_clip = name.map(str::to_owned);
        Ok(())
    }
    pub fn clip(&self, name: &str) -> Option<&Arc<AnimationClip2D>> {
        self.states.get(name).map(|s| &s.clip)
    }
    pub fn remove(&mut self, name: &str) -> bool {
        if self.default_clip.as_deref() == Some(name) {
            self.default_clip = None;
        }
        self.states.remove(name).is_some()
    }
    pub fn remove_clip(&mut self, clip: &Arc<AnimationClip2D>) -> usize {
        let keys: Vec<_> = self
            .states
            .iter()
            .filter(|(_, s)| Arc::ptr_eq(&s.clip, clip))
            .map(|(k, _)| k.clone())
            .collect();
        for k in &keys {
            self.remove(k);
        }
        keys.len()
    }
    pub fn set_layer(&mut self, name: &str, layer: i32) -> Result<()> {
        self.states.get_mut(name).context("Unknown clip")?.layer = layer;
        Ok(())
    }
    pub fn is_playing(&self, name: &str) -> bool {
        self.states.get(name).is_some_and(|s| s.playing)
    }
    pub fn stop(&mut self, name: Option<&str>) {
        for (n, s) in &mut self.states {
            if name.is_none_or(|key| key == n) {
                s.stop();
            }
        }
    }
    pub fn play(&mut self, name: Option<&str>, mode: LegacyPlayMode) -> bool {
        let Some(name) = name.or(self.default_clip.as_deref()) else {
            return false;
        };
        let Some(layer) = self.states.get(name).map(|s| s.layer) else {
            return false;
        };
        for (n, s) in &mut self.states {
            if n == name {
                s.playing = true;
                s.weight = 1.;
                s.fade = None;
            } else if mode == LegacyPlayMode::All || s.layer == layer {
                s.stop();
            }
        }
        true
    }
    pub fn blend_default(&mut self, name: &str, target: Option<f32>) -> Result<()> {
        self.blend(name, target.unwrap_or(1.), 0.3)
    }
    pub fn cross_fade_default(&mut self, name: &str, seconds: Option<f64>) -> Result<()> {
        self.cross_fade(name, seconds.unwrap_or(0.3), LegacyPlayMode::SameLayer)
    }
    pub fn blend(&mut self, name: &str, target: f32, seconds: f64) -> Result<()> {
        ensure!(
            (0.0..=1.0).contains(&target) && seconds.is_finite() && seconds >= 0.,
            "Invalid animation blend"
        );
        let s = self.states.get_mut(name).context("Unknown clip")?;
        s.playing = true;
        s.blend(target, seconds);
        Ok(())
    }
    pub fn cross_fade(&mut self, name: &str, seconds: f64, mode: LegacyPlayMode) -> Result<()> {
        ensure!(
            seconds.is_finite() && seconds >= 0.,
            "Invalid animation fade length"
        );
        let layer = self.states.get(name).context("Unknown clip")?.layer;
        for (n, s) in &mut self.states {
            if n == name {
                s.playing = true;
                s.blend(1., seconds);
            } else if s.playing && (mode == LegacyPlayMode::All || s.layer == layer) {
                s.blend(0., seconds);
            }
        }
        Ok(())
    }
    pub fn advance(&mut self, dt: f32) {
        self.advance_with_events(dt, |_| {});
    }
    pub fn advance_with_events(
        &mut self,
        dt: f32,
        mut observe: impl FnMut(&AnimationEventOccurrence2D),
    ) {
        if !dt.is_finite() || dt <= 0. {
            return;
        }
        // A queue of the next occurrence of each authored event bounds work even after a long stall.
        let mut due = BTreeMap::new();
        for (name, s) in self.states.iter().filter(|(_, s)| s.playing) {
            let limit = s
                .fade
                .filter(|(_, to, _, _)| *to == 0.)
                .map_or(f64::from(dt), |(_, _, elapsed, duration)| {
                    f64::from(dt).min(duration - elapsed)
                });
            let duration = s.clip.playback_duration();
            for (index, event) in s.clip.events.iter().enumerate() {
                let at = event.time(s.clip.animation.frame_seconds);
                if at < 0. || at > duration { continue; }
                let mut offset = at - s.time;
                if offset < 0. || offset == 0. && !s.entering {
                    if s.clip.playback == Playback2D::Loop && duration > 0. {
                        offset += duration;
                    } else {
                        continue;
                    }
                }
                if offset >= 0. && offset <= limit {
                    due.insert((offset.to_bits(), name, index), (s, limit));
                }
            }
        }
        for _ in 0..EVENT_CAPACITY {
            let Some(((at, name, index), (s, limit))) = due.pop_first() else {
                break;
            };
            observe(&AnimationEventOccurrence2D {
                clip: name.clone(),
                event: s.clip.events[index].clone(),
            });
            let next = f64::from_bits(at) + s.clip.playback_duration();
            if s.clip.playback == Playback2D::Loop && next > f64::from_bits(at) && next <= limit {
                due.insert((next.to_bits(), name, index), (s, limit));
            }
        }
        for s in self.states.values_mut().filter(|s| s.playing) {
            s.entering = false;
            let t = s.time + f64::from(dt);
            s.time = match s.clip.playback {
                Playback2D::Loop => s.clip.sample_time(t),
                Playback2D::Once if t >= s.clip.playback_duration() => {
                    s.stop();
                    continue;
                }
                Playback2D::Once => t,
            };
            if let Some((from, to, elapsed, duration)) = s.fade {
                let elapsed = (elapsed + f64::from(dt)).min(duration);
                s.weight = from + (to - from) * (elapsed / duration) as f32;
                s.fade = (elapsed < duration).then_some((from, to, elapsed, duration));
                if s.fade.is_none() && to == 0. {
                    s.stop();
                }
            }
        }
    }
    /// Sample the sprite property at the current playheads without advancing time.
    pub fn sample(&self, sprite: &mut Sprite) {
        if let Some(s) = self
            .states
            .values()
            .filter(|s| s.playing && s.weight > 0. && !s.clip.sprite_curve_cleared)
            .max_by(|a, b| a.layer.cmp(&b.layer).then(a.weight.total_cmp(&b.weight)))
        {
            sprite.uv = s.clip.animation.sprite_frame_at(s.time);
        }
    }
}
pub(super) fn update(
    world: &mut World,
    dt: f32,
    mut observe: impl FnMut(Entity, Option<&str>, &AnimationEventOccurrence2D),
) {
    for (entity, (anim, sprite, skin, name)) in world
        .query_mut::<(
            &mut LegacyAnimation2D,
            Option<&mut Sprite>,
            Option<&mut crate::rig2d::SkinnedSprite2D>,
            Option<&String>,
        )>()
        .without::<&crate::motion::InactiveSceneObject>()
    {
        anim.advance_with_events(dt, |e| observe(entity, name.map(String::as_str), e));
        if let Some(sprite) = sprite {
            anim.sample(sprite);
        }
        sample_skin(anim, skin);
    }
    for(entity,anim) in world.query::<&mut LegacyAnimation2D>().without::<&crate::motion::InactiveSceneObject>().iter(){
        sample_properties(world,entity,anim);
    }

}
fn sample_properties(world:&World,entity:Entity,anim:&mut LegacyAnimation2D){
    let mut groups=std::collections::BTreeMap::new();
    for state in anim.states.values().filter(|s|s.playing && s.weight>0. && !s.clip.properties.is_empty()) {
        let (pose,total)=groups.entry(state.layer).or_insert_with(||(Default::default(),0f32));
        super::property::accumulate(pose,&state.clip,state.time as f32,state.weight);*total+=state.weight;
    }
    let mut result=Default::default();
    for (_,(pose,total)) in groups{super::property::layer(&mut result,pose,1./total.max(1.),false);}
    super::property::apply(world,entity,&result,&mut anim.property_rest);
}
/// Sample all bindings on an entity immediately without updating its playheads.
pub fn sample_entity(world: &mut World, entity: Entity) -> Result<()> {
    let (anim, sprite, skin) = world.query_one_mut::<(
        &LegacyAnimation2D,
        Option<&mut Sprite>,
        Option<&mut crate::rig2d::SkinnedSprite2D>,
    )>(entity)?;
    if let Some(sprite) = sprite {
        anim.sample(sprite);
    }
    sample_skin(anim, skin);
    let mut anim=world.get::<&mut LegacyAnimation2D>(entity)?;
    sample_properties(world,entity,&mut anim);
    Ok(())
}
fn sample_skin(anim: &LegacyAnimation2D, skin: Option<&mut crate::rig2d::SkinnedSprite2D>) {
    if let Some(skin) = skin {
        let mut sampled: Vec<_> = anim
            .states
            .values()
            .filter(|s| s.playing && s.weight > 0. && !s.clip.bones.is_empty())
            .collect();
        sampled.sort_by_key(|s| s.layer);
        if !sampled.is_empty() {
            skin.animate(&[], 0., None);
            let mut begin = 0;
            while begin < sampled.len() {
                let layer = sampled[begin].layer;
                let end = begin + sampled[begin..].partition_point(|s| s.layer == layer);
                skin.mix_legacy_layer(
                    sampled[begin..end]
                        .iter()
                        .map(|s| (s.clip.bones.as_slice(), s.time as f32, s.weight)),
                );
                begin = end;
            }
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn authored_library_autoplays_and_delivers_events_without_renderer() -> Result<()> {
        let root = tempfile::tempdir()?;
        let mut library = Animator2D::from_clip(Animation::new(vec![[0., 0., 1., 1.]], 0.25)?);
        library.clips[0].events.push(AnimationEvent2D {
            seconds: None,
            parameters: Default::default(),
            frame: 0,
            name: "enter".into(),
            payload: "ping".into(),
        });
        std::fs::write(root.path().join("idle.rfanim"), ron::to_string(&library)?)?;
        let asset = LegacyAnimationAsset2D {
            asset: "idle.rfanim".into(),
            autoplay: true,
            ..Default::default()
        };
        let mut world = World::new();
        let entity = world.spawn((asset.load(root.path())?,));
        let mut received = vec![];
        update(&mut world, 0.25, |e, _, occurrence| {
            received.push((e, occurrence.event.payload.clone()))
        });
        assert_eq!(received, [(entity, "ping".into()), (entity, "ping".into())]);
        sample_entity(&mut world, entity)?;
        Ok(())
    }
    #[test]
    fn frame_range_curves_and_events_match_unity() -> Result<()> {
        for row in include_str!("testdata/unity_legacy_clip_ranges.txt").lines() {
            let fields: Vec<_> = row.split_whitespace().collect();
            let weighted = fields[0] == "weighted";
            let mut curve = AnimationCurve2D::default();
            for (time, value, incoming, outgoing, iw, ow) in [
                (0., 2., 3., 4., 0.1, 0.8),
                (0.5, 5., 6., -2., 0.15, 0.7),
                (1., 4., -3., 8., 0.35, 0.2),
            ] {
                let mut key = CurveKey2D::from_tangents(time, value, incoming, outgoing);
                key.in_weight = weighted.then_some(iw);
                key.out_weight = weighted.then_some(ow);
                curve.add_key(key);
            }
            let source = AnimationClip2D {
                sprite_curve_cleared: true,
                properties: vec![ClipPropertyCurve2D {
                    path: String::new(),
                    property: ClipProperty2D::LocalX,
                    curve: curve.clone(),
                }],
                name: "source".into(),
                animation: Animation::new(vec![[0.; 4]], 0.25)?,
                playback: Playback2D::Once,
                on_complete: None,
                blend: None,
                events: (0..5)
                    .map(|i| AnimationEvent2D {
                        frame: 0,
                        seconds: Some(i as f32 * 0.25),
                        name: "ping".into(),
                        payload: String::new(),
                        parameters: Default::default(),
                    })
                    .collect(),
                bones: vec![BoneTrack2D {
                    bone: 0,
                    property: BoneProperty2D::TranslationX,
                    keys: curve.keys().to_vec(),
                }],
            };
            let mut player = LegacyAnimation2D::default();
            let clip = player.add_clip_range(
                Arc::new(source),
                "slice",
                Some((fields[1].parse()?, fields[2].parse()?)),
                fields[3] == "True",
            )?;
            assert_eq!(clip.duration(), 1.0);
            assert!(clip
                .events
                .iter()
                .enumerate()
                .all(|(i, e)| e.seconds == Some(i as f32 * 0.25)));
            if fields[4] == "null" {
                assert!(clip.properties.is_empty() && clip.bones.is_empty(), "{row}");
                continue;
            }
            let curve = &clip.properties[0].curve;
            assert_eq!(curve.keys(), clip.bones[0].keys.as_slice());
            let expected: Vec<_> = fields[4].split(';').collect();
            assert_eq!(curve.keys().len(), expected.len(), "{row}");
            for (key, reference) in curve.keys().iter().zip(expected) {
                let numbers: Vec<f32> = reference
                    .split(',')
                    .filter_map(|s| s.parse().ok())
                    .collect();
                for (a, b) in [key.seconds, key.value, key.in_tangent, key.out_tangent]
                    .into_iter()
                    .zip(&numbers)
                {
                    assert!((a - b).abs() < 2e-4, "{row}: {a} versus {b}");
                }
            }
            for (i, sample) in fields[5].split(',').enumerate() {
                let actual = curve.evaluate(i as f32 / 16.).unwrap();
                assert!(
                    (actual - sample.parse::<f32>()?).abs() < 2e-4,
                    "{row}: sample {i} was {actual}"
                );
            }
        }
        Ok(())
    }

    #[test]
    fn extracted_clip_preserves_event_clock_and_sparse_atlas_ticks_after_reload() -> Result<()> {
        let frames = vec![[0.; 4], [0.5; 4], [1.; 4]];
        let controller = Animator2D::from_clip(Animation::new(frames.clone(), 0.25)?);
        let mut player = LegacyAnimation2D::default();
        for event_time in [None, Some(-1.), Some(0.), Some(0.125), Some(2.5)] {
            let mut source = controller.clips[0].clone();
            source.events = event_time
                .into_iter()
                .map(|seconds| AnimationEvent2D {
                    seconds: Some(seconds),
                    frame: 0,
                    name: "ping".into(),
                    payload: String::new(),
                    parameters: Default::default(),
                })
                .collect();
            let extracted = player.add_clip_range(
                Arc::new(source.clone()),
                "long",
                Some((i32::MIN, i32::MAX)),
                true,
            )?;
            let roundtrip: AnimationClip2D = ron::from_str(&ron::to_string(&*extracted)?)?;
            let mut reloaded = controller.clone();
            reloaded.clips = vec![roundtrip.clone()];
            reloaded.start_clip = roundtrip.name.clone();
            reloaded.validate()?;
            assert_eq!(roundtrip.duration(), f64::from(event_time.unwrap_or(1.)));
            assert_eq!(roundtrip.animation.frames.len(), 4);
            for (tick, index) in [
                (0, 0),
                (2147483648, 0),
                (2147483649, 1),
                (2147483650, 2),
                (4294967295, 2),
                (4294967296u64, 0),
            ] {
                assert_eq!(
                    roundtrip.animation.sprite_frame_at(tick as f64 * 0.25),
                    frames[index]
                );
            }
            let whole = player.add_clip_range(
                Arc::new(source.clone()),
                "whole",
                Some((i32::MIN, i32::MAX)),
                false,
            )?;
            assert_eq!(whole.duration(), source.duration());
            assert_eq!(whole.animation.frames, source.animation.frames);
        }
        Ok(())
    }

    #[test]
    fn legacy_state_identity_layers_and_playheads_survive_repeated_play() -> Result<()> {
        let frame = |v| [v, 0., v, 1.];
        let source = Arc::new(AnimationClip2D {
            sprite_curve_cleared: false,
            properties: vec![],
            name: "source".into(),
            animation: Animation::new(vec![frame(0.), frame(0.5), frame(1.)], 0.25)?,
            playback: Playback2D::Loop,
            on_complete: None,
            events: vec![AnimationEvent2D {
                seconds: None,
                parameters: Default::default(),
                frame: 1,
                name: "step".into(),
                payload: String::new(),
            }],
            bones: vec![],
            blend: None,
        });
        let mut a = LegacyAnimation2D::default();
        a.add_clip(source.clone(), "source", None, false)?;
        let slice = a.add_clip(source.clone(), "slice", Some((1, 2)), true)?;
        assert_eq!(slice.animation.frames, [frame(0.5), frame(1.), frame(0.5)]);
        assert!(!Arc::ptr_eq(&source, &slice));
        assert!(!a.play(None, Default::default()));
        a.set_default(Some("source"))?;
        assert!(a.play(None, Default::default()));
        let mut events = Vec::new();
        a.advance_with_events(0.25, |e| events.push(e.clone()));
        assert_eq!(events.len(), 1);
        assert_eq!(events[0].event.name, "step");
        assert_eq!(events[0].clip, "source");
        a.play(None, Default::default());
        let mut sprite = Sprite::solid(glam::Vec2::ONE, [1.; 4]);
        a.sample(&mut sprite);
        assert_eq!(sprite.uv, frame(0.5));
        a.set_layer("slice", 1)?;
        a.cross_fade("slice", 0.5, LegacyPlayMode::SameLayer)?;
        a.advance(0.25);
        assert!(a.is_playing("source") && a.is_playing("slice"));
        a.stop(Some("source"));
        assert_eq!(a.remove_clip(&source), 1);
        let mut w = World::new();
        let h = w.spawn((a, sprite));
        update_animators(&mut w, 0.25);
        assert_eq!(w.get::<&Sprite>(h)?.uv, frame(0.5));
        Ok(())
    }
}
