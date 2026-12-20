use crate::{
    animation::{AnimationPlayer2D, Animator2D},
    camera::Camera,
    components::Transform,
    object_components::ObjectComponent as C,
    scene::{Scene, SceneObject},
};
use glam::Vec2;
use hecs::{Entity, World};
use serde::{Deserialize, Serialize};

macro_rules! setting {
    ($name:ident { $($field:ident: $field_type:ty = $default:expr),+ $(,)? }) => {
        #[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
        #[serde(default)]
        pub struct $name { $(pub $field: $field_type),+ }
        impl Default for $name {
            fn default() -> Self { Self { $($field: $default),+ } }
        }
    };
}

setting!(CameraBrain2D {
    blend_seconds: f32 = 0.35
});
setting!(VirtualCamera2D {
    height: f32 = 18.0,
    priority: i16 = 0,
    enabled: bool = true
});
setting!(CameraFollow2D {
    target: String = String::new(),
    damping: f32 = 5.0,
    offset: Vec2 = Vec2::ZERO
});
setting!(CameraBounds2D {
    half_size: Vec2 = Vec2::splat(10.0),
    center: Vec2 = Vec2::ZERO
});
setting!(CameraOffset2D {
    offset: Vec2 = Vec2::ZERO
});
setting!(CameraTargets2D { targets: Vec<String> = Vec::new() });
setting!(CameraFraming2D {
    target_group: String = String::new(),
    padding: f32 = 1.0,
    minimum: f32 = 3.0,
    maximum: f32 = 40.0
});
setting!(CameraImpulse2D {
    amplitude: f32 = 0.6,
    frequency: f32 = 15.0,
    duration: f32 = 0.35
});
setting!(CameraImpulseListener2D {
    strength: f32 = 1.0,
    radius: f32 = 20.0
});
setting!(CameraNoise2D {
    amplitude: f32 = 0.12,
    frequency: f32 = 4.0
});
setting!(CameraShot {
    camera: String = String::new(),
    state: String = String::new(),
    value: f32 = 1.0
});
setting!(CameraShots2D { subject: String = String::new(), shots: Vec<CameraShot> = Vec::new() });
setting!(CameraPixels2D {
    pixels_per_unit: u16 = 16
});

#[derive(Default)]
pub struct CameraImpulseState {
    remaining: f32,
}

pub fn emit_camera_impulse(world: &World, entity: Entity) -> anyhow::Result<()> {
    let config = world.get::<&CameraImpulse2D>(entity)?;
    world.get::<&mut CameraImpulseState>(entity)?.remaining = config.duration;
    Ok(())
}

pub fn step_camera_impulses(world: &mut World, dt: f32) {
    for (_, state) in world.query_mut::<&mut CameraImpulseState>() {
        state.remaining = (state.remaining - dt).max(0.0);
    }
}

macro_rules! component {
    ($object:expr, $variant:ident) => {
        $object.components.iter().find_map(|component| {
            if let C::$variant(config) = component {
                Some(config)
            } else {
                None
            }
        })
    };
}

#[derive(Default)]
pub(crate) struct CameraDirector2D {
    previous: Option<Camera>,
    follow: std::collections::HashMap<usize, Vec2>,
    pub(crate) timeline_camera: Option<usize>,
}

struct View<'a> {
    scene: &'a Scene,
    entities: &'a [Entity],
    world: &'a World,
    elapsed: f32,
    dt: f32,
    aspect: f32,
}

impl View<'_> {
    fn named(&self, name: &str) -> Option<usize> {
        if name.is_empty() {
            return None;
        }
        let mut matches = self
            .scene
            .objects
            .iter()
            .enumerate()
            .filter(|(i, object)| object.name == name && self.scene.active_in_hierarchy(*i));
        let (index, _) = matches.next()?;
        matches.next().is_none().then_some(index)
    }

    fn position(&self, index: usize) -> Vec2 {
        self.entities
            .get(index)
            .and_then(|&entity| self.world.get::<&Transform>(entity).ok())
            .map_or(
                self.scene.objects[index].transform.position.truncate(),
                |transform| transform.position.truncate(),
            )
    }

    fn group_bounds(&self, group: &CameraTargets2D) -> Option<(Vec2, Vec2)> {
        group
            .targets
            .iter()
            .filter_map(|name| self.named(name))
            .map(|index| {
                let position = self.position(index);
                (position, position)
            })
            .reduce(|(min, max), (p, q)| (min.min(p), max.max(q)))
    }

    fn clip(&self, subject: &str) -> Option<String> {
        let entity = *self.entities.get(self.named(subject)?)?;
        let player = self.world.get::<&AnimationPlayer2D>(entity).ok()?;
        let animator = self.world.get::<&Animator2D>(entity).ok()?;
        Some(player.current_clip(&animator).to_owned())
    }

    fn visible(&self, origin: Vec2, target: Vec2) -> bool {
        !self
            .world
            .query::<(&Transform, &crate::components::Collider2D)>()
            .iter()
            .any(|(_, (t, shape))| {
                let center = t.position.truncate();
                let bounds = (center - shape.half_extents, center + shape.half_extents);
                if (target - center).abs().cmple(shape.half_extents).all() {
                    return false;
                }
                intersects_segment(origin, target, bounds)
            })
    }
}

fn intersects_segment(origin: Vec2, target: Vec2, (min, max): (Vec2, Vec2)) -> bool {
    let delta = target - origin;
    let mut near = 0.0_f32;
    let mut far = 1.0_f32;
    for axis in 0..2 {
        if delta[axis].abs() < 1e-6 {
            if origin[axis] < min[axis] || origin[axis] > max[axis] {
                return false;
            }
        } else {
            let a = (min[axis] - origin[axis]) / delta[axis];
            let b = (max[axis] - origin[axis]) / delta[axis];
            near = near.max(a.min(b));
            far = far.min(a.max(b));
            if near > far {
                return false;
            }
        }
    }
    true
}

impl CameraDirector2D {
    pub(crate) fn sample(
        &mut self,
        scene: &Scene,
        entities: &[Entity],
        world: &World,
        elapsed: f32,
        dt: f32,
        aspect: f32,
    ) -> Option<Camera> {
        let view = View {
            scene,
            entities,
            world,
            elapsed,
            dt,
            aspect,
        };
        let active = || {
            scene
                .objects
                .iter()
                .enumerate()
                .filter(|(i, _)| scene.active_in_hierarchy(*i))
        };
        let brain = active().find_map(|(_, object)| component!(object, CinemachineBrain));
        let director = active().find_map(|(_, object)| self.directed_camera(&view, object));
        let prioritized = active()
            .filter_map(|(index, object)| {
                let config =
                    component!(object, CinemachineCamera).filter(|config| config.enabled)?;
                Some((config.priority, index))
            })
            .max_by_key(|&(priority, index)| (priority, std::cmp::Reverse(index)))
            .map(|(_, index)| index);
        let timeline = self
            .timeline_camera
            .filter(|&index| index < scene.objects.len() && scene.active_in_hierarchy(index))
            .and_then(|index| self.camera(&view, index));
        let selected = timeline
            .or(director)
            .or_else(|| prioritized.and_then(|index| self.camera(&view, index)))
            .or_else(|| {
                active().find_map(|(index, object)| {
                    object
                        .camera_height()
                        .and_then(|_| self.camera(&view, index))
                })
            });
        let Some(mut camera) = selected else {
            self.previous = None;
            return None;
        };
        if let (None, Some(brain), Some(previous)) = (self.timeline_camera, brain, &self.previous) {
            if brain.blend_seconds > 0.0 {
                let k = -(-dt / brain.blend_seconds).exp_m1();
                camera.target = previous.target.lerp(camera.target, k);
                camera.height = previous.height + (camera.height - previous.height) * k;
            }
        }
        self.previous = Some(camera.clone());
        Some(camera)
    }

    fn camera(&mut self, view: &View<'_>, index: usize) -> Option<Camera> {
        let object = &view.scene.objects[index];
        let virtual_camera = component!(object, CinemachineCamera);
        if virtual_camera.is_some_and(|camera| !camera.enabled) {
            return None;
        }
        let height = virtual_camera
            .map(|camera| camera.height)
            .or_else(|| object.camera_height())?;
        let mut camera = Camera {
            target: view.position(index),
            height,
            pixels_per_unit: object.pixel_perfect,
            virtual_pixel_grid:false,
            render: component!(object, UniversalAdditionalCameraData)
                .copied()
                .unwrap_or_default(),
        };
        if let Some(dolly) = component!(object, CinemachineSplineDolly) {
            if let Some(position) = crate::spline::camera_position(
                view.scene,
                view.entities,
                view.world,
                index,
                dolly,
                view.elapsed,
            ) {
                camera.target = position;
            }
        }
        if let Some(follow) = component!(object, CinemachineFollow)
            .or_else(|| component!(object, CinemachinePositionComposer))
        {
            if let Some(target) = view.named(&follow.target) {
                let desired = view.position(target) + follow.offset;
                let previous = self.follow.entry(index).or_insert(camera.target);
                let alpha = if follow.damping == 0.0 {
                    1.0
                } else {
                    -(-view.dt * follow.damping).exp_m1()
                };
                *previous = previous.lerp(desired, alpha);
                camera.target = *previous;
            }
        }
        if let Some(config) = component!(object, CinemachineGroupFraming) {
            let group = view
                .named(&config.target_group)
                .and_then(|i| component!(&view.scene.objects[i], CinemachineTargetGroup))
                .or_else(|| component!(object, CinemachineTargetGroup));
            if let Some((min, max)) = group.and_then(|group| view.group_bounds(group)) {
                camera.target = (min + max) * 0.5;
                let size = max - min;
                camera.height = (size.y.max(size.x / view.aspect.max(0.1)) + 2.0 * config.padding)
                    .clamp(config.minimum, config.maximum);
            }
        } else if let Some((min, max)) =
            component!(object, CinemachineTargetGroup).and_then(|group| view.group_bounds(group))
        {
            camera.target = (min + max) * 0.5;
        }
        if let Some(offset) = component!(object, CinemachineCameraOffset) {
            camera.target += offset.offset;
        }
        if let Some(noise) = component!(object, CinemachineBasicMultiChannelPerlin) {
            camera.target += shake(view.elapsed, noise.frequency) * noise.amplitude;
        }
        if let Some(listener) = component!(object, CinemachineImpulseListener) {
            for (_, (t, source, state)) in view
                .world
                .query::<(&Transform, &CameraImpulse2D, &CameraImpulseState)>()
                .iter()
            {
                let falloff = (1.0
                    - camera.target.distance(t.position.truncate()) / listener.radius)
                    .clamp(0.0, 1.0);
                if state.remaining > 0.0 {
                    let envelope = state.remaining / source.duration;
                    camera.target += shake(source.duration - state.remaining, source.frequency)
                        * source.amplitude
                        * listener.strength
                        * envelope
                        * falloff;
                }
            }
        }
        if let Some(confiner) = component!(object, CinemachineConfiner2D) {
            let center = view.position(index) + confiner.center;
            let half_view = Vec2::new(view.aspect, 1.0) * camera.height * 0.5;
            let travel = (confiner.half_size - half_view).max(Vec2::ZERO);
            camera.target = camera.target.clamp(center - travel, center + travel);
        }
        if let Some(pixel) = component!(object, CinemachinePixelPerfect) {
            camera.pixels_per_unit = Some(pixel.pixels_per_unit);
            camera.virtual_pixel_grid=true;
        }
        Some(camera)
    }

    fn directed_camera(&mut self, view: &View<'_>, object: &SceneObject) -> Option<Camera> {
        if let Some(config) = component!(object, CinemachineStateDrivenCamera) {
            let state = view.clip(&config.subject)?;
            let shot = config.shots.iter().find(|shot| shot.state == state)?;
            return self.camera(view, view.named(&shot.camera)?);
        }
        if let Some(config) = component!(object, CinemachineSequencerCamera) {
            let total = config
                .shots
                .iter()
                .map(|shot| shot.value.max(0.01))
                .sum::<f32>();
            let mut time = view.elapsed.rem_euclid(total.max(0.01));
            for shot in &config.shots {
                time -= shot.value.max(0.01);
                if time < 0.0 {
                    return self.camera(view, view.named(&shot.camera)?);
                }
            }
        }
        if let Some(config) = component!(object, CinemachineMixingCamera) {
            let mut sum = 0.0;
            let mut position = Vec2::ZERO;
            let mut height = 0.0;
            let mut base = None;
            for shot in config.shots.iter().filter(|shot| shot.value > 0.0) {
                if let Some(camera) = view
                    .named(&shot.camera)
                    .and_then(|index| self.camera(view, index))
                {
                    sum += shot.value;
                    position += camera.target * shot.value;
                    height += camera.height * shot.value;
                    base = Some(camera);
                }
            }
            if let Some(mut camera) = base {
                camera.target = position / sum;
                camera.height = height / sum;
                return Some(camera);
            }
        }
        if let Some(config) = component!(object, CinemachineClearShot) {
            let subject = view.position(view.named(&config.subject)?);
            return config
                .shots
                .iter()
                .filter_map(|shot| view.named(&shot.camera))
                .filter(|&camera| view.visible(view.position(camera), subject))
                .min_by(|&a, &b| {
                    view.position(a)
                        .distance_squared(subject)
                        .total_cmp(&view.position(b).distance_squared(subject))
                })
                .and_then(|index| self.camera(view, index));
        }
        None
    }
}

fn shake(time: f32, frequency: f32) -> Vec2 {
    let sample = time * frequency;
    let phase = sample.fract();
    let smooth = phase * phase * (3.0 - 2.0 * phase);
    let hash = |index: u32| {
        let value = index.wrapping_mul(1664525).wrapping_add(1013904223);
        ((value ^ (value >> 11)) & 1023) as f32 / 511.5 - 1.0
    };
    let frame = sample.floor() as u32;
    let axis = |salt| {
        let a = hash(frame.wrapping_add(salt));
        a + (hash(frame.wrapping_add(salt).wrapping_add(1)) - a) * smooth
    };
    Vec2::new(axis(11), axis(97))
}
