use super::*;
use glam::Vec3;

pub(super) struct BranchPoses {
    original: Transform,
    previous_parent: Option<Transform>,
    nodes: Vec<(bool, Option<Transform>)>,
}

impl BranchPoses {
    pub(super) fn read(scenes: &RuntimeScenes, source: Entity, nodes: &[Entity]) -> Self {
        let pose = |e| scenes.with_component(e, |t: &Transform| *t);
        Self {
            original: pose(source).unwrap_or_default(),
            previous_parent: scenes
                .world
                .get::<&SceneParent>(source)
                .ok()
                .and_then(|p| pose(p.0)),
            nodes: nodes.iter().map(|&e| (e == source, pose(e))).collect(),
        }
    }

    pub(super) fn prepare(
        &self,
        parent: Option<Transform>,
        world_space: bool,
        position: Option<Vec3>,
        angle: Option<f32>,
    ) -> Result<Vec<Option<Transform>>> {
        let original = self.original;
        let mut local = original;
        let preserve_scale = world_space && position.is_none() && angle.is_none();
        if let Some(old) = self.previous_parent.filter(|_| !preserve_scale) {
            if !world_space {
                local.position = old.matrix().inverse().transform_point3(original.position);
                local.rotation = old.rotation.inverse() * original.rotation;
            }
            local.scale /= old.scale;
        }
        let target = instantiate::instance_pose(
            local,
            parent,
            world_space,
            preserve_scale,
            position,
            angle,
        )?;
        ensure!(target.matrix().is_finite(), "Invalid clone transform");
        let delta = target.matrix() * original.matrix().inverse();
        let rotation = target.rotation * original.rotation.inverse();
        self.nodes
            .iter()
            .map(|&(root, pose)| {
                let Some(mut t) = pose else { return Ok(None) };
                if root {
                    return Ok(Some(target));
                }
                t.position = delta.transform_point3(t.position);
                t.rotation = (rotation * t.rotation).normalize();
                t.scale *= target.scale / original.scale;
                ensure!(t.matrix().is_finite(), "Invalid descendant transform");
                Ok(Some(t))
            })
            .collect()
    }
}

type PreparedBranches = Vec<Vec<Option<Transform>>>;

/// Transforms are captured on request. Gameplay components and internal
/// references are copied on the simulation thread at integration time.
pub struct PendingObjectInstances2D {
    worker: Option<std::thread::JoinHandle<Result<PreparedBranches>>>,
    source: Entity,
    nodes: Vec<Entity>,
    parents: Vec<Option<Entity>>,
    args: Instantiate2D,
    cancellation: InstanceCancellation2D,
}

impl RuntimeScenes {
    pub fn instantiate_objects_async(
        &self,
        source: Entity,
        count: usize,
        positions: &[Vec3],
        angles: &[f32],
        mut args: Instantiate2D,
        cancellation: InstanceCancellation2D,
    ) -> Result<PendingObjectInstances2D> {
        ensure!(count > 0, "At least one instance is required");
        cancellation.check()?;
        ensure!(
            self.scene_of(source).is_some(),
            "Source object has no scene"
        );
        let (id, parent) = self.instance_target(args)?;
        args.scene = Some(id);
        let nodes = hierarchy::descendants_with::<SceneId>(&self.world, source, true);
        let parents = nodes
            .iter()
            .map(|&e| self.world.get::<&SceneParent>(e).ok().map(|p| p.0))
            .collect();
        let snapshot = BranchPoses::read(self, source, &nodes);
        let positions = positions[..positions.len().min(count)].to_vec();
        let angles = angles[..angles.len().min(count)].to_vec();
        let token = cancellation.clone();
        let worker = std::thread::Builder::new()
            .name("object-instances".into())
            .spawn(move || {
                let mut plans = Vec::new();
                plans.try_reserve_exact(count)?;
                for i in 0..count {
                    token.check()?;
                    let position = positions.get(i % positions.len().max(1)).copied();
                    let angle = angles.get(i % angles.len().max(1)).copied();
                    plans.push(snapshot.prepare(parent, args.world_space, position, angle)?);
                }
                Ok(plans)
            })?;
        Ok(PendingObjectInstances2D {
            worker: Some(worker),
            source,
            nodes,
            parents,
            args,
            cancellation,
        })
    }
}

impl PendingObjectInstances2D {
    pub fn is_ready(&self) -> bool {
        self.worker.as_ref().is_none_or(|w| w.is_finished())
    }
    pub fn cancel(&self) {
        self.cancellation.cancel();
    }

    pub fn finish(
        mut self,
        scenes: &mut RuntimeScenes,
        registry: &SceneCloneRegistry,
    ) -> Result<Vec<Entity>> {
        self.cancellation.check()?;
        let plans = self
            .worker
            .take()
            .unwrap()
            .join()
            .map_err(|_| anyhow::anyhow!("Object instantiation worker stopped"))??;
        let (id, _) = scenes.instance_target(self.args)?;
        ensure!(
            scenes.scene_of(self.source).is_some(),
            "Source object expired"
        );
        ensure!(
            hierarchy::descendants_with::<SceneId>(&scenes.world, self.source, true) == self.nodes
                && self.nodes.iter().zip(&self.parents).all(|(&e, &p)| scenes
                    .world
                    .get::<&SceneParent>(e)
                    .ok()
                    .map(|v| v.0)
                    == p),
            "Source hierarchy changed during instantiation"
        );
        let mut installed = Vec::new();
        let result = (|| {
            let mut roots = Vec::new();
            for poses in plans {
                self.cancellation.check()?;
                roots.push(scenes.install_object_branch(
                    self.source,
                    registry,
                    id,
                    self.args.parent,
                    &self.nodes,
                    &poses,
                    &mut installed,
                )?);
            }
            self.cancellation.check()?;
            Ok(roots)
        })();
        if result.is_err() {
            for e in installed.into_iter().rev() {
                let _ = scenes.world.despawn(e);
            }
        }
        result
    }
}

impl Drop for PendingObjectInstances2D {
    fn drop(&mut self) {
        if self.worker.is_some() {
            self.cancel();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[derive(Clone, Copy)]
    struct Link(Entity);

    #[test]
    fn async_branch_repeats_local_poses_and_remaps_each_inactive_child() -> Result<()> {
        let mut s = RuntimeScenes::default();
        s.create("Source");
        let root = s.spawn((Transform::default(),))?;
        let child = s.spawn((SceneParent(root), Transform::at(Vec3::X)))?;
        s.set_object_active(child, false)?;
        s.world.insert_one(root, Link(child))?;
        let target = s.create("Target");
        s.set_active(target)?;
        let parent = s.spawn((Transform::at(Vec3::Y * 5.),))?;
        let args = Instantiate2D {
            parent: Some(parent),
            scene: Some(target),
            world_space: false,
        };
        let job = s.instantiate_objects_async(
            root,
            3,
            &[Vec3::ZERO, Vec3::X],
            &[std::f32::consts::FRAC_PI_2],
            args,
            Default::default(),
        )?;
        let mut registry = SceneCloneRegistry::default();
        registry.register_with(|v: &Link, map| Link(map[&v.0]));
        let copies = job.finish(&mut s, &registry)?;
        assert_eq!(copies.len(), 3);
        for (i, &copy) in copies.iter().enumerate() {
            assert_eq!(s.scene_of(copy), Some(target));
            let linked = s.world.get::<&Link>(copy)?.0;
            assert_ne!(linked, child);
            assert!(!s.active_self(linked));
            assert_eq!(s.world.get::<&SceneParent>(linked)?.0, copy);
            let p = s
                .with_component(linked, |t: &Transform| t.position)
                .unwrap();
            assert!(p.distance(Vec3::new((i % 2) as f32, 6., 0.)) < 0.00001);
        }
        Ok(())
    }

    #[test]
    fn cancellation_during_integration_and_changed_hierarchy_leave_no_clones() -> Result<()> {
        let mut s = RuntimeScenes::default();
        s.create("Source");
        let root = s.spawn((Transform::default(),))?;
        s.world.insert_one(root, Link(root))?;
        let token = InstanceCancellation2D::default();
        let job =
            s.instantiate_objects_async(root, 3, &[], &[], Default::default(), token.clone())?;
        let mut registry = SceneCloneRegistry::default();
        registry.register_with(move |v: &Link, _| {
            token.cancel();
            *v
        });
        assert!(job.finish(&mut s, &registry).is_err());
        assert_eq!(s.world.len(), 1);
        let job =
            s.instantiate_objects_async(root, 1, &[], &[], Default::default(), Default::default())?;
        s.spawn((SceneParent(root), Transform::default()))?;
        assert!(job.finish(&mut s, &registry).is_err());
        assert_eq!(s.world.len(), 2);
        Ok(())
    }
}
