use super::*;
use crate::components::SceneParent;
use std::collections::HashMap;

#[derive(Clone, Copy, Default, PartialEq, Eq, Debug, serde::Serialize, serde::Deserialize)]
pub enum SimulationType2D {
    #[default]
    Script,
    FixedUpdate,
    Update,
}

#[derive(Clone, Copy, Default, PartialEq, Eq, Debug, serde::Serialize, serde::Deserialize)]
pub enum TransformTweenMode2D {
    #[default]
    Off,
    Sequential,
    Parallel,
    Custom,
}

#[derive(Clone, Copy, Default, PartialEq, Eq, Debug)]
pub enum BodyTweenMode2D {
    Off,
    #[default]
    Current,
    Interpolate,
    Extrapolate,
}

#[derive(Clone, Copy, Debug)]
pub struct TransformTween2D {
    pub transform_depth: u32,
    pub target: Entity,
    pub update: BodyUpdate2D,
    pub from: Transform,
    pub mode: BodyTweenMode2D,
    pub fast_2d: bool,
}

impl TransformTween2D {
    pub fn pose(
        self,
        plane: plane::ScenePhysicsPlane2D,
        fraction: f32,
        seconds: f32,
    ) -> Result<Transform> {
        let mode = match self.mode {
            BodyTweenMode2D::Current => TransformWriteMode2D::Simulation,
            BodyTweenMode2D::Interpolate => TransformWriteMode2D::Interpolate(fraction),
            BodyTweenMode2D::Extrapolate => TransformWriteMode2D::Extrapolate(seconds),
            BodyTweenMode2D::Off => return Ok(self.from),
        };
        let (position, rotation) = mode.scene_pose(
            self.update,
            plane,
            (self.from.position, self.from.rotation),
            self.fast_2d,
        )?;
        Ok(Transform {
            position,
            rotation,
            ..self.from
        })
    }
}

#[derive(Clone, Copy, Debug)]
pub struct SceneWriteContext2D {
    pub world_id: u64,
    pub simulation_type: SimulationType2D,
    pub tween_mode: TransformTweenMode2D,
    pub plane: plane::ScenePhysicsPlane2D,
    pub interpolation_time: f32,
    pub extrapolation_time: f32,
}

pub trait TransformWriteCallback2D: Send + Sync {
    fn on_transform_write(
        &self,
        context: SceneWriteContext2D,
        tweens: &mut [TransformTween2D],
        scene: &mut World,
    );
    fn on_transform_tween_write(
        &self,
        context: SceneWriteContext2D,
        tweens: &[TransformTween2D],
        scene: &mut World,
    );
}

#[derive(Default)]
pub(super) struct Schedule {
    simulation: SimulationType2D,
    mode: TransformTweenMode2D,
    target: Option<Box<dyn TransformWriteCallback2D>>,
    pending: Vec<TransformTween2D>,
}

impl PhysicsWorld2D {
    pub(in crate::physics::world) fn remove_body_tween(&mut self, body: PhysicsBodyHandle) {
        self.transform_observers
            .schedule
            .pending
            .retain(|t| t.update.body != body);
    }
    pub(in crate::physics::world) fn invalidate_transform_tweens(&mut self) {
        self.transform_observers.schedule.pending.clear();
    }
    /// Only fixed-step simulations expose the per-frame buffer. Script-controlled
    /// interpolation still uses the private batch in tween_scene.
    pub fn transform_write_tweens(&self) -> &[TransformTween2D] {
        let schedule = &self.transform_observers.schedule;
        if schedule.simulation == SimulationType2D::FixedUpdate {
            &schedule.pending
        } else {
            &[]
        }
    }
    pub fn set_simulation_type(&mut self, value: SimulationType2D) {
        if self.simulation_type() != value {
            self.transform_observers.schedule.pending.clear();
            self.options.simulation_type=value;
            self.transform_observers.schedule.simulation = value;
        }
    }
    pub fn simulation_type(&self) -> SimulationType2D {
        self.transform_observers.schedule.simulation
    }
    pub fn set_transform_tween_mode(&mut self, value: TransformTweenMode2D) {
        self.options.transform_tween_mode=value;
        self.transform_observers.schedule.mode = value;
        if value == TransformTweenMode2D::Off {
            self.transform_observers.schedule.pending.clear();
        }
    }
    pub fn set_transform_callback(&mut self, value: Option<Box<dyn TransformWriteCallback2D>>) {
        self.transform_observers.schedule.target = value;
    }
    pub fn set_body_tween_mode(
        &mut self,
        body: PhysicsBodyHandle,
        mode: BodyTweenMode2D,
    ) -> Result<()> {
        self.world.insert_one(self.entity(body)?, mode)?;
        self.transform_observers
            .schedule
            .pending
            .retain(|t| t.update.body != body);
        Ok(())
    }
    fn scene_write_context(&self, fraction: f32, seconds: f32) -> SceneWriteContext2D {
        SceneWriteContext2D {
            world_id: self.id,
            simulation_type: self.simulation_type(),
            tween_mode: self.transform_observers.schedule.mode,
            plane: self.transform_observers.plane,
            interpolation_time: fraction,
            extrapolation_time: seconds,
        }
    }

    /// Simulate and capture the starting scene poses exactly once for this step.
    pub fn step_scene(&mut self, scene: &mut World, dt: f32) -> Result<()> {
        ensure!(dt.is_finite() && dt > 0., "Invalid simulation step");
        self.simulate(dt)?;
        let context = self.scene_write_context(1., 0.);
        let mut batch = std::mem::take(&mut self.transform_observers.schedule.pending);
        batch.clear();
        let mut immediate = Vec::new();
        for &update in self.body_updates() {
            let Some(target) = self.bound_target(update.body, scene) else {
                continue;
            };
            let Some(from) = scene.get::<&Transform>(target).ok().map(|t| *t) else {
                continue;
            };
            let write = self.body_transform_write_mode(update.body)?;
            if write == SceneTransformWriteMode2D::Off {
                continue;
            }
            let mode = self
                .world
                .get::<&BodyTweenMode2D>(update.body.entity)
                .map_or(BodyTweenMode2D::Current, |m| *m);
            if mode == BodyTweenMode2D::Off {
                continue;
            }
            let mut item = TransformTween2D {
                transform_depth: 0,
                target,
                update,
                from,
                mode,
                fast_2d: write == SceneTransformWriteMode2D::Fast2D,
            };
            if write != SceneTransformWriteMode2D::Custom {
                if context.tween_mode == TransformTweenMode2D::Off
                    || context.simulation_type == SimulationType2D::Update
                {
                    item.mode = BodyTweenMode2D::Current;
                }
                // Predict from the latest physics pose. Interpolation instead
                // starts at the preceding simulation step, never a partial render.
                let base = match item.mode {
                    BodyTweenMode2D::Extrapolate => Some(update.current),
                    BodyTweenMode2D::Interpolate => Some(update.previous),
                    _ => None,
                };
                if let Some(pose) = base {
                    let (p, r) = context.plane.tween_pose(
                        pose,
                        (from.position, from.rotation),
                        item.fast_2d,
                    )?;
                    item.from.position = p;
                    item.from.rotation = r;
                }
                if item.mode == BodyTweenMode2D::Current {
                    immediate.push(item);
                }
            }
            if context.simulation_type == SimulationType2D::FixedUpdate
                && context.tween_mode == TransformTweenMode2D::Off
            {
                item.mode = mode;
            }
            batch.push(item);
        }
        apply_batch(scene, context, &immediate)?;
        if !batch.is_empty()
            && self.transform_observers.scene_mode == SceneTransformWriteMode2D::Custom
        {
            if let Some(callback) = &self.transform_observers.schedule.target {
                callback.on_transform_write(context, &mut batch, scene);
            }
        }
        if context.simulation_type == SimulationType2D::Update
            || (context.tween_mode == TransformTweenMode2D::Off
                && context.simulation_type != SimulationType2D::FixedUpdate)
        {
            batch.clear();
        } else {
            // Keep Current targets in a mixed hierarchy so that an interpolated
            // parent does not override an independently simulated child.
            batch.retain(|item| item.mode != BodyTweenMode2D::Off);
        }
        if context.tween_mode != TransformTweenMode2D::Parallel {
            for item in &mut batch {
                let mut at = item.target;
                while let Ok(parent) = scene.get::<&SceneParent>(at) {
                    if !scene.contains(parent.0) {
                        break;
                    }
                    item.transform_depth += 1;
                    ensure!(
                        item.transform_depth < scene.len(),
                        "Cycle in transform hierarchy"
                    );
                    at = parent.0;
                }
            }
            batch.sort_by_key(|t| t.transform_depth);
        }
        self.transform_observers.schedule.pending = batch;
        Ok(())
    }

    pub fn tween_scene(&mut self, scene: &mut World, fraction: f32, seconds: f32) -> Result<()> {
        ensure!(
            fraction.is_finite() && seconds.is_finite() && seconds >= 0.,
            "Invalid tween time"
        );
        let context = self.scene_write_context(fraction.clamp(0., 1.), seconds);
        if context.tween_mode == TransformTweenMode2D::Off {
            return Ok(());
        }
        let mut batch = std::mem::take(&mut self.transform_observers.schedule.pending);
        batch.retain(|item| self.bound_target(item.update.body, scene) == Some(item.target));
        if batch.is_empty() {
            return Ok(());
        }
        let result = if context.tween_mode == TransformTweenMode2D::Custom {
            if let Some(callback) = &self.transform_observers.schedule.target {
                callback.on_transform_tween_write(context, &batch, scene);
            }
            Ok(())
        } else {
            apply_batch(scene, context, &batch)
        };
        self.transform_observers.schedule.pending = batch;
        result
    }
}

fn for_chunks<T: Send>(items: &mut [T], parallel: bool, process: impl Fn(&mut [T]) + Sync) {
    if !parallel || items.len() < 2 {
        process(items);
        return;
    }
    let threads = std::thread::available_parallelism()
        .map_or(1, usize::from)
        .min(items.len());
    let size = items.len().div_ceil(threads);
    std::thread::scope(|s| {
        for chunk in items.chunks_mut(size) {
            s.spawn(|| process(chunk));
        }
    });
}

fn apply_batch(
    scene: &mut World,
    context: SceneWriteContext2D,
    items: &[TransformTween2D],
) -> Result<()> {
    if items.is_empty() {
        return Ok(());
    }
    let parallel = context.tween_mode == TransformTweenMode2D::Parallel;
    let mut poses: Vec<_> = items.iter().map(|item| (item, None)).collect();
    for_chunks(&mut poses, parallel, |chunk| {
        for (item, output) in chunk {
            *output = Some(item.pose(
                context.plane,
                context.interpolation_time,
                context.extrapolation_time,
            ));
        }
    });
    let mut targets = HashMap::new();
    for (item, pose) in poses {
        targets.insert(item.target, pose.unwrap()?);
    }
    // Each descendant follows its nearest bound ancestor, including when
    // both the parent and child have independent body writers.
    let mut pending = HashMap::new();
    for (entity, old) in scene.query::<&Transform>().iter() {
        let mut at = entity;
        for _ in 0..scene.len() {
            if let Some(&next) = targets.get(&at) {
                if at == entity {
                    pending.insert(entity, next);
                } else if let Ok(previous) = scene.get::<&Transform>(at) {
                    let rotation = next.rotation * previous.rotation.conjugate();
                    pending.insert(
                        entity,
                        Transform {
                            position: next.position + rotation * (old.position - previous.position),
                            rotation: (rotation * old.rotation).normalize(),
                            ..*old
                        },
                    );
                }
                break;
            }
            let Ok(parent) = scene.get::<&SceneParent>(at) else {
                break;
            };
            at = parent.0;
        }
    }
    let mut writes: Vec<_> = scene
        .query_mut::<&mut Transform>()
        .into_iter()
        .filter_map(|(e, t)| pending.remove(&e).map(|value| (t, value)))
        .collect();
    for_chunks(&mut writes, parallel, |chunk| {
        for (dest, value) in chunk {
            **dest = *value;
        }
    });
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use glam::Vec3;
    use std::sync::{Arc, Mutex};

    #[test]
    fn fixed_tweens_report_sequential_depth_and_parallel_submission_order() -> Result<()> {
        for mode in [
            TransformTweenMode2D::Sequential,
            TransformTweenMode2D::Parallel,
            TransformTweenMode2D::Custom,
            TransformTweenMode2D::Off,
        ] {
            let mut world = PhysicsWorld2D::new();
            world.set_simulation_type(SimulationType2D::FixedUpdate);
            world.set_scene_transform_write_mode(SceneTransformWriteMode2D::Fast2D);
            world.set_transform_tween_mode(mode);
            let mut scene = World::new();
            let root = scene.spawn((Transform::default(),));
            let child = scene.spawn((Transform::default(), SceneParent(root)));
            let leaf = scene.spawn((Transform::default(), SceneParent(child)));
            for target in [leaf, root, child] {
                let h = world.create_body(Default::default(), Default::default())?;
                world.set_velocity(h, Vec2::X, 0.)?;
                world.set_transform_object(h, &mut scene, Some(target))?;
                if target != root {
                    world.set_body_tween_mode(h, BodyTweenMode2D::Interpolate)?;
                }
            }
            assert!(world.transform_write_tweens().is_empty());
            for _ in 0..2 {
                world.step_scene(&mut scene, 0.1)?;
                let order: Vec<_> = world
                    .transform_write_tweens()
                    .iter()
                    .map(|t| (t.target, t.transform_depth))
                    .collect();
                if mode != TransformTweenMode2D::Parallel {
                    assert_eq!(order, [(root, 0), (child, 1), (leaf, 2)]);
                } else {
                    assert_eq!(order, [(leaf, 0), (root, 0), (child, 0)]);
                }
            }
            world.step(0.1);
            assert!(world.transform_write_tweens().is_empty());
            world.set_simulation_type(SimulationType2D::Script);
            world.step_scene(&mut scene, 0.1)?;
            assert!(world.transform_write_tweens().is_empty());
        }
        Ok(())
    }

    #[test]
    fn parallel_and_sequential_hierarchies_match_and_ignore_foreign_entities() -> Result<()> {
        for mode in [
            TransformTweenMode2D::Sequential,
            TransformTweenMode2D::Parallel,
        ] {
            let mut world = PhysicsWorld2D::new();
            world.set_gravity(Vec2::ZERO)?;
            world.set_scene_transform_write_mode(SceneTransformWriteMode2D::Fast2D);
            world.set_transform_tween_mode(mode);
            let mut scene = World::new();
            let root = scene.spawn((Transform::default(),));
            let child = scene.spawn((Transform::default(), SceneParent(root)));
            let leaf = scene.spawn((Transform::at(Vec3::Y), SceneParent(child)));
            for (target, mode, speed) in [
                (root, BodyTweenMode2D::Interpolate, 1.),
                (child, BodyTweenMode2D::Extrapolate, 2.),
            ] {
                let body = world.create_body(Default::default(), Default::default())?;
                world.set_velocity(body, Vec2::X * speed, 0.)?;
                world.set_transform_object(body, &mut scene, Some(target))?;
                world.set_body_tween_mode(body, mode)?;
            }
            world.step_scene(&mut scene, 0.1)?;
            for fraction in [0.25, 0.75] {
                world.tween_scene(&mut scene, fraction, 0.05)?;
                assert!((scene.get::<&Transform>(root)?.position.x - fraction * 0.1).abs() < 1e-5);
                assert!((scene.get::<&Transform>(child)?.position.x - 0.3).abs() < 1e-5);
                assert!(
                    scene
                        .get::<&Transform>(leaf)?
                        .position
                        .abs_diff_eq(Vec3::new(0.3, 1., 0.), 1e-5)
                );
            }
            world.step_scene(&mut scene, 0.1)?;
            world.tween_scene(&mut scene, 0.5, 0.05)?;
            assert!((scene.get::<&Transform>(root)?.position.x - 0.15).abs() < 1e-5);
            assert!((scene.get::<&Transform>(child)?.position.x - 0.5).abs() < 1e-5);
            let mut other = World::new();
            let unrelated = other.spawn((Transform::default(),));
            world.tween_scene(&mut other, 1., 0.)?;
            assert_eq!(other.get::<&Transform>(unrelated)?.position, Vec3::ZERO);
        }
        Ok(())
    }

    #[test]
    fn callback_receives_simulation_then_frame_times_and_drops_deleted_targets() -> Result<()> {
        type Log = Arc<Mutex<Vec<(SimulationType2D, usize, f32, f32)>>>;
        struct Observer(Log);
        impl TransformWriteCallback2D for Observer {
            fn on_transform_write(
                &self,
                c: SceneWriteContext2D,
                b: &mut [TransformTween2D],
                _: &mut World,
            ) {
                self.0.lock().unwrap().push((
                    c.simulation_type,
                    b.len(),
                    c.interpolation_time,
                    c.extrapolation_time,
                ));
                b[0].mode = BodyTweenMode2D::Interpolate;
            }
            fn on_transform_tween_write(
                &self,
                c: SceneWriteContext2D,
                b: &[TransformTween2D],
                _: &mut World,
            ) {
                self.0.lock().unwrap().push((
                    c.simulation_type,
                    b.len(),
                    c.interpolation_time,
                    c.extrapolation_time,
                ));
            }
        }
        let mut world = PhysicsWorld2D::new();
        let body = world.create_body(Default::default(), Default::default())?;
        let mut scene = World::new();
        let owner = scene.spawn((Transform::default(),));
        let calls = Log::default();
        world.set_transform_object(body, &mut scene, Some(owner))?;
        world.set_simulation_type(SimulationType2D::FixedUpdate);
        world.set_scene_transform_write_mode(SceneTransformWriteMode2D::Custom);
        world.set_transform_tween_mode(TransformTweenMode2D::Custom);
        world.set_transform_callback(Some(Box::new(Observer(calls.clone()))));
        world.step_scene(&mut scene, 0.1)?;
        world.tween_scene(&mut scene, 0.5, 0.05)?;
        world.set_simulation_type(SimulationType2D::Update);
        world.step_scene(&mut scene, 0.1)?;
        world.tween_scene(&mut scene, 0.75, 0.075)?;
        scene.despawn(owner)?;
        world.step_scene(&mut scene, 0.1)?;
        world.tween_scene(&mut scene, 2., 0.)?;
        assert_eq!(
            *calls.lock().unwrap(),
            vec![
                (SimulationType2D::FixedUpdate, 1, 1., 0.),
                (SimulationType2D::FixedUpdate, 1, 0.5, 0.05),
                (SimulationType2D::Update, 1, 1., 0.)
            ]
        );
        Ok(())
    }
}
