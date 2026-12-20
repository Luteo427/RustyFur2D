use super::*;
use crate::components::{Light2D, SceneParent, Transform};
use glam::Quat;
use std::collections::BTreeMap;

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum ClipProperty2D {
    LocalX,
    LocalY,
    LocalDepth,
    LocalAngle,
    LocalScaleX,
    LocalScaleY,
    SpriteRed,
    SpriteGreen,
    SpriteBlue,
    SpriteAlpha,
    SpriteFlipX,
    LightIntensity,
    LightRadius,
    LightRed,
    LightGreen,
    LightBlue,
    Component { component: String, field: String },
}

impl ClipProperty2D {
    fn valid(&self) -> bool {
        match self {
            Self::Component { component, field } => {
                !component.trim().is_empty() && !field.trim().is_empty()
            }
            _ => true,
        }
    }
}

type ReadField = Box<dyn Fn(&World, Entity) -> Option<f32> + Send + Sync>;
type WriteField = Box<dyn Fn(&World, Entity, f32) + Send + Sync>;

/// Attach to the target entity. Curves store the names only, so loading a
/// serialized clip never executes code supplied by that clip.
#[derive(Default)]
pub struct AnimationBindings2D(BTreeMap<ClipProperty2D, (ReadField, WriteField)>);

impl AnimationBindings2D {
    /// Register a scalar channel, converting flags or integer values in the
    /// supplied accessors. The returned key can be passed directly to set_curve.
    pub fn bind<T: hecs::Component>(
        &mut self,
        field: &str,
        get: fn(&T) -> f32,
        set: fn(&mut T, f32),
    ) -> Result<ClipProperty2D> {
        use std::any::TypeId;
        ensure!(
            ![
                TypeId::of::<Self>(),
                TypeId::of::<Animator2D>(),
                TypeId::of::<AnimationPlayer2D>(),
                TypeId::of::<legacy::LegacyAnimation2D>()
            ]
            .contains(&TypeId::of::<T>()),
            "Cannot animate the evaluator itself"
        );
        let key = ClipProperty2D::Component {
            component: std::any::type_name::<T>().to_owned(),
            field: field.to_owned(),
        };
        ensure!(key.valid(), "Missing component field name");
        self.0.insert(
            key.clone(),
            (
                Box::new(move |world, e| world.get::<&T>(e).ok().map(|v| get(&v))),
                Box::new(move |world, e, value| {
                    if let Ok(mut v) = world.get::<&mut T>(e) {
                        set(&mut v, value);
                    }
                }),
            ),
        );
        Ok(key)
    }
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ClipPropertyCurve2D {
    pub path: String,
    pub property: ClipProperty2D,
    pub curve: AnimationCurve2D,
}
type Key = (String, ClipProperty2D);
pub(super) type Pose = BTreeMap<Key, (f32, f32)>;

impl AnimationClip2D {
    pub fn add_event(&mut self, event: AnimationEvent2D) -> Result<usize> {
        ensure!(
            event.valid(self.animation.frames.len()),
            "Invalid clip event"
        );
        let frame_seconds = self.animation.frame_seconds;
        self.events
            .sort_by(|a, b| a.time(frame_seconds).total_cmp(&b.time(frame_seconds)));
        let time = event.time(frame_seconds);
        let index = self
            .events
            .partition_point(|old| old.time(frame_seconds) <= time);
        self.events.insert(index, event);
        Ok(index)
    }
    pub fn clear_curves(&mut self) {
        self.sprite_curve_cleared = true;
        self.properties.clear();
        self.bones.clear();
    }
    pub fn set_curve(
        &mut self,
        path: &str,
        property: ClipProperty2D,
        curve: Option<AnimationCurve2D>,
    ) -> Result<()> {
        ensure!(property.valid(), "Missing animation binding");
        ensure!(valid_path(path), "Invalid relative animation path");
        if let Some(curve) = curve {
            ensure!(valid_curve(&curve, false), "Invalid property curve");
            if let Some(old) = self
                .properties
                .iter_mut()
                .find(|p| p.path == path && p.property == property)
            {
                old.curve = curve;
            } else {
                self.properties.push(ClipPropertyCurve2D {
                    path: path.to_owned(),
                    property,
                    curve,
                });
            }
        } else {
            self.properties
                .retain(|p| p.path != path || p.property != property);
        }
        Ok(())
    }
    pub(super) fn validate_property_curves(&self) -> Result<()> {
        let mut keys = HashSet::new();
        ensure!(
            self.properties.iter().all(|p| valid_path(&p.path)
                && p.property.valid()
                && keys.insert((&p.path, &p.property))
                && valid_curve(&p.curve, self.animation.legacy_frame_ticks.is_some())),
            "Invalid or duplicate property curve"
        );
        Ok(())
    }
    pub fn sample_animation(&self, world: &mut World, root: Entity, seconds: f32) -> Result<()> {
        ensure!(
            world.contains(root) && seconds.is_finite(),
            "Invalid sample target or time"
        );
        self.animation.validate_clip()?;
        let t = self.sample_time(f64::from(seconds));
        if let Some(mut sprite) = world
            .get::<&mut Sprite>(root)
            .ok()
            .filter(|_| !self.sprite_curve_cleared)
        {
            sprite.uv = self.animation.sprite_frame_at(t);
        }
        if let Some(mut skin) = world
            .get::<&mut crate::rig2d::SkinnedSprite2D>(root)
            .ok()
            .filter(|_| !self.bones.is_empty())
        {
            skin.animate(&self.bones, t as f32, None);
        }
        let mut pose = Pose::new();
        accumulate(&mut pose, self, t as f32, 1.);
        apply(world, root, &pose, &mut Default::default());
        Ok(())
    }
}
fn valid_path(path: &str) -> bool {
    path.is_empty()
        || path
            .split('/')
            .all(|s| !s.is_empty() && s != "." && s != "..")
}
fn valid_curve(c: &AnimationCurve2D, extracted: bool) -> bool {
    c.keys()
        .iter()
        .all(|k| k.seconds.is_finite() && k.valid_clip_values(extracted))
        && c.keys()
            .windows(2)
            .all(|p| p[0].seconds < p[1].seconds || extracted && p[0].seconds == p[1].seconds)
}
pub(super) fn accumulate(pose: &mut Pose, clip: &AnimationClip2D, seconds: f32, weight: f32) {
    if weight == 0. {
        return;
    }
    for track in &clip.properties {
        if let Some(value) = track.curve.evaluate(seconds) {
            let row = pose
                .entry((track.path.clone(), track.property.clone()))
                .or_default();
            row.0 += value * weight;
            row.1 += weight;
        }
    }
}
pub(super) fn layer(pose: &mut Pose, group: Pose, weight: f32, additive: bool) {
    for (key, (value, coverage)) in group {
        let row = pose.entry(key).or_default();
        if additive {
            row.0 += weight * value;
            row.1 += weight * coverage;
        } else {
            let keep = 1. - coverage * weight;
            row.0 = row.0 * keep + value * weight;
            row.1 = row.1 * keep + coverage * weight;
        }
    }
}

fn parent(world: &World, e: Entity) -> Transform {
    world
        .get::<&SceneParent>(e)
        .ok()
        .and_then(|p| world.get::<&Transform>(p.0).ok().map(|t| *t))
        .unwrap_or_default()
}
fn local(world: &World, e: Entity) -> Option<(Transform, Transform, Transform)> {
    let t = *world.get::<&Transform>(e).ok()?;
    let p = parent(world, e);
    let inverse = p.matrix().inverse();
    if !inverse.is_finite() {
        return None;
    }
    Some((
        t,
        p,
        Transform {
            position: inverse.transform_point3(t.position),
            rotation: p.rotation.inverse() * t.rotation,
            scale: t.scale / p.scale,
        },
    ))
}
fn read(world: &World, e: Entity, key: &ClipProperty2D) -> Option<f32> {
    use ClipProperty2D::*;
    Some(match key {
        Component { .. } => {
            let bindings = world.get::<&AnimationBindings2D>(e).ok()?;
            let (get, _) = bindings.0.get(key)?;
            return get(world, e);
        }
        LocalX | LocalY | LocalDepth | LocalAngle | LocalScaleX | LocalScaleY => {
            let (_, _, t) = local(world, e)?;
            match key {
                LocalX => t.position.x,
                LocalY => t.position.y,
                LocalDepth => t.position.z,
                LocalAngle => t.rotation.to_euler(glam::EulerRot::XYZ).2.to_degrees(),
                LocalScaleX => t.scale.x,
                _ => t.scale.y,
            }
        }
        SpriteRed | SpriteGreen | SpriteBlue | SpriteAlpha | SpriteFlipX => {
            let s = world.get::<&Sprite>(e).ok()?;
            match key {
                SpriteRed => s.tint[0],
                SpriteGreen => s.tint[1],
                SpriteBlue => s.tint[2],
                SpriteAlpha => s.tint[3],
                _ => f32::from(u8::from(s.flip_x)),
            }
        }
        _ => {
            let l = world.get::<&Light2D>(e).ok()?;
            match key {
                LightIntensity => l.intensity,
                LightRadius => l.radius,
                LightRed => l.color[0],
                LightGreen => l.color[1],
                _ => l.color[2],
            }
        }
    })
}
fn write(world: &World, e: Entity, key: &ClipProperty2D, value: f32) {
    use ClipProperty2D::*;
    match key {
        Component { .. } => {
            if let Ok(bindings) = world.get::<&AnimationBindings2D>(e) {
                if let Some((_, set)) = bindings.0.get(key) {
                    set(world, e, value);
                }
            }
        }
        LocalX | LocalY | LocalDepth | LocalAngle | LocalScaleX | LocalScaleY => {
            let Some((old, p, mut t)) = local(world, e) else {
                return;
            };
            match key {
                LocalX => t.position.x = value,
                LocalY => t.position.y = value,
                LocalDepth => t.position.z = value,
                LocalAngle => t.rotation = Quat::from_rotation_z(value.to_radians()),
                LocalScaleX => t.scale.x = value,
                _ => t.scale.y = value,
            }
            let new = Transform {
                position: p.matrix().transform_point3(t.position),
                rotation: p.rotation * t.rotation,
                scale: p.scale * t.scale,
            };
            let delta = new.matrix() * old.matrix().inverse();
            if delta.is_finite() {
                let spin = new.rotation * old.rotation.inverse();
                let scale = new.scale / old.scale;
                for child in crate::hierarchy::descendants_with::<Transform>(world, e, true)
                    .into_iter()
                    .filter(|v| *v != e)
                {
                    if let Ok(mut t) = world.get::<&mut Transform>(child) {
                        t.position = delta.transform_point3(t.position);
                        t.rotation = spin * t.rotation;
                        t.scale *= scale;
                    }
                }
            }
            if let Ok(mut dest) = world.get::<&mut Transform>(e) {
                *dest = new;
            }
        }
        SpriteRed | SpriteGreen | SpriteBlue | SpriteAlpha | SpriteFlipX => {
            if let Ok(mut s) = world.get::<&mut Sprite>(e) {
                match key {
                    SpriteRed => s.tint[0] = value,
                    SpriteGreen => s.tint[1] = value,
                    SpriteBlue => s.tint[2] = value,
                    SpriteAlpha => s.tint[3] = value,
                    _ => s.flip_x = value >= 0.5,
                }
            }
        }
        _ => {
            if let Ok(mut l) = world.get::<&mut Light2D>(e) {
                match key {
                    LightIntensity => l.intensity = value,
                    LightRadius => l.radius = value,
                    LightRed => l.color[0] = value,
                    LightGreen => l.color[1] = value,
                    _ => l.color[2] = value,
                }
            }
        }
    }
}

pub(super) type Rest = BTreeMap<Key, (Entity, f32)>;
pub(super) fn restore(world: &World, root: Entity, rest: &Rest) {
    for ((path, key), &(original, value)) in rest {
        let current = if path.is_empty() {
            Some(root)
        } else {
            crate::hierarchy::find_child(world, root, path)
        };
        if current == Some(original) && read(world, original, key).is_some() {
            write(world, original, key, value);
        }
    }
}
pub(super) fn apply(world: &World, root: Entity, pose: &Pose, rest: &mut Rest) {
    for ((path, key), &(sum, coverage)) in pose {
        let e = if path.is_empty() {
            Some(root)
        } else {
            crate::hierarchy::find_child(world, root, path)
        };
        let Some(e) = e else {
            continue;
        };
        let identity = (path.clone(), key.clone());
        let Some(current) = read(world, e, key) else {
            continue;
        };
        let entry = rest.entry(identity).or_insert((e, current));
        if entry.0 != e {
            *entry = (e, current);
        }
        let value = entry.1 * (1. - coverage) + sum;
        if value.is_finite() && value != current {
            write(world, e, key, value);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use glam::{Vec2, Vec3};
    #[test]
    fn custom_component_curves_round_trip_and_sample_by_path_and_type() -> Result<()> {
        #[derive(Default)]
        struct Gauge(f32);
        struct Limit(f32);
        let mut bindings = AnimationBindings2D::default();
        let gauge = bindings.bind::<Gauge>("value", |g| g.0, |g, v| g.0 = v)?;
        let limit = bindings.bind::<Limit>("value", |g| g.0, |g, v| g.0 = v)?;
        let mut world = World::new();
        let root = world.spawn((Gauge(77.),));
        let child = world.spawn((
            "Bar".to_owned(),
            SceneParent(root),
            bindings,
            Gauge::default(),
            Limit(0.),
        ));
        let mut controller = Animator2D::from_clip(Animation::new(vec![[0.; 4]], 1.)?);
        let clip = &mut controller.clips[0];
        for (key, value) in [(gauge.clone(), 1.), (limit, 8.), (gauge.clone(), 4.)] {
            let mut curve = AnimationCurve2D::default();
            curve.add_key(CurveKey2D {
                seconds: 0.,
                value,
                ..Default::default()
            });
            clip.set_curve("Bar", key, Some(curve))?;
        }
        assert_eq!(clip.properties.len(), 2);
        let saved = serde_json::to_string(&clip)?;
        let mut loaded: AnimationClip2D = serde_json::from_str(&saved)?;
        loaded.sample_animation(&mut world, root, 0.)?;
        assert_eq!(world.get::<&Gauge>(child)?.0, 4.);
        assert_eq!(world.get::<&Limit>(child)?.0, 8.);
        assert_eq!(world.get::<&Gauge>(root)?.0, 77.);
        loaded.set_curve("Bar", gauge, None)?;
        world.get::<&mut Gauge>(child)?.0 = 6.;
        loaded.sample_animation(&mut world, root, 0.)?;
        assert_eq!(world.get::<&Gauge>(child)?.0, 6.);
        let player = AnimationPlayer2D::new(&controller)?;
        world.insert(root, (controller, player))?;
        update_animators(&mut world, 0.25);
        assert_eq!(world.get::<&Gauge>(child)?.0, 4.);
        Ok(())
    }

    #[test]
    fn subframe_events_deliver_parameters_in_timestamp_order() -> Result<()> {
        let mut controller = Animator2D::from_clip(Animation::new(vec![[0.; 4]], 1.)?);
        for seconds in [0.75, 0.125] {
            controller.clips[0].add_event(AnimationEvent2D {
                seconds: Some(seconds),
                frame: 0,
                name: "Cue".into(),
                payload: "clip".into(),
                parameters: AnimationEventParameters2D {
                    integer: 3,
                    float: seconds,
                    object_reference: Some("Effects/Spark".into()),
                    require_receiver: true,
                },
            })?;
        }
        let mut player = AnimationPlayer2D::new(&controller)?;
        player.advance(&controller, 0.25);
        let events: Vec<_> = player.drain_events().collect();
        assert_eq!(events.len(), 1);
        assert_eq!(events[0].event, controller.clips[0].events[0]);
        player.advance(&controller, 0.6);
        assert_eq!(
            player.drain_events().next().unwrap().event.seconds,
            Some(0.75)
        );
        Ok(())
    }
    #[test]
    fn child_local_curve_plays_without_root_sprite_and_samples_without_advance() -> Result<()> {
        let mut controller = Animator2D::from_clip(Animation::new(vec![[0.; 4]], 1.)?);
        let mut curve = AnimationCurve2D::default();
        for (seconds, value) in [(0., 1.), (1., 5.)] {
            curve.add_key(CurveKey2D {
                seconds,
                value,
                ..Default::default()
            });
        }
        controller.clips[0].set_curve("Child", ClipProperty2D::LocalX, Some(curve))?;
        let player = AnimationPlayer2D::new(&controller)?;
        let mut world = World::new();
        let root = world.spawn((
            Transform::at(Vec3::new(10., 0., 0.)),
            player,
            controller.clone(),
        ));
        let child = world.spawn((
            String::from("Child"),
            Transform::at(Vec3::new(11., 0., 0.)),
            SceneParent(root),
            Sprite::solid(Vec2::ONE, [1.; 4]),
        ));
        update_animators(&mut world, 0.5);
        assert_eq!(world.get::<&Transform>(child)?.position.x, 13.);
        controller.clips[0].sample_animation(&mut world, root, 0.)?;
        assert_eq!(world.get::<&Transform>(child)?.position.x, 11.);
        controller.clips[0].add_event(AnimationEvent2D {
            seconds: None,
            parameters: Default::default(),
            frame: 0,
            name: "Cue".into(),
            payload: String::new(),
        })?;
        controller.clips[0].clear_curves();
        assert!(controller.clips[0].properties.is_empty());
        assert_eq!(controller.clips[0].events.len(), 1);
        assert_eq!(controller.clips[0].duration(), 0.);
        let authored = Sprite::solid(Vec2::ONE, [1.; 4]);
        let player = AnimationPlayer2D::new(&controller)?;
        let entity = world.spawn((authored, controller.clone(), player));
        controller.clips[0].sample_animation(&mut world, entity, 0.)?;
        assert_eq!(world.get::<&Sprite>(entity)?.uv, authored.uv);
        update_animators(&mut world, 0.1);
        assert_eq!(world.get::<&Sprite>(entity)?.uv, authored.uv);
        let mut player = world.get::<&mut AnimationPlayer2D>(entity)?;
        assert_eq!(player.drain_events().count(), 1);
        drop(player);
        update_animators(&mut world, 0.5);
        assert_eq!(
            world
                .get::<&mut AnimationPlayer2D>(entity)?
                .drain_events()
                .count(),
            0
        );
        controller.clips[0].events[0].seconds = Some(0.5);
        assert_eq!(controller.clips[0].duration(), 0.5);
        controller.clips[0].events[0].seconds = Some(-2.);
        assert_eq!(controller.clips[0].duration(), -2.);
        assert_eq!(controller.clips[0].sample_time(0.5), 0.);
        controller.clips[0].events.clear();
        assert_eq!(controller.clips[0].duration(), 1.);
        controller.clips[0].clear_curves();
        assert_eq!(controller.clips[0].duration(), 1.);
        Ok(())
    }
}
