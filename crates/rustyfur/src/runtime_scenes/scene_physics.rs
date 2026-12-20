use super::*;
use crate::physics::PhysicsQuery2D;
use glam::Vec2;

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum ScenePhysicsDomain2D {
    Shared,
    Local(SceneId),
}

impl RuntimeScenes {
    pub fn physics_domain(&self, scene: SceneId) -> Option<ScenePhysicsDomain2D> {
        self.is_loaded(scene)
            .then(|| self.domain_for_member(Some(scene)))
    }

    fn domain_for_member(&self, scene: Option<SceneId>) -> ScenePhysicsDomain2D {
        match scene {
            Some(id) if self.local_physics.read().unwrap().contains(&id) => ScenePhysicsDomain2D::Local(id),
            _ => ScenePhysicsDomain2D::Shared,
        }
    }

    pub fn physics_query(&self, scene: SceneId) -> Option<PhysicsQuery2D> {
        let domain = self.physics_domain(scene)?;
        let local = self.local_physics.clone();
        Some(PhysicsQuery2D::scoped(&self.world, move |world, entity| {
            let member = world.get::<&SceneId>(entity).ok();
            match domain {
                ScenePhysicsDomain2D::Shared => member.is_none_or(|id| !local.read().unwrap().contains(&*id)),
                ScenePhysicsDomain2D::Local(id) => member.is_some_and(|scene| *scene == id),
            }
        }))
    }

    /// Advance the selected domain. Scenes using shared physics advance together.
    pub fn simulate_physics(&mut self, scene: SceneId, dt: f32, gravity: Vec2) -> Result<()> {
        ensure!(
            self.simulate_physics_layers(scene, dt, gravity, u32::MAX),
            "Scene or step is invalid"
        );
        Ok(())
    }

    pub fn physics_events(&self, scene: SceneId) -> Option<&crate::physics::SimulationEvents2D> {
        self.physics_events.get(&self.physics_domain(scene)?)
    }

    pub fn simulate_physics_layers(
        &mut self,
        scene: SceneId,
        dt: f32,
        gravity: Vec2,
        layers: u32,
    ) -> bool {
        let Some(domain) = self.physics_domain(scene) else {
            return false;
        };
        let local = self.local_physics.read().unwrap().clone();
        self.physics_events.entry(domain).or_default().simulate_domain(
            &mut self.world,
            dt,
            gravity,
            layers,
            |world, e| {
                let scene = world.get::<&SceneId>(e).ok();
                match domain {
                    ScenePhysicsDomain2D::Shared => scene.is_none_or(|id| !local.contains(&*id)),
                    ScenePhysicsDomain2D::Local(id) => scene.is_some_and(|s| *s == id),
                }
            },
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        components::{Collider2D, Rigidbody2D, Transform, Velocity},
        physics::PhysicsFilter2D,
    };
    #[test]
    fn local_layer_step_follows_parent_and_ignores_shared_wall() -> Result<()> {
        use crate::{components::SceneParent, physics::CollisionSettings2D};
        let root = tempfile::tempdir()?;
        Scene { objects: vec![] }.save(root.path().join("level.ron"))?;
        let catalog = SceneCatalog::new(root.path(), ["level.ron"])?;
        let mut scenes = RuntimeScenes::default();
        let mut assets = Assets::default();
        let shared = catalog.load_named("level", SceneLoadMode::Additive, &mut scenes, &mut assets)?;
        let shape = Collider2D { half_extents: Vec2::splat(0.5) };
        let pose = |x| Transform::at(glam::vec3(x, 0., 0.));
        scenes.spawn((pose(1.05), shape))?;
        let local = catalog.load(0, SceneLoadParameters {
            mode: SceneLoadMode::Additive, local_physics_2d: true,
        }, &mut scenes, &mut assets)?;
        scenes.set_active(local)?;
        let actor = scenes.spawn((pose(0.), Rigidbody2D::default(), Velocity(Vec2::X)))?;
        let child = scenes.spawn((pose(0.), SceneParent(actor), shape,
            CollisionSettings2D { layer: 5, ..Default::default() }))?;
        scenes.spawn((pose(1.35), shape))?;
        assert!(scenes.simulate_physics_layers(local, 0.2, Vec2::ZERO, 1));
        scenes.simulate_physics(shared, 0.2, Vec2::ZERO)?;
        for e in [actor, child] {
            assert_eq!(scenes.world().get::<&Transform>(e)?.position.x, 0.2);
        }
        assert!(scenes.simulate_physics_layers(local, 0.2, Vec2::ZERO, 33));
        for e in [actor, child] {
            assert!((scenes.world().get::<&Transform>(e)?.position.x - 0.35).abs() < 0.003);
        }
        Ok(())
    }

    #[test]
    fn local_loads_isolate_queries_and_steps_and_follow_root_transfers() -> Result<()> {
        let root = tempfile::tempdir()?;
        Scene { objects: vec![] }.save(root.path().join("level.ron"))?;
        let catalog = SceneCatalog::new(root.path(), ["level.ron"])?;
        let mut scenes = RuntimeScenes::default();
        let mut assets = Assets::default();
        let shared =
            catalog.load_named("level", SceneLoadMode::Additive, &mut scenes, &mut assets)?;
        let mut shared_snapshot = scenes.physics_query(shared).unwrap();
        let params = SceneLoadParameters {
            mode: SceneLoadMode::Additive,
            local_physics_2d: true,
        };
        let local = catalog
            .start_load_named("level", params)?
            .finish(&mut scenes, &mut assets)?;
        let second = catalog.load(0, params, &mut scenes, &mut assets)?;
        let make = || {
            (
                Transform::default(),
                Rigidbody2D::default(),
                Velocity(Vec2::X),
                Collider2D {
                    half_extents: Vec2::splat(0.25),
                },
            )
        };
        let shared_body = scenes.spawn(make())?;
        scenes.set_active(local)?;
        let local_body = scenes.spawn(make())?;
        scenes.set_active(second)?;
        let second_body = scenes.spawn(make())?;
        let filter = PhysicsFilter2D::default();
        shared_snapshot.sync_transforms(scenes.world());
        assert_eq!(shared_snapshot.overlap_point(Vec2::ZERO,filter),[shared_body]);
        shared_snapshot.process_tilemap_changes(scenes.world(),local_body);
        assert_eq!(shared_snapshot.overlap_point(Vec2::ZERO,filter),[shared_body]);
        for (domain, actor) in [
            (shared, shared_body),
            (local, local_body),
            (second, second_body),
        ] {
            assert_eq!(
                scenes
                    .physics_query(domain)
                    .unwrap()
                    .overlap_point(Vec2::ZERO, filter),
                [actor]
            );
        }
        scenes.simulate_physics(local, 0.5, Vec2::ZERO)?;
        let x = |scenes: &RuntimeScenes, entity| {
            scenes.world().get::<&Transform>(entity).unwrap().position.x
        };
        assert_eq!(x(&scenes, local_body), 0.5);
        assert_eq!(x(&scenes, shared_body), 0.);
        assert_eq!(x(&scenes, second_body), 0.);
        scenes.move_root(local_body, shared)?;
        shared_snapshot.sync_transforms(scenes.world());
        assert_eq!(shared_snapshot.overlap_point(Vec2::X * 0.5,filter), [local_body]);
        assert!(scenes
            .physics_query(local)
            .unwrap()
            .overlap_point(Vec2::X * 0.5, filter)
            .is_empty());
        scenes.unload(local)?;
        assert!(scenes.physics_domain(local).is_none());
        assert_eq!(scenes.scene_of(local_body), Some(shared));
        scenes.simulate_physics(shared, 0.1, Vec2::ZERO)?;
        assert_eq!(x(&scenes, second_body), 0.);
        Ok(())
    }
}
