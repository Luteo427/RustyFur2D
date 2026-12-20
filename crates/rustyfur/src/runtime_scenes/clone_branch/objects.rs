use super::*;
use crate::{
    assets::{
        TextureAsset,
        runtime_sprite::{RuntimeSprite2D, ScriptableObject2D},
    },
    hierarchy::component_lookup::{ComponentHandle2D, ComponentRegistry2D, ComponentSearch2D},
};
use glam::Vec3;
use std::sync::Arc;

pub(super) fn register_runtime_types(r: &mut SceneCloneRegistry) {
    use crate::{logic2d::*, native_audio_events::*, network::*};
    r.register::<ReplicateTransform2D>();
    r.register::<ReplicateAnimator2D>();
    r.register::<ReplicateBody2D>();
    r.register_with(|_: &LocalTransport2D, _| LocalTransport2D);
    r.register_with(|_: &crate::camera_rig::CameraImpulseState, _| Default::default());
    r.register_with(|_: &ScriptStarted, _| Default::default());
    r.register_with(|_: &StateMachineRuntime, _| Default::default());
    r.register_with(|v: &ObjectVariables2D, _| ObjectVariables2D(v.0.clone()));
    r.register_with(|v: &SharedVariables2D, _| SharedVariables2D(v.0.clone()));
    r.register_with(|v: &GlobalParameter2D, _| GlobalParameter2D(v.0.clone()));
    r.register_with(|v: &LocalParameter2D, _| LocalParameter2D(v.0.clone()));
    r.register_with(|_: &crate::video::VideoPlayback2D, _| {
        crate::video::VideoPlayback2D::new(false)
    });
    r.register_with(|v: &crate::motion::MotionRules, _| {
        use crate::motion::MotionRule;
        crate::motion::MotionRules(
            v.0.iter()
                .map(|rule| match rule {
                    MotionRule::ManagedJoint(_, kind, joint, _) => {
                        MotionRule::Joint(*kind, joint.clone())
                    }
                    rule => rule.clone(),
                })
                .collect(),
        )
    });
}

impl RuntimeScenes {
    /// Clone the entire owning branch and return the corresponding component.
    /// Slots are stable even if an earlier instance has already been removed.
    pub fn instantiate_component(
        &mut self,
        source: ComponentHandle2D,
        registry: &SceneCloneRegistry,
        args: Instantiate2D,
        position: Option<Vec3>,
        angle: Option<f32>,
    ) -> Result<ComponentHandle2D> {
        let mut matches = Vec::new();
        ComponentRegistry2D::find_in_scene_by_type(
            self,
            source.entity,
            source.component_type,
            ComponentSearch2D::Object,
            true,
            &mut matches,
        );
        ensure!(matches.contains(&source), "Source component expired");
        ensure!(
            registry.copies.contains_key(&source.component_type),
            "Missing component copier"
        );
        let entity = self.instantiate_object(source.entity, registry, args, position, angle)?;
        Ok(ComponentHandle2D { entity, ..source })
    }

    /// The position and rotation overloads use world coordinates. For the
    /// parent-only form world_space chooses local vs world pose preservation.
    pub fn instantiate(
        &mut self,
        source: &FoundObject2D,
        registry: &SceneCloneRegistry,
        mut args: Instantiate2D,
        pose: Option<(Vec3, f32)>,
    ) -> Result<FoundObject2D> {
        let (position, angle) = pose.unzip();
        if pose.is_some() {
            args.world_space = true;
        }
        Ok(match source {
            FoundObject2D::Entity(e) => {
                FoundObject2D::Entity(self.instantiate_object(*e, registry, args, position, angle)?)
            }
            FoundObject2D::Component(h) => FoundObject2D::Component(
                self.instantiate_component(*h, registry, args, position, angle)?,
            ),
            FoundObject2D::Asset(asset) => {
                let payload = asset.payload().context("Source asset expired")?;
                let kind = payload.as_ref().type_id();
                let copy = if let Some(sprite) = payload.downcast_ref::<RuntimeSprite2D>() {
                    ScriptableObject2D::new(sprite.instantiate())
                } else {
                    ensure!(
                        pose.is_none() || kind == TypeId::of::<TextureAsset>(),
                        "Cannot place a scriptable object at a spatial pose"
                    );
                    let copier = registry
                        .values
                        .get(&kind)
                        .context("No registered asset copier")?;
                    ScriptableObject2D::from_shared(Arc::from(copier(
                        payload.as_ref(),
                        &HashMap::new(),
                    )?))
                };
                copy.set_name(format!("{}(Clone)", asset.name()));
                self.register_runtime_object(&copy, Default::default())?;
                FoundObject2D::Asset(copy)
            }
        })
    }

    /// Statically typed Rust values carry their own Clone implementation.
    pub fn instantiate_asset<T: Component + Clone>(
        &mut self,
        source: &ScriptableObject2D,
    ) -> Result<ScriptableObject2D> {
        let value = source.get::<T>().context("Wrong type or expired asset")?;
        let copy =
            if let Some(sprite) = (value.as_ref() as &Payload).downcast_ref::<RuntimeSprite2D>() {
                self.create_runtime_object(sprite.instantiate())
            } else {
                self.create_runtime_object(value.as_ref().clone())
            };
        copy.set_name(format!("{}(Clone)", source.name()));
        Ok(copy)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn built_in_component_spawns_have_default_copiers() -> Result<()> {
        let mut scenes = RuntimeScenes::default();
        scenes.create("Registry");
        let registry = SceneCloneRegistry::default();
        for kind in crate::object_components::ObjectComponentKind::ALL {
            let source = scenes.spawn((Transform::default(),))?;
            kind.create().spawn(scenes.world_mut(), source);
            let copy = scenes
                .instantiate_object(source, &registry, Default::default(), None, None)
                .with_context(|| format!("Missing copier for {kind:?}"))?;
            for component in scenes.world.entity(source)?.component_types() {
                assert!(
                    scenes
                        .world
                        .entity(copy)?
                        .component_types()
                        .any(|t| t == component),
                    "{kind:?}"
                );
            }
        }
        Ok(())
    }

    #[test]
    fn component_copies_preserve_source_slot_and_native_parent_pose() -> Result<()> {
        #[derive(Clone)]
        struct Size(f32);
        let mut scenes = RuntimeScenes::default();
        let town = scenes.create("Town");
        let other = scenes.create("Other");
        let pose = |x, y, s| Transform {
            position: Vec3::new(x, y, 0.),
            scale: Vec3::new(s, s, 1.),
            ..Default::default()
        };
        let parent = scenes.spawn((pose(10., 4., 2.),))?;
        let child = scenes.spawn((SceneParent(parent), pose(12., 8., 2.), String::from("Root")))?;
        let target = scenes.spawn((pose(-2., 1., 4.),))?;
        let mut types = ComponentRegistry2D::default();
        types.register_repeatable("Size", || Size(1.))?;
        types.add_in_scene(&mut scenes, child, "Size")?;
        let source = types.add_in_scene(&mut scenes, child, "Size")?;
        source.write_in_scene(&mut scenes, |v: &mut Size| v.0 = 3.);
        let mut registry = SceneCloneRegistry::default();
        registry.register::<Size>();
        for (parent, world_space, given, expected) in [
            (None, false, None, pose(1., 2., 1.)),
            (Some(target), false, None, pose(2., 9., 4.)),
            (Some(target), true, None, pose(12., 8., 2.)),
            (
                Some(target),
                false,
                Some((Vec3::new(6., 7., 0.), 0.)),
                pose(6., 7., 4.),
            ),
        ] {
            let args = Instantiate2D {
                parent,
                world_space,
                scene: Some(town),
            };
            let FoundObject2D::Component(copy) =
                scenes.instantiate(&FoundObject2D::Component(source), &registry, args, given)?
            else {
                unreachable!()
            };
            assert_eq!(copy.read_in_scene(&scenes, |v: &Size| v.0), Some(3.));
            assert_ne!(copy.entity, child);
            assert_eq!(
                scenes.world.get::<&String>(copy.entity)?.as_str(),
                "Root(Clone)"
            );
            let actual = *scenes.world.get::<&Transform>(copy.entity)?;
            assert_eq!(actual.position, expected.position);
            assert_eq!(actual.scale, expected.scale);
            assert_eq!(scenes.world.get::<&Size>(copy.entity)?.0, 1.);
        }
        scenes.set_object_active(child, false)?;
        let copy = scenes.instantiate_component(
            source,
            &registry,
            Instantiate2D {
                scene: Some(other),
                ..Default::default()
            },
            None,
            None,
        )?;
        assert_eq!(scenes.scene_of(copy.entity), Some(other));
        assert!(!scenes.active_self(copy.entity));
        assert_eq!(copy.read_in_scene(&scenes, |v: &Size| v.0), Some(3.));
        assert!(source.remove_in_scene::<Size>(&mut scenes));
        let n = scenes.world.len();
        assert!(
            scenes
                .instantiate_component(source, &registry, Default::default(), None, None)
                .is_err()
        );
        assert_eq!(scenes.world.len(), n);
        Ok(())
    }

    #[test]
    fn assets_are_independent_and_only_scriptable_data_rejects_pose() -> Result<()> {
        #[derive(Clone)]
        struct Data(Vec<u8>);
        let mut scenes = RuntimeScenes::default();
        let mut registry = SceneCloneRegistry::default();
        registry.register::<Data>();
        scenes.create("Town");
        let parent = scenes.spawn((Transform::default(),))?;
        let texture = Arc::new(TextureAsset {
            width: 4,
            height: 4,
            rgba: vec![255; 64],
        });
        let sprite = RuntimeSprite2D::create(
            texture.clone(),
            crate::assets::runtime_sprite::SpriteCreate2D::new(
                [0, 0, 4, 4],
                glam::Vec2::splat(0.5),
            ),
        )?;
        let data = scenes.create_runtime_object(Data(vec![1]));
        sprite.add_scriptable_object(&data)?;
        let sprite = scenes.create_runtime_object(sprite);
        let tex = ScriptableObject2D::from_shared(texture);
        for (source, name) in [(&data, "Data"), (&tex, "runtime"), (&sprite, "generated")] {
            source.set_name(name);
            for (parent, pose) in [
                (None, None),
                (Some(parent), None),
                (None, Some((Vec3::X, 0.))),
            ] {
                let result = scenes.instantiate(
                    &FoundObject2D::Asset(source.clone()),
                    &registry,
                    Instantiate2D {
                        parent,
                        ..Default::default()
                    },
                    pose,
                );
                if source == &data && pose.is_some() {
                    assert!(result.is_err());
                    continue;
                }
                let FoundObject2D::Asset(copy) = result? else {
                    unreachable!()
                };
                assert_ne!(copy.identity(), source.identity());
                assert_eq!(copy.name(), format!("{name}(Clone)"));
                if source == &sprite {
                    assert!(
                        copy.get::<RuntimeSprite2D>()
                            .unwrap()
                            .remove_scriptable_object_at(0)
                    );
                    assert_eq!(
                        source
                            .get::<RuntimeSprite2D>()
                            .unwrap()
                            .get_scriptable_objects_count(),
                        1
                    );
                }
            }
        }
        let cloned = scenes.instantiate_asset::<Data>(&data)?;
        data.destroy();
        assert_eq!(cloned.get::<Data>().unwrap().0, vec![1]);
        Ok(())
    }
}
