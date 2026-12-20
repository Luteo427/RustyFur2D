use super::*;
use glam::{Quat, Vec3};

/// Per-target workspace for parallel jobs. Commands are committed to the scene
/// in submission order when the scoped workers finish.
pub struct SceneTransformAccess2D {
    entity: Entity,
    pose: Transform,
    commands: Vec<(Vec3, Option<Quat>, bool)>,
}
fn validate(position: Vec3, rotation: Option<Quat>) -> Result<()> {
    ensure!(
        position.is_finite() && rotation.is_none_or(|q| q.is_normalized()),
        "Invalid transform write"
    );
    Ok(())
}
impl SceneTransformAccess2D {
    pub fn entity(&self) -> Entity {
        self.entity
    }
    pub fn transform(&self) -> Transform {
        self.pose
    }
    pub fn set_transform(
        &mut self,
        position: Vec3,
        rotation: Option<Quat>,
        notify: bool,
    ) -> Result<()> {
        validate(position, rotation)?;
        self.pose.position = position;
        if let Some(q) = rotation {
            self.pose.rotation = q;
        }
        self.commands.push((position, rotation, notify));
        Ok(())
    }
}
impl RuntimeScenes {
    /// Write the world position and optionally rotation, preserving local offsets
    /// throughout the hierarchy. A silent write keeps earlier queued events.
    pub fn set_transform(
        &mut self,
        entity: Entity,
        position: Vec3,
        rotation: Option<Quat>,
        notify: bool,
    ) -> Result<()> {
        validate(position, rotation)?;
        let old = pose(&self.world, entity).context("Missing scene transform")?;
        let rotation = rotation.unwrap_or(old.rotation);
        let moved = position != old.position;
        let turned = rotation != old.rotation && rotation != -old.rotation;
        if !moved && !turned {
            return Ok(());
        }
        let delta = rotation * old.rotation.inverse();
        let mut writes = Vec::new();
        for e in crate::hierarchy::descendants_with::<Transform>(&self.world, entity, true) {
            let previous = pose(&self.world, e).context("Missing child pose")?;
            let mut next = previous;
            if e == entity {
                next.position = position;
                if turned {
                    next.rotation = rotation;
                }
            } else if turned {
                next.position = position + delta * (previous.position - old.position);
                next.rotation = (delta * previous.rotation).normalize();
            } else {
                next.position += position - old.position;
            }
            validate(next.position, Some(next.rotation))?;
            let prior_local = local(&self.world, e, previous);
            writes.push((e, previous, next, prior_local));
        }
        for &(e, _, next, _) in &writes {
            *self.world.get::<&mut Transform>(e)? = next;
        }
        for (e, previous, next, prior_local) in writes {
            let Some(watch) = self.transform_changes.0.get_mut(&e) else {
                continue;
            };
            let relative = local(&self.world, e, next);
            watch.pending |=
                changes(watch.last, previous) | (changes(watch.local, prior_local) << 3);
            if notify {
                watch.pending |= changes(previous, next);
                if e == entity {
                    watch.pending |= changes(previous, next) << 3;
                }
            }
            watch.last = next;
            watch.local = relative;
        }
        Ok(())
    }
    /// Each worker reads the initial world snapshot and its own earlier writes.
    /// Failures in worker code discard all pending writes before scene mutation.
    pub fn run_transform_job(
        &mut self,
        targets: &[Entity],
        job: impl Fn(usize, &mut SceneTransformAccess2D) -> Result<()> + Sync,
    ) -> Result<()> {
        if targets.is_empty() {
            return Ok(());
        }
        let mut jobs = targets
            .iter()
            .map(|&entity| {
                Ok(SceneTransformAccess2D {
                    entity,
                    pose: pose(&self.world, entity).context("Missing transform job target")?,
                    commands: Vec::new(),
                })
            })
            .collect::<Result<Vec<_>>>()?;
        let size = jobs
            .len()
            .div_ceil(std::thread::available_parallelism().map_or(1, usize::from));
        std::thread::scope(|scope| -> Result<()> {
            let mut tasks = Vec::new();
            let job = &job;
            for (chunk, items) in jobs.chunks_mut(size).enumerate() {
                tasks.push(scope.spawn(move || -> Result<()> {
                    for (offset, access) in items.iter_mut().enumerate() {
                        job(chunk * size + offset, access)?;
                    }
                    Ok(())
                }));
            }
            for task in tasks {
                task.join()
                    .map_err(|_| anyhow::anyhow!("Transform job panicked"))??;
            }
            Ok(())
        })?;
        for item in jobs {
            for (p, q, notify) in item.commands {
                self.set_transform(item.entity, p, q, notify)?;
            }
        }
        Ok(())
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn direct_and_job_writes_match_native_parent_and_child_flags() -> Result<()> {
        for parallel in [false, true] {
            let mut s = RuntimeScenes::default();
            s.create("test");
            let root = s.spawn((Transform::default(),))?;
            let child = s.spawn((Transform::at(Vec3::X),))?;
            s.set_object_parent(child, Some(root))?;
            let log = Arc::new(std::sync::Mutex::new(Vec::new()));
            let trace = log.clone();
            let cb: SceneTransformCallback =
                Arc::new(move |event| trace.lock().unwrap().push((event.entity, event.reason)));
            s.register_transform_change(root, &cb)?;
            s.register_transform_change(child, &cb)?;
            let write = |s: &mut RuntimeScenes, p, q, n| {
                if parallel {
                    s.run_transform_job(&[root], |_, a| a.set_transform(p, q, n))
                } else {
                    s.set_transform(root, p, q, n)
                }
            };
            for notify in [false, true] {
                let factor = if notify { 2. } else { 1. };
                let p = Vec3::splat(factor);
                let q = Some(Quat::from_rotation_z(factor * std::f32::consts::FRAC_PI_2));
                write(&mut s, p, None, notify)?;
                s.check_transform_changes();
                write(&mut s, p, q, notify)?;
                s.check_transform_changes();
                write(&mut s, p, q, notify)?;
                assert_eq!(s.check_transform_changes(), 0);
            }
            write(&mut s, Vec3::ZERO, None, true)?;
            write(&mut s, Vec3::ONE, None, false)?;
            assert_eq!(s.check_transform_changes(), 2);
            assert_eq!(
                *log.lock().unwrap(),
                [
                    (root, 9),
                    (child, 1),
                    (root, 18),
                    (child, 3),
                    (root, 9),
                    (child, 1)
                ]
            );
            assert!(
                pose(&s.world, child)
                    .unwrap()
                    .position
                    .abs_diff_eq(Vec3::new(0., 1., 1.), 1e-5)
            );
            assert!(
                s.run_transform_job(&[root, child], |i, a| a.set_transform(
                    if i == 0 { Vec3::ZERO } else { Vec3::NAN },
                    None,
                    true
                ))
                .is_err()
            );
            assert_eq!(pose(&s.world, root).unwrap().position, Vec3::ONE);
        }
        Ok(())
    }
}
