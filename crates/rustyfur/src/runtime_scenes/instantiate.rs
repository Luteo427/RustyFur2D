use super::*;
use crate::{components::Transform, prefab::PrefabAsset};
use glam::Vec3;
use std::sync::{atomic::AtomicBool, Arc};

#[derive(Clone, Copy, Debug, Default)]
pub struct Instantiate2D {
    pub parent: Option<Entity>,
    pub scene: Option<SceneId>,
    /// Supplied positions and angles are expressed in world space.
    pub world_space: bool,
}
#[derive(Clone, Default)]
pub struct InstanceCancellation2D(Arc<AtomicBool>);
impl InstanceCancellation2D {
    pub fn cancel(&self) {
        self.0.store(true, Ordering::Release);
    }
    pub(super) fn check(&self) -> Result<()> {
        ensure!(!self.0.load(Ordering::Acquire), "Instantiation cancelled");
        Ok(())
    }
}
pub struct PendingInstances2D {
    worker: Option<std::thread::JoinHandle<Result<Vec<Scene>>>>,
    scene: SceneId,
    parent: Option<Entity>,
    cancellation: InstanceCancellation2D,
}
impl PendingInstances2D {
    pub fn is_ready(&self) -> bool {
        self.worker.as_ref().is_none_or(|t| t.is_finished())
    }
    pub fn cancel(&self) {
        self.cancellation.cancel();
    }
    pub fn finish(
        mut self,
        scenes: &mut RuntimeScenes,
        assets_root: &Path,
        assets: &mut Assets,
    ) -> Result<Vec<Entity>> {
        let branches = self
            .worker
            .take()
            .unwrap()
            .join()
            .map_err(|_| anyhow::anyhow!("Prefab instantiation worker stopped"))??;
        scenes.install_instances(
            self.scene,
            self.parent,
            branches,
            assets_root,
            assets,
            &self.cancellation,
        )
    }
}
impl Drop for PendingInstances2D {
    fn drop(&mut self) {
        if self.worker.is_some() {
            self.cancel();
        }
    }
}
impl RuntimeScenes {
    pub(super) fn instance_target(&self, args: Instantiate2D) -> Result<(SceneId, Option<Transform>)> {
        let parent_scene = args
            .parent
            .map(|p| self.scene_of(p).context("Parent has no loaded scene"))
            .transpose()?;
        ensure!(
            args.scene.is_none() || parent_scene.is_none() || args.scene == parent_scene,
            "Parent belongs to a different scene"
        );
        let id = parent_scene
            .or(args.scene)
            .or(self.active)
            .context("No active scene")?;
        ensure!(
            id == SceneId::PERSISTENT || self.is_loaded(id),
            "Target scene is not loaded"
        );
        let transform = args
            .parent
            .map(|p| {
                self.world
                    .get::<&Transform>(p)
                    .map(|t| *t)
                    .context("Parent has no transform")
            })
            .transpose()?;
        Ok((id, transform))
    }
    pub fn instantiate_prefab(
        &mut self,
        prefab: &PrefabAsset,
        args: Instantiate2D,
        position: Option<Vec3>,
        angle: Option<f32>,
        root: &Path,
        assets: &mut Assets,
    ) -> Result<Entity> {
        let (id, parent) = self.instance_target(args)?;
        let preserve_scale = position.is_none() && angle.is_none() && args.world_space;
        let pose = instance_pose(
            prefab.root_transform(),
            parent,
            args.world_space,
            preserve_scale,
            position,
            angle,
        )?;
        let branch = prefab.runtime_branch(pose);
        Ok(
            self.install_instances(id, args.parent, [branch], root, assets, &Default::default())?
                [0],
        )
    }
    /// Prepare branches off-thread, then integrate them together on the simulation thread.
    pub fn instantiate_prefabs_async(
        &self,
        prefab: Arc<PrefabAsset>,
        count: usize,
        positions: &[Vec3],
        angles: &[f32],
        args: Instantiate2D,
        cancellation: InstanceCancellation2D,
    ) -> Result<PendingInstances2D> {
        ensure!(
            count > 0,
            "At least one instance is required"
        );
        cancellation.check()?;
        let (scene, parent) = self.instance_target(args)?;
        let positions = positions[..positions.len().min(count)].to_vec();
        let angles = angles[..angles.len().min(count)].to_vec();
        let token = cancellation.clone();
        let worker = std::thread::Builder::new()
            .name("prefab-instances".into())
            .spawn(move || {
                let mut branches = Vec::new();
                branches.try_reserve_exact(count)?;
                for i in 0..count {
                    token.check()?;
                    let position = positions.get(i % positions.len().max(1)).copied();
                    let angle = angles.get(i % angles.len().max(1)).copied();
                    let pose = instance_pose(
                        prefab.root_transform(),
                        parent,
                        args.world_space,
                        false,
                        position,
                        angle,
                    )?;
                    branches.push(prefab.runtime_branch(pose));
                }
                Ok(branches)
            })?;
        Ok(PendingInstances2D {
            worker: Some(worker),
            scene,
            parent: args.parent,
            cancellation,
        })
    }
    fn install_instances(
        &mut self,
        id: SceneId,
        parent: Option<Entity>,
        branches: impl IntoIterator<Item = Scene>,
        root: &Path,
        assets: &mut Assets,
        cancel: &InstanceCancellation2D,
    ) -> Result<Vec<Entity>> {
        ensure!(
            self.is_loaded(id) || id == SceneId::PERSISTENT,
            "Target scene was unloaded"
        );
        ensure!(
            parent.is_none_or(|p| self.scene_of(p) == Some(id)),
            "Parent expired or moved to another scene"
        );
        let mut added = Vec::new();
        let result = (|| -> Result<Vec<Entity>> {
            let mut roots = Vec::new();
            for branch in branches {
                cancel.check()?;
                let nodes = self.spawn_bound(&branch, root, assets)?;
                let entity = nodes[0];
                added.extend_from_slice(&nodes);
                for e in nodes {
                    self.world.insert_one(e, id)?;
                }
                self.world.get::<&mut String>(entity)?.push_str("(Clone)");
                if let Some(p) = parent {
                    self.set_object_parent(entity, Some(p))?;
                }
                roots.push(entity);
            }
            cancel.check()?;
            Ok(roots)
        })();
        if result.is_err() {
            for e in added {
                let _ = self.world.despawn(e);
            }
        }
        result
    }
}
pub(super) fn instance_pose(
    mut source: Transform,
    parent: Option<Transform>,
    world_space: bool,
    preserve_scale: bool,
    position: Option<Vec3>,
    angle: Option<f32>,
) -> Result<Transform> {
    ensure!(
        position.is_none_or(|p| p.is_finite()) && angle.is_none_or(f32::is_finite),
        "Non-finite prefab pose"
    );
    if let Some(p) = position {
        source.position = p;
    }
    if let Some(a) = angle {
        source.rotation = glam::Quat::from_rotation_z(a);
    }
    if let Some(p) = parent {
        if !world_space {
            source.position = p.transform_point_with_depth(source.position);
            source.rotation = (p.rotation * source.rotation).normalize();
        }
        if !preserve_scale {
            source.scale *= p.scale;
        }
    }
    Ok(source)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn async_prefabs_repeat_poses_keep_scene_membership_and_cancel_without_spawns() -> Result<()> {
        let scene: Scene = ron::from_str(
            r#"(objects:[(name:"Original", transform:(position:(3.,4.,0.),rotation:(0.,0.,0.,1.),scale:(2.,3.,1.)),sprite:(size:(1.,1.),uv:(0.,0.,1.,1.),tint:(1.,1.,1.,1.),flip_x:false),collider:None)])"#,
        )?;
        let prefab = Arc::new(PrefabAsset::capture(&scene, 0)?);
        let mut s = RuntimeScenes::default();
        let id = s.create("Town");
        let parent = s.spawn((Transform {
            position: Vec3::new(10., 20., 0.),
            scale: Vec3::new(2., 2., 1.),
            ..Default::default()
        },))?;
        let args = Instantiate2D {
            parent: Some(parent),
            ..Default::default()
        };
        let temp = tempfile::tempdir()?;
        let mut assets = Assets::default();
        let ps = [Vec3::new(1., 2., 0.), Vec3::new(4., 5., 0.)];
        let op =
            s.instantiate_prefabs_async(prefab.clone(), 5, &ps, &[0.], args, Default::default())?;
        let roots = op.finish(&mut s, temp.path(), &mut assets)?;
        for (i, e) in roots.into_iter().enumerate() {
            let t = s.world.get::<&Transform>(e)?;
            assert_eq!(
                t.position,
                [Vec3::new(12., 24., 0.), Vec3::new(18., 30., 0.)][i % 2]
            );
            assert_eq!(t.scale, Vec3::new(4., 6., 1.));
            assert_eq!(s.scene_of(e), Some(id));
        }
        let count = s.world.len();
        let token = InstanceCancellation2D::default();
        let pending = s.instantiate_prefabs_async(prefab, 3, &[], &[], args, token.clone())?;
        token.cancel();
        assert!(pending.finish(&mut s, temp.path(), &mut assets).is_err());
        assert_eq!(s.world.len(), count);
        Ok(())
    }
}
