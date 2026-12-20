use super::*;
use glam::{DVec2, DVec3, Vec3};
// Planar rigid transforms. Translation is expressed in the preceding
// frame, so consecutive displacements cannot simply be summed on turns.
fn compose(a: DVec3, b: DVec3) -> DVec3 {
    let v = a.truncate() + DVec2::from_angle(a.z).rotate(b.truncate());
    v.extend(a.z + b.z)
}

fn relative(a: DVec3, b: DVec3) -> DVec3 {
    DVec2::from_angle(-a.z)
        .rotate((b - a).truncate())
        .extend(b.z - a.z)
}

fn repeat(mut cycle: DVec3, mut n: f64) -> DVec3 {
    if !n.is_finite() {
        return DVec3::ZERO;
    }
    if n < 0. {
        cycle = relative(cycle, DVec3::ZERO);
        n = -n;
    }
    let mut result = DVec3::ZERO;
    while n >= 1. {
        if n % 2. >= 1. {
            result = compose(result, cycle);
        }
        cycle = compose(cycle, cycle);
        n = (n * 0.5).floor();
    }
    result
}

pub(super) fn channel(key: &ClipProperty2D) -> Option<usize> {
    match key {
        ClipProperty2D::LocalX => Some(0),
        ClipProperty2D::LocalY => Some(1),
        ClipProperty2D::LocalAngle => Some(2),
        _ => None,
    }
}

#[derive(Default, Clone, Copy)]
struct Motion {
    delta: Vec3,
    coverage: Vec3,
}

impl Motion {
    fn add(&mut self, other: Self, weight: f32) {
        self.delta += other.delta * weight;
        self.coverage += other.coverage * weight;
    }
}

#[derive(Clone, Copy)]
struct Clock {
    index: usize,
    time: f64,
    loops: f64,
}

impl Clock {
    fn source(f: &CrossFade) -> Self {
        Self {
            index: f.source,
            time: f.source_time,
            loops: f.source_loops,
        }
    }
    fn current(player: &AnimationPlayer2D, layer: usize) -> Self {
        if layer == 0 {
            Self {
                index: player.current,
                time: player.elapsed,
                loops: player.loops,
            }
        } else {
            let i = layer - 1;
            Self {
                index: player.layer_clips[i],
                time: player.layer_times[i],
                loops: player.layer_loops[i],
            }
        }
    }

    fn between(
        self,
        end: Self,
        animator: &Animator2D,
        layer: usize,
        clip: &AnimationClip2D,
    ) -> Motion {
        let state = &animator.clips[end.index];
        let start = if self.index == end.index {
            self
        } else {
            Self {
                index: end.index,
                time: 0.,
                loops: 0.,
            }
        };
        let duration = clip.playback_duration();
        let sample = |t| (state.phase(animator.pose_time(layer, end.index, t)) * duration) as f32;
        let mut cycles = if state.playback == Playback2D::Loop {
            end.loops - start.loops
        } else {
            0.
        };
        if animator.pose_time(layer, end.index, 0.) > 0. {
            cycles = -cycles;
        }
        let mut motion = Motion::default();
        let mut a = DVec3::ZERO;
        let mut b = DVec3::ZERO;
        let mut first = DVec3::ZERO;
        let mut last = DVec3::ZERO;
        for track in &clip.properties {
            if !track.path.is_empty() {
                continue;
            }
            let Some(axis) = channel(&track.property) else {
                continue;
            };
            let value = |t| f64::from(track.curve.evaluate(t).unwrap_or_default());
            let factor = if axis == 2 {
                std::f64::consts::PI / 180.
            } else {
                1.
            };
            a[axis] = value(sample(start.time)) * factor;
            b[axis] = value(sample(end.time)) * factor;
            if cycles != 0. {
                first[axis] = value(0.) * factor;
                last[axis] = value(duration as f32) * factor;
            }
            motion.coverage[axis] = 1.;
        }
        let delta = if cycles == 0. {
            relative(a, b)
        } else {
            let full = repeat(relative(first, last), cycles);
            relative(relative(first, a), compose(full, relative(first, b)))
        };
        motion.delta = delta.as_vec3();
        motion
    }
}

struct Layer {
    before: Clock,
    source: Option<Clock>,
}

impl Layer {
    fn capture(player: &AnimationPlayer2D, layer: usize) -> Self {
        let fade = if layer == 0 {
            &player.fade
        } else {
            &player.layer_fades[layer - 1]
        };
        Self {
            before: Clock::current(player, layer),
            source: fade.as_ref().map(Clock::source),
        }
    }
    fn delta(&self, player: &AnimationPlayer2D, animator: &Animator2D, layer: usize) -> Motion {
        let end = Clock::current(player, layer);
        let fade = if layer == 0 {
            &player.fade
        } else {
            &player.layer_fades[layer - 1]
        };
        let motion = |clip| self.before.between(end, animator, layer, clip);
        let mut mixed = Motion::default();
        if let (Some(source), Some(f)) = (self.source, fade) {
            let remaining = f.frozen.iter().fold(1. - f.weight(), |w, v| w * (1. - v.2));
            mixed.add(
                source.between(Clock::source(f), animator, layer, &animator.clips[f.source]),
                remaining,
            );
            mixed.add(motion(&animator.clips[end.index]), f.weight());
        } else if let Some(tree) = (layer == 0)
            .then(|| player.blended_clips(animator))
            .flatten()
        {
            mixed.add(motion(tree.first), 1. - tree.weight - tree.third_weight);
            mixed.add(motion(tree.second), tree.weight);
            mixed.add(motion(tree.third), tree.third_weight);
        } else {
            mixed = motion(&animator.clips[end.index]);
        }
        mixed
    }
}

pub(super) struct Snapshot {
    base: Layer,
    layers: Vec<Layer>,
    completed: DVec3,
}

impl Snapshot {
    pub(super) fn capture(player: &AnimationPlayer2D) -> Self {
        Self {
            base: Layer::capture(player, 0),
            layers: (1..=player.layer_clips.len())
                .map(|i| Layer::capture(player, i))
                .collect(),
            completed: DVec3::ZERO,
        }
    }

    pub(super) fn complete(&mut self, animator: &Animator2D, index: usize, next: usize) {
        let clip = &animator.clips[index];
        let end = Clock {
            index,
            time: clip.playback_duration(),
            loops: 0.,
        };
        self.completed = compose(
            self.completed,
            self.base
                .before
                .between(end, animator, 0, clip)
                .delta
                .as_dvec3(),
        );
        self.base.before = Clock {
            index: next,
            time: 0.,
            loops: 0.,
        };
    }

    pub(super) fn skip(&mut self, animator: &Animator2D, chain: &[(usize, f64)], count: f64) {
        let mut cycle = DVec3::ZERO;
        for &(index, _) in chain {
            let clip = &animator.clips[index];
            let start = Clock {
                index,
                time: 0.,
                loops: 0.,
            };
            let end = Clock {
                time: clip.playback_duration(),
                ..start
            };
            cycle = compose(
                cycle,
                start.between(end, animator, 0, clip).delta.as_dvec3(),
            );
        }
        self.completed = compose(self.completed, repeat(cycle, count));
    }

    pub(super) fn finish(self, player: &AnimationPlayer2D, animator: &Animator2D) -> Vec3 {
        let mut delta = compose(
            self.completed,
            self.base.delta(player, animator, 0).delta.as_dvec3(),
        )
        .as_vec3();
        for (i, layer) in self.layers.iter().enumerate() {
            let motion = layer.delta(player, animator, i + 1);
            let weight = player.layer_weights[i];
            if !animator.layers[i].additive {
                delta *= Vec3::ONE - weight * motion.coverage;
            }
            delta += weight * motion.delta;
        }
        if delta.is_finite() { delta } else { Vec3::ZERO }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn controller() -> Result<Animator2D> {
        let mut a = Animator2D::from_clip(Animation::new(vec![[0.; 4]], 1.)?);
        a.clips.push(a.clips[0].clone());
        a.clips[1].name = "Fast".into();
        set_motion(&mut a.clips[0], 10., 4.)?;
        set_motion(&mut a.clips[1], -50., 8.)?;
        Ok(a)
    }

    fn set_motion(clip: &mut AnimationClip2D, offset: f32, speed: f32) -> Result<()> {
        clip.clear_curves();
        let mut curve = AnimationCurve2D::default();
        for (seconds, value) in [(0., offset), (1., offset + speed)] {
            curve.add_key(CurveKey2D {
                seconds,
                value,
                ..Default::default()
            });
        }
        clip.set_curve("", ClipProperty2D::LocalY, Some(curve))
    }

    #[test]
    fn native_root_motion_without_a_sprite() -> Result<()> {
        use crate::components::Transform;
        let mut world = World::new();
        let mut entity = None;
        let mut samples = 0;
        for line in include_str!("unity_root_motion.txt").lines() {
            let values = line
                .split_whitespace()
                .map(str::parse::<f32>)
                .collect::<std::result::Result<Vec<_>, _>>()?;
            let &[world_angle, base, dt, count, dx, dy, degrees, x] = values.as_slice() else {
                panic!("Bad motion sample")
            };
            if count == 1. {
                let mut animator = Animator2D::from_clip(Animation::new(vec![[0.; 4]], 1.)?);
                let clip = &mut animator.clips[0];
                clip.clear_curves();
                for (key, offset, speed) in [
                    (ClipProperty2D::LocalX, 10., 4.),
                    (ClipProperty2D::LocalAngle, base, 90.),
                ] {
                    let mut curve = AnimationCurve2D::default();
                    for seconds in [0., 1.] {
                        curve.add_key(CurveKey2D {
                            seconds,
                            value: offset + seconds * speed,
                            ..Default::default()
                        });
                    }
                    clip.set_curve("", key, Some(curve))?;
                }
                let mut player = AnimationPlayer2D::new(&animator)?;
                player.extract_root_motion = true;
                let transform = Transform {
                    rotation: glam::Quat::from_rotation_z(world_angle.to_radians()),
                    ..Default::default()
                };
                entity = Some(world.spawn((transform, animator, player)));
            }
            let e = entity.unwrap();
            update_animator(&world, e, dt)?;
            let player = world.get::<&AnimationPlayer2D>(e)?;
            assert!(
                player.delta_position().distance(glam::Vec2::new(dx, dy)) < 0.0001,
                "{line} {:?}",
                player.delta_position()
            );
            let angle = player.delta_rotation() - degrees.to_radians();
            assert!(angle.sin().abs() < 0.0001 && angle.cos() > 0., "{line}");
            assert_eq!(world.get::<&Transform>(e)?.position.x, x);
            samples += 1;
        }
        assert_eq!(samples, 30);
        Ok(())
    }

    #[test]
    fn loops_reverse_and_fade_use_displacements_not_absolute_origins() -> Result<()> {
        let animator = controller()?;
        let mut player = AnimationPlayer2D::new(&animator)?;
        player.extract_root_motion = true;
        player.advance(&animator, 2.75);
        assert_eq!(player.delta_position().y, 11.);
        player.step(&animator, -1.5, true);
        assert_eq!(player.delta_position().y, -6.);
        player.cross_fade_fixed(&animator, "Fast", 1., 0.)?;
        player.advance(&animator, 0.5);
        assert_eq!(player.delta_position().y, 3.);
        player.advance(&animator, 0.);
        assert_eq!(player.delta_position().y, 0.);
        Ok(())
    }

    #[test]
    fn one_shot_chain_accumulates_skipped_cycles() -> Result<()> {
        let mut animator = controller()?;
        for clip in &mut animator.clips {
            clip.playback = Playback2D::Once;
            clip.on_complete = Some(
                if clip.name == "Fast" {
                    "Default"
                } else {
                    "Fast"
                }
                .into(),
            );
        }
        let mut player = AnimationPlayer2D::new(&animator)?;
        player.extract_root_motion = true;
        player.advance(&animator, 2001.5);
        assert_eq!(player.delta_position().y, 12008.);
        Ok(())
    }
}
