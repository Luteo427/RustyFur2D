use super::*;
use crate::{components::*, hierarchy};
use hecs::Component;
use std::any::TypeId;
mod batch;
mod objects;
use crate::hierarchy::component_lookup::{AdditionalComponents,RemovedComponentSlot};
type Payload = dyn std::any::Any + Send + Sync;
type ValueCopier = Box<dyn Fn(&Payload, &HashMap<Entity,Entity>) -> Result<Box<Payload>> + Send + Sync>;
pub use batch::PendingObjectInstances2D;

type Copier = Box<
    dyn Fn(&RuntimeScenes, Entity, &HashMap<Entity, Entity>, &mut hecs::EntityBuilder) -> Result<()>
        + Send
        + Sync,
>;
/// Copy gameplay state into new entities; registered references may follow their cloned targets.
pub struct SceneCloneRegistry {
    copies: HashMap<TypeId, Copier>,
    values: HashMap<TypeId, ValueCopier>,
}
impl Default for SceneCloneRegistry {
    fn default() -> Self {
        let mut r = Self {
            copies: HashMap::new(),
            values: HashMap::new(),
        };
        crate::object_components::ObjectComponent::register_clone_types(&mut r);
        objects::register_runtime_types(&mut r);
        macro_rules! copy { ($($t:ty),*) => { $( r.register::<$t>(); )* } }
        copy!(
            String,
            EmbeddedSceneAssets,
            ObjectHideFlags2D,
            crate::assets::TextureAsset,
            crate::object_components::Line2D,
            crate::object_components::Trail2D,
            crate::object_components::PlayableDirector2D,
            crate::object_components::SignalReceiver2D,
            crate::object_components::CustomCollider2D,
            crate::object_components::CompositeCollider2D,
            crate::particles::ParticleSystem2D,
            crate::particles::ParticleRenderer2D,
            crate::particles::ParticleForceField2D,
            Transform,
            Sprite,
            Tag,
            Velocity,
            Rigidbody2D,
            ConstantForce2D,
            TriggerZone2D,
            Collider2D,
            CircleCollider2D,
            CapsuleCollider2D,
            PolygonCollider2D,
            EdgeCollider2D,
            PlatformEffector2D,
            Light2D,
            LightTargets2D,
            crate::object_components::SortGroup2D,
            crate::object_components::SpriteMask2D,
            Animation,
            crate::tiles::Grid2D,
            crate::tiles::InheritedTileGrid,
            crate::spline::Spline2D,
            crate::spline::ShapeEnabled,
            crate::spline::BakedSplineColliders,
            crate::spline::SpriteShapeStyle2D,
            crate::spline::mesh::SpriteShapeMesh2D,
            crate::tiles::Tilemap2D,
            crate::tiles::GridInformation,
            crate::hierarchy::component_lookup::ComponentRevisions,
            crate::object_components::GridInformation2D,
            crate::assets::SpriteTexture,
            crate::assets::runtime_sprite::RuntimeSprite2D,
            crate::assets::runtime_sprite::SpriteSecondaryTextures2D,
            crate::render_components::SpriteNormal,
            crate::render_components::SpriteMaterial2D,
            crate::physics::BodySleep2D,
            crate::physics::BodyMassFrame2D,
            crate::physics::AngularVelocity2D,
            crate::physics::CollisionSettings2D,
            crate::physics::PhysicsMaterial2D,
            crate::animation::Animator2D,
            crate::scripting::RustScripts,
            crate::animation::AnimationPlayer2D,
            crate::animation::legacy::LegacyAnimation2D,
            crate::rig2d::SkinnedSprite2D,
            crate::audio::AudioSource2D,
            crate::audio::AudioListener2D,
            crate::object_components::CompoundCollider2D,
            crate::physics::composite_collider::CompositePaths2D,
            crate::sprite_library::SpriteLibrary2D,
            crate::sprite_library::RuntimeSpriteLibrary2D,
            crate::sprite_library::SpriteResolver2D
        );
        r.register_with(|v:&crate::physics::composite_collider::CompositeSource2D,map| {
            let mut s=v.clone();s.owner=map.get(&s.owner).copied().unwrap_or(s.owner);s
        });
        r.register_with(|v:&crate::rig2d::ExternalSkinBones,map| {
            let remap=|e:Entity|map.get(&e).copied().unwrap_or(e);
            crate::rig2d::ExternalSkinBones {root:v.root.map(remap),bones:v.bones.as_ref().map(|bones|bones.iter().map(|e|e.map(remap)).collect())}
        });
        r.register_with(|_: &crate::audio::AudioPlayback2D, _| {
            crate::audio::AudioPlayback2D::new(false)
        });
        r.register_with(|_: &crate::object_components::TrailHistory2D, _| Default::default());
        r.register_with(|_: &crate::particles::ParticleState2D, _| Default::default());
        r.register::<crate::sprite_library::SpriteLibraryBinding>();
        r.register_with(|v: &crate::object_components::SpriteRenderContext, map| {
            crate::object_components::SpriteRenderContext {
                groups: v.groups.iter().map(|e| *map.get(e).unwrap_or(e)).collect(),
                masks: v.masks.iter().map(|e| *map.get(e).unwrap_or(e)).collect(),
            }
        });
        r
    }
}
impl SceneCloneRegistry {
    pub fn register<T: Component + Clone>(&mut self) {
        self.register_with(|v: &T, _| v.clone());
    }
    pub fn register_with<T: Component>(
        &mut self,
        copy: impl Fn(&T, &HashMap<Entity, Entity>) -> T + Send + Sync + 'static,
    ) {
        let copy = std::sync::Arc::new(copy);
        let value_copy = copy.clone();
        self.values.insert(TypeId::of::<T>(), Box::new(move |value, remap| {
            let value = value.downcast_ref::<T>().context("Unexpected source type")?;
            Ok(Box::new(value_copy(value, remap)))
        }));
        self.copies.insert(
            TypeId::of::<T>(),
            Box::new(move |scene, source, remap, builder| {
                let value = scene
                    .with_component(source, |v: &T| copy(v, remap))
                    .context("Source component expired")?;
                builder.add(value);
                Ok(())
            }),
        );
    }
    fn copy_entity(
        &self,
        scene: &RuntimeScenes,
        source: Entity,
        remap: &HashMap<Entity, Entity>,
    ) -> Result<hecs::EntityBuilder> {
        let mut kinds: Vec<_> = scene.world.entity(source)?.component_types().collect();
        scene.with_suspended(source, |world, e| {
            kinds.extend(world.entity(e).unwrap().component_types())
        });
        let mut builder = hecs::EntityBuilder::new();
        let metadata = [
            TypeId::of::<crate::physics::SolvedContactPatches>(),
            TypeId::of::<SceneId>(),
            TypeId::of::<super::object_reference::ObjectIdentity>(),
            TypeId::of::<crate::coroutines::behaviour::BehaviourLifetime>(),
            TypeId::of::<SceneParent>(),
            TypeId::of::<activity::Suspended>(),
            TypeId::of::<activity::InactiveSelf>(),
            TypeId::of::<crate::motion::InactiveSceneObject>(),
            TypeId::of::<hierarchy::SiblingOrder>(),
        ];
        for kind in kinds {
            if metadata.contains(&kind) {
                continue;
            }
            if kind == TypeId::of::<AdditionalComponents>() {
                let extras = scene.with_component(source, |items: &AdditionalComponents| -> Result<_> {
                    let mut cloned = Vec::<Box<Payload>>::with_capacity(items.0.len());
                    for item in &items.0 {
                        if item.is::<RemovedComponentSlot>() {
                            cloned.push(Box::new(RemovedComponentSlot));
                        } else {
                            let copy = self.values.get(&item.as_ref().type_id())
                                .context("Repeated component has no registered clone implementation")?;
                            cloned.push(copy(item.as_ref(), remap)?);
                        }
                    }
                    Ok(AdditionalComponents(cloned))
                }).context("Repeated components expired")??;
                builder.add(extras);
                continue;
            }
            let copy = self.copies.get(&kind).with_context(|| {
                format!("Component {kind:?} has no registered clone implementation")
            })?;
            copy(scene, source, remap, &mut builder)?;
        }
        Ok(builder)
    }
}
impl RuntimeScenes {
    /// Clone a live hierarchy into a loaded scene. A failed component copy rolls back the branch.
    pub fn instantiate_object(
        &mut self,
        source: Entity,
        registry: &SceneCloneRegistry,
        args: Instantiate2D,
        position: Option<glam::Vec3>,
        angle: Option<f32>,
    ) -> Result<Entity> {
        ensure!(
            self.scene_of(source).is_some(),
            "Source object has no scene"
        );
        let (id, parent_pose) = self.instance_target(args)?;
        let nodes = hierarchy::descendants_with::<SceneId>(&self.world, source, true);
        let poses = batch::BranchPoses::read(self, source, &nodes)
            .prepare(parent_pose, args.world_space, position, angle)?;
        self.install_object_branch(source, registry, id, args.parent, &nodes, &poses, &mut Vec::new())
    }

    fn install_object_branch(
        &mut self,
        source: Entity,
        registry: &SceneCloneRegistry,
        id: SceneId,
        parent: Option<Entity>,
        nodes: &[Entity],
        poses: &[Option<Transform>],
        installed: &mut Vec<Entity>,
    ) -> Result<Entity> {
        let mut remap = HashMap::new();
        for &node in nodes {
            remap.insert(node, self.world.spawn((id,)));
        }
        let result = (|| -> Result<Entity> {
            let mut references = HashMap::new();
            for (&original, &copy) in &remap {
                let old = self.world.get::<&object_reference::ObjectIdentity>(original).ok().map(|id| id.0);
                if let Some(old) = old {
                    references.insert(old, bind_object_identity(&mut self.world, copy)?);
                }
            }
            for (order, &node) in nodes.iter().enumerate() {
                let new = remap[&node];
                let mut b = registry.copy_entity(self, node, &remap)?;
                self.world.insert(new, b.build())?;
                if !references.is_empty() {
                    if let Ok(mut map) = self.world.get::<&mut crate::tiles::Tilemap2D>(new) {
                        map.information.remap_live_objects(&references);
                    }
                    if let Ok(mut info) = self.world.get::<&mut crate::tiles::GridInformation>(new) {
                        info.remap_live_objects(&references);
                    }
                    if let Ok(mut grid) = self.world.get::<&mut crate::object_components::GridInformation2D>(new) {
                        grid.1.remap_live_objects(&references);
                    }
                }
                if let Ok((source, playback)) = self.world.query_one_mut::<(
                    &crate::audio::AudioSource2D,
                    &mut crate::audio::AudioPlayback2D,
                )>(new)
                {
                    *playback = crate::audio::AudioPlayback2D::new(source.play_on_awake);
                }
                if let Ok((config, playback)) = self.world.query_one_mut::<(
                    &crate::video::VideoPlayer2D, &mut crate::video::VideoPlayback2D
                )>(new) {
                    *playback = crate::video::VideoPlayback2D::new(config.autoplay);
                }
                if let Ok(mut network) = self.world.get::<&mut crate::network::NetworkObject2D>(new) {
                    if !network.id.is_empty() {
                        network.id.push_str(&format!("-clone-{}",new.to_bits()));
                    }
                }
                if node != source {
                    self.world.insert_one(new, hierarchy::SiblingOrder(order))?;
                }
                if !self.active_self(node) {
                    self.world.insert_one(new, activity::InactiveSelf)?;
                }
                let parent = if node == source {
                    parent
                } else {
                    self.world
                        .get::<&SceneParent>(node)
                        .ok()
                        .and_then(|p| remap.get(&p.0).copied())
                };
                if let Some(p) = parent {
                    self.world.insert_one(new, SceneParent(p))?;
                }
                if let Some(pose) = poses[order] {
                    *self.world.get::<&mut Transform>(new)? = pose;
                }
            }
            let root = remap[&source];
            if let Ok(mut name) = self.world.get::<&mut String>(root) {
                name.push_str("(Clone)");
            }
            self.refresh_activity(root)?;
            hierarchy::set_as_last_sibling(&mut self.world, root)?;
            installed.extend(remap.values().copied());
            Ok(root)
        })();
        if result.is_err() {
            for e in remap.into_values() {
                let _ = self.world.despawn(e);
            }
        }
        result
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn clone_restores_child_reference_and_rollback_preserves_source() -> Result<()> {
        #[derive(Clone, Copy)]
        struct Link(Entity);
        let mut s = RuntimeScenes::default();
        s.create("Town");
        let root = s.spawn((Transform::default(),))?;
        let child = s.spawn((SceneParent(root), Transform::at(glam::Vec3::X)))?;
        s.world.insert_one(root, Link(child))?;
        s.set_object_active(child, false)?;
        let mut registry = SceneCloneRegistry::default();
        assert!(s
            .instantiate_object(root, &registry, Default::default(), None, None)
            .is_err());
        assert_eq!(s.world.len(), 2);
        registry.register_with(|v: &Link, map| Link(*map.get(&v.0).unwrap_or(&v.0)));
        let copy = s.instantiate_object(
            root,
            &registry,
            Default::default(),
            Some(glam::Vec3::Y),
            None,
        )?;
        let cloned_child = s.world.get::<&Link>(copy)?.0;
        assert_ne!(cloned_child, child);
        assert_eq!(s.world.get::<&SceneParent>(cloned_child)?.0, copy);
        assert!(!s.active_self(cloned_child));
        assert_eq!(
            s.world.get::<&Transform>(cloned_child)?.position,
            glam::Vec3::new(1., 1., 0.)
        );
        Ok(())
    }
}
