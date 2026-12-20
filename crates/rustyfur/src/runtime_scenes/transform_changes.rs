mod access;
pub use access::SceneTransformAccess2D;
use super::*;
use crate::components::Transform;
use std::sync::Arc;

pub type SceneTransformCallback = Arc<dyn Fn(SceneTransformChange) + Send + Sync>;

#[derive(Clone, Copy, Debug)]
pub struct SceneTransformChange {
    pub entity: Entity,
    pub current: Transform,
    pub reason: u8,
}

impl SceneTransformChange {
    pub const WORLD_POSITION: u8 = 1;
    pub const WORLD_ROTATION: u8 = 2;
    pub const WORLD_SCALE: u8 = 4;
    pub const LOCAL_POSITION: u8 = 8;
    pub const LOCAL_ROTATION: u8 = 16;
    pub const LOCAL_SCALE: u8 = 32;
    pub const ANIMATION: u8 = 64;
    pub const PARENT_HIERARCHY: u8 = 128;
    pub const ANY_WORLD: u8 = 7;
    pub const ANY_LOCAL: u8 = 56;
}

fn pose(world: &World, e: Entity) -> Option<Transform> {
    world.get::<&Transform>(e).ok().map(|t| *t)
}

fn parent(world: &World, e: Entity) -> Option<Entity> {
    world.get::<&SceneParent>(e).ok().map(|p| p.0)
}

fn local(world: &World, e: Entity, t: Transform) -> Transform {
    let Some(p) = parent(world, e).and_then(|p| pose(world, p)) else {
        return t;
    };
    let inverse = p.matrix().inverse();
    if !inverse.is_finite() {
        return t;
    }
    Transform {
        position: inverse.transform_point3(t.position),
        rotation: p.rotation.inverse() * t.rotation,
        scale: t.scale / p.scale,
    }
}

fn changes(a: Transform, b: Transform) -> u8 {
    u8::from(a.position != b.position)
        | (u8::from(a.rotation != b.rotation) << 1)
        | (u8::from(a.scale != b.scale) << 2)
}

struct Watch {
    last: Transform,
    local: Transform,
    parent: Option<Entity>,
    pending: u8,
    targets: Vec<SceneTransformCallback>,
}

impl Watch {
    fn send(&self, entity: Entity, current: Transform, reason: u8) {
        for handler in &self.targets {
            handler(SceneTransformChange {
                entity,
                current,
                reason,
            });
        }
    }
    fn hierarchy_changed(&mut self, world: &World, e: Entity, t: Transform) {
        self.parent = parent(world, e);
        self.local = local(world, e, t);
        self.pending |= SceneTransformChange::ANY_WORLD;
        self.send(e, t, SceneTransformChange::PARENT_HIERARCHY);
    }
}

#[derive(Default)]
pub(super) struct TransformChanges(BTreeMap<Entity, Watch>);

impl TransformChanges {
    pub(super) fn forget(&mut self, e: Entity) {
        self.0.remove(&e);
    }

    pub(super) fn watches(&self, e: Entity) -> bool {
        self.0.contains_key(&e)
    }

    pub(super) fn record_write(&mut self, world: &World, e: Entity, before: Transform) {
        if let (Some(watch), Some(after)) = (self.0.get_mut(&e), pose(world, e)) {
            watch.pending |= changes(before, after)
                | (changes(local(world, e, before), local(world, e, after)) << 3);
        }
    }

    pub(super) fn reparented(&mut self, world: &World, e: Entity) {
        if let Some(watch) = self.0.get_mut(&e) {
            if let Some(t) = pose(world, e) {
                watch.hierarchy_changed(world, e, t);
            }
        }
    }
}

impl RuntimeScenes {
    /// Share the same Arc to identify a registration across calls.
    pub fn register_transform_change(
        &mut self,
        entity: Entity,
        target: &SceneTransformCallback,
    ) -> Result<bool> {
        let t = pose(&self.world, entity).context("Missing scene transform")?;
        let watch = self
            .transform_changes
            .0
            .entry(entity)
            .or_insert_with(|| Watch {
                last: t,
                local: local(&self.world, entity, t),
                parent: parent(&self.world, entity),
                pending: 0,
                targets: Vec::new(),
            });
        if watch.targets.iter().any(|other| Arc::ptr_eq(other, target)) {
            return Ok(false);
        }
        watch.targets.push(target.clone());
        Ok(true)
    }
    pub fn unregister_transform_change(
        &mut self,
        entity: Entity,
        target: &SceneTransformCallback,
    ) -> bool {
        let Some(watch) = self.transform_changes.0.get_mut(&entity) else {
            return false;
        };
        let count = watch.targets.len();
        watch.targets.retain(|other| !Arc::ptr_eq(other, target));
        let removed = count != watch.targets.len();
        if watch.targets.is_empty() {
            self.transform_changes.0.remove(&entity);
        }
        removed
    }
    /// Accumulate changes from animation or custom writers, including writes
    /// that restore the original value before the next check.
    pub fn mark_transform_changed(&mut self, entity: Entity, reason: u8) {
        if let Some(watch) = self.transform_changes.0.get_mut(&entity) {
            watch.pending |= reason;
        }
    }
    /// Return the number of changed transforms, independent of subscriber count.
    pub fn check_transform_changes(&mut self) -> usize {
        let world = &self.world;
        let mut count = 0;
        self.transform_changes.0.retain(|&e, watch| {
            let Some(t) = pose(world, e) else {
                return false;
            };
            if parent(world, e) != watch.parent {
                watch.hierarchy_changed(world, e, t);
            }
            let relative = local(world, e, t);
            let reason = std::mem::take(&mut watch.pending)
                | changes(watch.last, t)
                | (changes(watch.local, relative) << 3);
            watch.last = t;
            watch.local = relative;
            if reason != 0 {
                watch.send(e, t, reason);
                count += 1;
            }
            true
        });
        count
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use glam::Vec3;
    #[test]
    fn native_scene_change_reasons_and_callback_identity() -> Result<()> {
        let mut scenes = RuntimeScenes::default();
        scenes.create("external");
        let e = scenes.spawn((Transform::default(),))?;
        let p = scenes.spawn((Transform::default(),))?;
        let trace = Arc::new(std::sync::Mutex::new(Vec::new()));
        let target = |id| -> SceneTransformCallback {
            let trace = trace.clone();
            Arc::new(move |event| trace.lock().unwrap().push((id, event.reason)))
        };
        let a = target(1);
        let b = target(2);
        assert!(scenes.register_transform_change(e, &a)?);
        assert!(!scenes.register_transform_change(e, &a)?);
        assert_eq!(scenes.check_transform_changes(), 0);
        scenes.world.get::<&mut Transform>(e)?.position = Vec3::ONE;
        assert_eq!(scenes.check_transform_changes(), 1);
        scenes.world.get::<&mut Transform>(e)?.rotation = glam::Quat::from_rotation_z(0.5);
        scenes.check_transform_changes();
        scenes.world.get::<&mut Transform>(e)?.scale = Vec3::splat(2.);
        scenes.check_transform_changes();
        scenes.set_object_parent(e, Some(p))?;
        assert_eq!(trace.lock().unwrap().last(), Some(&(1, 128)));
        assert_eq!(scenes.check_transform_changes(), 1);
        crate::hierarchy::translate(
            &mut scenes.world,
            p,
            Vec3::ONE,
            crate::hierarchy::TranslationSpace2D::World,
        )?;
        scenes.check_transform_changes();
        scenes.register_transform_change(e, &b)?;
        scenes.world.get::<&mut Transform>(e)?.position = Vec3::ZERO;
        scenes.world.get::<&mut Transform>(e)?.scale = Vec3::ONE;
        assert_eq!(scenes.check_transform_changes(), 1);
        assert!(scenes.unregister_transform_change(e, &a));
        scenes.world.get::<&mut Transform>(e)?.position = Vec3::ONE;
        scenes.check_transform_changes();
        assert_eq!(
            *trace.lock().unwrap(),
            [
                (1, 9),
                (1, 18),
                (1, 36),
                (1, 128),
                (1, 7),
                (1, 1),
                (1, 45),
                (2, 45),
                (2, 9)
            ]
        );
        for position in [Vec3::ZERO, Vec3::ONE] {
            scenes.with_component_mut::<Transform, _>(e, |t| t.position = position);
        }
        assert_eq!(scenes.check_transform_changes(), 1);
        assert_eq!(trace.lock().unwrap().last(), Some(&(2, 9)));
        assert_eq!(scenes.check_transform_changes(), 0);
        scenes.mark_transform_changed(e, SceneTransformChange::ANIMATION);
        scenes.finish_frame(0.)?;
        assert_eq!(trace.lock().unwrap().last(), Some(&(2, 64)));
        scenes.world.despawn(e)?;
        assert_eq!(scenes.check_transform_changes(), 0);
        assert!(!scenes.unregister_transform_change(e, &b));
        Ok(())
    }
}
