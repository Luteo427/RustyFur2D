use super::*;
use crate::components::{
    CapsuleCollider2D, CapsuleDirection2D, CircleCollider2D, Collider2D, Rigidbody2D, Transform,
};
use anyhow::Context;
use std::any::{Any, TypeId};

#[derive(Default)]
pub(crate) struct AdditionalComponents(pub(crate) Vec<Box<dyn Any + Send + Sync>>);

pub(crate) struct RemovedComponentSlot;

#[derive(Clone, Default)]
pub(crate) struct ComponentRevisions(
    HashMap<(String, Option<usize>), crate::object_reference::JsonObjectRef>,
);

pub(crate) fn record_removals(world: &mut World, owner: Entity, removed: &[hecs::TypeInfo]) {
    if !world.entity(owner).is_ok_and(|e| e.has::<ComponentRevisions>()) {
        world.insert_one(owner, ComponentRevisions::default()).expect("Live component owner");
    }
    let mut revisions = world.get::<&mut ComponentRevisions>(owner).unwrap();
    for info in removed {
        revisions.0.insert((info.type_name().into(), None), crate::object_reference::JsonObjectRef::allocate());
    }
}

impl ComponentRevisions {
    pub(crate) fn current(
        &self,
        name: &str,
        slot: Option<usize>,
    ) -> crate::object_reference::JsonObjectRef {
        self.0
            .get(&(name.to_owned(), slot))
            .copied()
            .unwrap_or_default()
    }
}

/// Identifies a component on a particular generational ECS entity.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ComponentHandle2D {
    pub entity: Entity,
    pub component_type: TypeId,
    pub(crate) slot: Option<usize>,
}
impl ComponentHandle2D {
    pub fn get<'a, T: Component>(self, world: &'a World) -> Option<hecs::Ref<'a, T>> {
        if self.component_type != TypeId::of::<T>() {
            return None;
        }
        let Some(slot) = self.slot else {
            return world.get::<&T>(self.entity).ok();
        };
        let items = world.get::<&AdditionalComponents>(self.entity).ok()?;
        items.0.get(slot)?.downcast_ref::<T>()?;
        Some(hecs::Ref::map(items, |components| {
            components.0[slot].downcast_ref::<T>().unwrap()
        }))
    }
    pub fn read_in_scene<T: Component, R>(
        self,
        scene: &crate::runtime_scenes::RuntimeScenes,
        read: impl FnOnce(&T) -> R,
    ) -> Option<R> {
        if let Some(value) = self.get::<T>(scene.world()) {
            return Some(read(&value));
        }
        scene.with_suspended(self.entity, |world, entity| {
            Self { entity, ..self }.get::<T>(world).map(|v| read(&v))
        })?
    }
    pub fn write_in_scene<T: Component, R>(
        self,
        scene: &mut crate::runtime_scenes::RuntimeScenes,
        write: impl FnOnce(&mut T) -> R,
    ) -> Option<R> {
        scene.with_component_store(self.entity, self.component_type, |world, entity| {
            Self { entity, ..self }
                .get_mut::<T>(world)
                .map(|mut v| write(&mut v))
        })?
    }
    /// Remove the selected component, preserving indices of other instances of the same type.
    pub fn remove_in_scene<T: Component>(
        self,
        scene: &mut crate::runtime_scenes::RuntimeScenes,
    ) -> bool {
        if self.component_type != TypeId::of::<T>() {
            return false;
        }
        let removed = scene
            .with_component_store(self.entity, self.component_type, |world, entity| {
                if let Some(index) = self.slot {
                    let Ok(mut extra) = world.get::<&mut AdditionalComponents>(entity) else {
                        return false;
                    };
                    let Some(slot) = extra.0.get_mut(index) else {
                        return false;
                    };
                    if !slot.is::<T>() {
                        return false;
                    }
                    *slot = Box::new(RemovedComponentSlot);
                    true
                } else {
                    world.remove_one::<T>(entity).is_ok()
                }
            })
            .unwrap_or(false);
        if removed {
            let world = scene.world_mut();
            if !world
                .entity(self.entity)
                .expect("Component owner exists")
                .has::<ComponentRevisions>()
            {
                world
                    .insert_one(self.entity, ComponentRevisions::default())
                    .expect("Component owner exists");
            }
            world
                .get::<&mut ComponentRevisions>(self.entity)
                .expect("Component revisions")
                .0
                .insert(
                    (std::any::type_name::<T>().into(), self.slot),
                    crate::object_reference::JsonObjectRef::allocate(),
                );
        }
        removed
    }
    pub fn get_mut<T: Component>(self, world: &World) -> Option<hecs::RefMut<'_, T>> {
        if self.component_type != TypeId::of::<T>() {
            return None;
        }
        let Some(slot) = self.slot else {
            return world.get::<&mut T>(self.entity).ok();
        };
        let items = world.get::<&mut AdditionalComponents>(self.entity).ok()?;
        items.0.get(slot)?.downcast_ref::<T>()?;
        Some(hecs::RefMut::map(items, |components| {
            components.0[slot].downcast_mut::<T>().unwrap()
        }))
    }
}
type Add = Box<dyn Fn(&mut World, Entity) -> Result<()> + Send + Sync>;
struct Entry {
    kind: TypeId,
    add: Add,
    additional: Option<Box<dyn Fn() -> Box<dyn Any + Send + Sync> + Send + Sync>>,
    read: fn(&World, Entity, &mut dyn FnMut(&dyn Any)) -> bool,
}
/// A runtime type descriptor carrying the default constructor that a bare
/// TypeId cannot provide. Existing component registrations take precedence.
#[derive(Clone, Copy)]
pub struct ComponentType2D {
    kind: TypeId,
    install: fn(&mut ComponentRegistry2D) -> Result<()>,
}

impl ComponentType2D {
    pub fn of<T: Component + Default>() -> Self {
        Self {
            kind: TypeId::of::<T>(),
            install: |registry| {
                registry.register_repeatable(std::any::type_name::<T>(), T::default)
            },
        }
    }

    pub fn type_id(self) -> TypeId {
        self.kind
    }

    fn resolve(self, registry: &mut ComponentRegistry2D) -> Result<TypeId> {
        if !registry.entries.values().any(|entry| entry.kind == self.kind) {
            (self.install)(registry)?;
        }
        Ok(self.kind)
    }
}

pub struct ComponentRegistry2D {
    entries: HashMap<String, Entry>,
    families: HashMap<String, Vec<TypeId>>,
}
#[derive(Clone, Copy, Debug)]
pub enum ComponentSearch2D {
    Object,
    Children,
    Parents,
}
impl Default for ComponentRegistry2D {
    fn default() -> Self {
        let mut registry = Self {
            entries: Default::default(),
            families: Default::default(),
        };
        registry.register("Transform", Transform::default).unwrap();
        registry
            .register(
                "Animation",
                crate::animation::legacy::LegacyAnimation2D::default,
            )
            .unwrap();
        registry
            .register_with::<Rigidbody2D>("Rigidbody2D", |world, entity| {
                let body = Rigidbody2D::default();
                if !world.entity(entity)?.has::<crate::components::Velocity>() {
                    world.insert_one(entity, crate::components::Velocity(body.initial_velocity))?;
                }
                if !world.entity(entity)?.has::<crate::physics::BodySleep2D>() {
                    world.insert_one(entity, crate::physics::BodySleep2D::default())?;
                }
                world.insert_one(entity, body)?;
                Ok(())
            })
            .unwrap();
        registry
            .register("BoxCollider2D", || Collider2D {
                half_extents: glam::Vec2::splat(0.5),
            })
            .unwrap();
        registry
            .register("CircleCollider2D", || CircleCollider2D {
                radius: 0.5,
                offset: glam::Vec2::ZERO,
            })
            .unwrap();
        registry
            .register("CapsuleCollider2D", || CapsuleCollider2D {
                radius: 0.25,
                half_segment: 0.25,
                direction: CapsuleDirection2D::Vertical,
                offset: glam::Vec2::ZERO,
            })
            .unwrap();
        registry
            .register("PolygonCollider2D", || {
                crate::components::PolygonCollider2D {
                    extra_paths: Vec::new(),
                    no_paths: false,
                    points: vec![
                        glam::Vec2::new(-0.5, -0.5),
                        glam::Vec2::new(0.5, -0.5),
                        glam::Vec2::new(0.5, 0.5),
                        glam::Vec2::new(-0.5, 0.5),
                    ],
                }
            })
            .unwrap();
        registry
            .register("EdgeCollider2D", || crate::components::EdgeCollider2D {
                radius: 0.,
                points: vec![glam::Vec2::new(-0.5, 0.), glam::Vec2::new(0.5, 0.)],
            })
            .unwrap();
        registry
            .register_family(
                "Collider2D",
                &[
                    "BoxCollider2D",
                    "CircleCollider2D",
                    "CapsuleCollider2D",
                    "PolygonCollider2D",
                    "EdgeCollider2D",
                ],
            )
            .unwrap();
        registry
            .register("SpriteRenderer", || {
                crate::components::Sprite::solid(glam::Vec2::ONE, [1.; 4])
            })
            .unwrap();
        registry
            .register_with::<crate::animation::Animator2D>("Animator", |world, e| {
                let controller = crate::animation::Animator2D::from_clip(
                    crate::components::Animation::new(vec![[0., 0., 1., 1.]], 1.)?,
                );
                let player = crate::animation::AnimationPlayer2D::new(&controller)?;
                world.insert(e, (controller, player))?;
                Ok(())
            })
            .unwrap();
        registry
            .register("Grid", crate::tiles::Grid2D::default)
            .unwrap();
        registry
            .register_with::<crate::tiles::Tilemap2D>("Tilemap", |world, e| {
                if !world.entity(e)?.has::<crate::tiles::Grid2D>() {
                    world.insert_one(e, crate::tiles::Grid2D::default())?;
                }
                world.insert_one(e, crate::tiles::Tilemap2D::default())?;
                Ok(())
            })
            .unwrap();
        registry
            .register_with::<crate::audio::AudioSource2D>("AudioSource", |world, e| {
                let source = crate::audio::AudioSource2D::default();
                let playback = crate::audio::AudioPlayback2D::new(source.play_on_awake);
                world.insert(e, (source, playback))?;
                Ok(())
            })
            .unwrap();
        registry
            .register("AudioListener", crate::audio::AudioListener2D::default)
            .unwrap();
        registry
            .register(
                "SpriteMask",
                crate::object_components::SpriteMask2D::default,
            )
            .unwrap();
        registry
            .register("LineRenderer", crate::object_components::Line2D::default)
            .unwrap();
        // Use the scene loader's factories so companion runtime state is installed as well.
        macro_rules! scene_components {
            ($($kind:ident => $ty:ty),+ $(,)?) => {$(
                registry.register_with::<$ty>(stringify!($kind), |world, entity| {
                    crate::object_components::ObjectComponent::$kind(Default::default()).spawn(world, entity);
                    Ok(())
                }).unwrap();
            )+};
        }
        scene_components!(
            SortingGroup => crate::object_components::SortGroup2D,
            TrailRenderer => crate::object_components::Trail2D,
            ParticleSystemRenderer => crate::particles::ParticleRenderer2D,
            ParticleSystemForceField => crate::particles::ParticleForceField2D,
            SpriteShapeRenderer => crate::spline::SpriteShapeStyle2D,
            VideoPlayer => crate::video::VideoPlayer2D,
        );
        registry.register_with::<crate::particles::ParticleSystem2D>("ParticleSystem", |world, entity| {
            use crate::object_components::ObjectComponent;
            ObjectComponent::ParticleSystem(Default::default()).spawn(world,entity);
            if !world.entity(entity)?.has::<crate::particles::ParticleRenderer2D>() {
                ObjectComponent::ParticleSystemRenderer(Default::default()).spawn(world,entity);
            }
            Ok(())
        }).unwrap();
        fn add_filter<T: Component + Default>(world:&mut World, entity:Entity)->Result<()> {
            let owner=world.entity(entity)?;
            ensure!(owner.has::<crate::audio::AudioSource2D>() || owner.has::<crate::audio::AudioListener2D>(),
                "Audio filter requires an AudioSource or AudioListener");
            world.insert_one(entity,T::default())?;
            Ok(())
        }
        use crate::object_components::{AudioHighPass2D,AudioLowPass2D,AudioDistortion2D,AudioEcho2D,AudioChorus2D,AudioReverb2D};
        registry.register_with::<AudioHighPass2D>("AudioHighPassFilter",add_filter::<AudioHighPass2D>).unwrap();
        registry.register_with::<AudioLowPass2D>("AudioLowPassFilter",add_filter::<AudioLowPass2D>).unwrap();
        registry.register_with::<AudioDistortion2D>("AudioDistortionFilter",add_filter::<AudioDistortion2D>).unwrap();
        registry.register_with::<AudioEcho2D>("AudioEchoFilter",add_filter::<AudioEcho2D>).unwrap();
        registry.register_with::<AudioChorus2D>("AudioChorusFilter",add_filter::<AudioChorus2D>).unwrap();
        registry.register_with::<AudioReverb2D>("AudioReverbFilter",add_filter::<AudioReverb2D>).unwrap();
        registry.register_with::<crate::sprite_library::SpriteResolver2D>("SpriteResolver", |world,entity| {
            world.insert(entity, (crate::sprite_library::SpriteResolver2D::default(),crate::sprite_library::SpriteLibraryBinding::default()))?;
            Ok(())
        }).unwrap();
        registry
            .register(
                "SpriteLibrary",
                crate::sprite_library::SpriteLibrary2D::default,
            )
            .unwrap();
        registry
            .register_family(
                "Renderer",
                &["SpriteRenderer", "LineRenderer", "SpriteMask", "TrailRenderer", "ParticleSystemRenderer", "SpriteShapeRenderer"],
            )
            .unwrap();
        registry
            .register_family(
                "Behaviour",
                &[
                    "Collider2D",
                    "Animation",
                    "Animator",
                    "AudioSource",
                    "AudioListener",
                    "Grid",
                    "Tilemap",
                    "SpriteLibrary",
                    "SpriteResolver",
                    "SortingGroup",
                    "ParticleSystemForceField",
                    "VideoPlayer",
                    "AudioHighPassFilter",
                    "AudioLowPassFilter",
                    "AudioDistortionFilter",
                    "AudioEchoFilter",
                    "AudioChorusFilter",
                    "AudioReverbFilter",
                ],
            )
            .unwrap();
        registry
    }
}
impl ComponentRegistry2D {
    pub fn register<T: Component>(
        &mut self,
        name: &str,
        create: impl Fn() -> T + Send + Sync + 'static,
    ) -> Result<()> {
        self.register_with::<T>(name, move |w, e| {
            w.insert_one(e, create())?;
            Ok(())
        })
    }

    /// Repeated components share an owner. The first is also available to ordinary ECS queries.
    pub fn register_repeatable<T: Component>(
        &mut self,
        name: &str,
        create: impl Fn() -> T + Send + Sync + 'static,
    ) -> Result<()> {
        let create = std::sync::Arc::new(create);
        let first = create.clone();
        self.register(name, move || first())?;
        self.entries.get_mut(name).unwrap().additional = Some(Box::new(move || Box::new(create())));
        Ok(())
    }
    pub fn add_default<T: Component + Default>(
        &mut self,
        world: &mut World,
        owner: Entity,
    ) -> Result<ComponentHandle2D> {
        self.add_component(world, owner, ComponentType2D::of::<T>())
    }

    pub fn add_component(
        &mut self,
        world: &mut World,
        owner: Entity,
        component: ComponentType2D,
    ) -> Result<ComponentHandle2D> {
        world.entity(owner)?;
        let kind = component.resolve(self)?;
        self.add_by_type(world, owner, kind)
    }

    pub fn add_component_in_scene(
        &mut self,
        scene: &mut crate::runtime_scenes::RuntimeScenes,
        owner: Entity,
        component: ComponentType2D,
    ) -> Result<ComponentHandle2D> {
        scene.world().entity(owner)?;
        let kind = component.resolve(self)?;
        self.add_by_type_in_scene(scene, owner, kind)
    }

    pub fn add_typed<T: Component>(
        &self,
        world: &mut World,
        owner: Entity,
    ) -> Result<ComponentHandle2D> {
        self.add_by_type(world, owner, TypeId::of::<T>())
    }
    pub fn add_by_type(
        &self,
        world: &mut World,
        owner: Entity,
        kind: TypeId,
    ) -> Result<ComponentHandle2D> {
        let name = self
            .entries
            .iter()
            .find(|(_, entry)| entry.kind == kind)
            .context("Unregistered component type")?
            .0;
        self.add(world, owner, name)
    }
    pub fn add_by_type_in_scene(
        &self,
        scene: &mut crate::runtime_scenes::RuntimeScenes,
        owner: Entity,
        kind: TypeId,
    ) -> Result<ComponentHandle2D> {
        let name = self
            .entries
            .iter()
            .find(|(_, entry)| entry.kind == kind)
            .context("Unregistered component type")?
            .0;
        self.add_in_scene(scene, owner, name)
    }
    pub fn register_family(&mut self, name: &str, members: &[&str]) -> Result<()> {
        ensure!(
            !name.trim().is_empty()
                && !members.is_empty()
                && name != "Component"
                && !self.entries.contains_key(name)
                && !self.families.contains_key(name),
            "Empty or duplicate component family"
        );
        let mut types = Vec::new();
        for member in members {
            let group = self
                .types(member)
                .context("Unknown component family member")?;
            for kind in group {
                if !types.contains(kind) {
                    types.push(*kind);
                }
            }
        }
        self.families.insert(name.to_owned(), types);
        Ok(())
    }
    pub(crate) fn types(&self, name: &str) -> Option<&[TypeId]> {
        self.entries
            .get(name)
            .map(|e| std::slice::from_ref(&e.kind))
            .or_else(|| self.families.get(name).map(Vec::as_slice))
    }

    fn register_with<T: Component>(
        &mut self,
        name: &str,
        insert: impl Fn(&mut World, Entity) -> Result<()> + Send + Sync + 'static,
    ) -> Result<()> {
        ensure!(
            !name.trim().is_empty()
                && name != "Component"
                && !self.entries.contains_key(name)
                && !self.families.contains_key(name)
                && self.entries.values().all(|v| v.kind != TypeId::of::<T>()),
            "Empty or duplicate component name or type"
        );
        self.families
            .entry("Component".to_owned())
            .or_default()
            .push(TypeId::of::<T>());
        self.entries.insert(
            name.to_owned(),
            Entry {
                kind: TypeId::of::<T>(),
                additional: None,
                add: Box::new(move |w, e| {
                    if !w.entity(e)?.has::<T>() {
                        insert(w, e)?;
                    }
                    Ok(())
                }),
                read: |w, e, visit| {
                    if let Ok(value) = w.get::<&T>(e) {
                        visit(&*value);
                        true
                    } else {
                        false
                    }
                },
            },
        );
        Ok(())
    }
    pub fn add(&self, world: &mut World, entity: Entity, name: &str) -> Result<ComponentHandle2D> {
        let entry = self
            .entries
            .get(name)
            .ok_or_else(|| anyhow::anyhow!("Unknown component {name}"))?;
        let mut slot = None;
        if let Some(create) = &entry.additional {
            if Self::lookup_type(world, entity, entry.kind).is_some() {
                if !world.entity(entity)?.has::<AdditionalComponents>() {
                    world.insert_one(entity, AdditionalComponents::default())?;
                }
                let mut items = world.get::<&mut AdditionalComponents>(entity)?;
                slot = Some(items.0.len());
                items.0.push(create());
            }
        }
        if slot.is_none() {
            (entry.add)(world, entity)?;
        }
        Ok(ComponentHandle2D {
            entity,
            component_type: entry.kind,
            slot,
        })
    }
    pub fn visit(
        &self,
        world: &World,
        entity: Entity,
        name: &str,
        mut visitor: impl FnMut(&dyn Any),
    ) -> bool {
        let Some(first) = self.lookup(world, entity, name) else {
            return false;
        };
        if let Some(slot) = first.slot {
            let Ok(values) = world.get::<&AdditionalComponents>(entity) else {
                return false;
            };
            visitor(&*values.0[slot]);
            return true;
        }
        if let Some(entry) = self.entries.values().find(|e| e.kind == first.component_type) {
            return (entry.read)(world, entity, &mut visitor);
        }
        let Ok(row) = world.entity(entity) else { return false };
        row.component_info().iter().find(|info| info.id() == first.component_type)
            .is_some_and(|info| info.visit(row, &mut visitor))
    }

    /// Registered Unity aliases take priority. For a Rust component accept the
    /// exact path or a short name if unambiguous on this particular object.
    fn rust_type(world: &World, entity: Entity, name: &str) -> Option<TypeId> {
        let row = world.entity(entity).ok()?;
        let mut found = None;
        let mut ambiguous = false;
        for info in row.component_info() {
            let full = info.type_name();
            if full.starts_with("<unknown>") { continue; }
            if full == name { return Some(info.id()); }
            let head = full.split('<').next().unwrap();
            let start = head.rfind("::").map_or(0, |i| i + 2);
            if &full[start..] == name {
                ambiguous |= found.replace(info.id()).is_some();
            }
        }
        if ambiguous { None } else { found }
    }

    pub fn lookup(&self, world: &World, entity: Entity, name: &str) -> Option<ComponentHandle2D> {
        if let Some(types) = self.types(name) {
            return types.iter().find_map(|&kind| Self::lookup_type(world, entity, kind));
        }
        Self::lookup_type(world, entity, Self::rust_type(world, entity, name)?)
    }

    fn find_unregistered(
        world: &World, scene: Option<&crate::runtime_scenes::RuntimeScenes>,
        entity: Entity, name: &str, scope: ComponentSearch2D, include_inactive: bool,
        out: &mut Vec<ComponentHandle2D>,
    ) {
        let nodes = match scope {
            ComponentSearch2D::Object => vec![entity],
            ComponentSearch2D::Children => descendants_matching(world, entity, include_inactive, |_| true),
            ComponentSearch2D::Parents => ancestors_matching(world, entity, include_inactive, |_| true),
        };
        for node in nodes {
            let kind = Self::rust_type(world, node, name).or_else(|| {
                scene?.with_suspended(node, |store, inner| Self::rust_type(store, inner, name))?
            });
            if let Some(kind) = kind {
                if let Some(scene) = scene {
                    Self::append_scene_instances(scene, node, kind, out);
                } else {
                    Self::append_instances(world, node, kind, out);
                }
            }
        }
    }
    pub fn lookup_type(world: &World, entity: Entity, kind: TypeId) -> Option<ComponentHandle2D> {
        if world
            .entity(entity)
            .ok()?
            .component_types()
            .any(|id| id == kind)
        {
            return Some(ComponentHandle2D {
                entity,
                component_type: kind,
                slot: None,
            });
        }
        let items = world.get::<&AdditionalComponents>(entity).ok()?;
        let slot = items.0.iter().position(|v| (**v).type_id() == kind)?;
        Some(ComponentHandle2D {
            entity,
            component_type: kind,
            slot: Some(slot),
        })
    }
    fn append_instances(
        world: &World,
        entity: Entity,
        kind: TypeId,
        out: &mut Vec<ComponentHandle2D>,
    ) {
        if world
            .entity(entity)
            .is_ok_and(|e| e.component_types().any(|t| t == kind))
        {
            out.push(ComponentHandle2D {
                entity,
                component_type: kind,
                slot: None,
            });
        }
        if let Ok(items) = world.get::<&AdditionalComponents>(entity) {
            out.extend(
                items
                    .0
                    .iter()
                    .enumerate()
                    .filter(|(_, v)| (***v).type_id() == kind)
                    .map(|(slot, _)| ComponentHandle2D {
                        entity,
                        component_type: kind,
                        slot: Some(slot),
                    }),
            );
        }
    }
    pub fn find(
        &self,
        world: &World,
        entity: Entity,
        name: &str,
        scope: ComponentSearch2D,
        include_inactive: bool,
    ) -> Vec<ComponentHandle2D> {
        let mut found = Vec::new();
        self.find_into(world, entity, name, scope, include_inactive, &mut found);
        found
    }
    pub fn find_into(
        &self,
        world: &World,
        entity: Entity,
        name: &str,
        scope: ComponentSearch2D,
        include_inactive: bool,
        found: &mut Vec<ComponentHandle2D>,
    ) {
        found.clear();
        if let Some(types) = self.types(name) {
            Self::find_matching(world, entity, types, scope, include_inactive, found);
        } else {
            Self::find_unregistered(world, None, entity, name, scope, include_inactive, found);
        }
    }
    pub fn find_type(
        world: &World,
        entity: Entity,
        kind: TypeId,
        scope: ComponentSearch2D,
        include_inactive: bool,
    ) -> Vec<ComponentHandle2D> {
        let mut out = Vec::new();
        Self::find_type_into(world, entity, kind, scope, include_inactive, &mut out);
        out
    }
    pub fn find_type_into(
        world: &World,
        entity: Entity,
        kind: TypeId,
        scope: ComponentSearch2D,
        include_inactive: bool,
        out: &mut Vec<ComponentHandle2D>,
    ) {
        out.clear();
        Self::find_matching(world, entity, &[kind], scope, include_inactive, out);
    }
    fn find_matching(
        world: &World,
        entity: Entity,
        kinds: &[TypeId],
        scope: ComponentSearch2D,
        include_inactive: bool,
        out: &mut Vec<ComponentHandle2D>,
    ) {
        let has = |e| {
            kinds
                .iter()
                .any(|&kind| Self::lookup_type(world, e, kind).is_some())
        };
        let nodes = match scope {
            ComponentSearch2D::Object => {
                for &kind in kinds {
                    Self::append_instances(world, entity, kind, out);
                }
                return;
            }
            ComponentSearch2D::Children => {
                descendants_matching(world, entity, include_inactive, has)
            }
            ComponentSearch2D::Parents => ancestors_matching(world, entity, include_inactive, has),
        };
        for node in nodes {
            for &kind in kinds {
                Self::append_instances(world, node, kind, out);
            }
        }
    }
    /// Includes authored and dynamically added components on inactive objects when requested.
    pub fn find_in_scene_into(
        &self,
        scene: &crate::runtime_scenes::RuntimeScenes,
        entity: Entity,
        name: &str,
        scope: ComponentSearch2D,
        include_inactive: bool,
        out: &mut Vec<ComponentHandle2D>,
    ) {
        out.clear();
        let Some(kinds) = self.types(name) else {
            Self::find_unregistered(scene.world(), Some(scene), entity, name, scope, include_inactive, out);
            return;
        };
        Self::find_in_scene_types(scene, entity, kinds, scope, include_inactive, out);
    }
    pub fn find_in_scene_by_type(
        scene: &crate::runtime_scenes::RuntimeScenes,
        entity: Entity,
        kind: TypeId,
        scope: ComponentSearch2D,
        include_inactive: bool,
        out: &mut Vec<ComponentHandle2D>,
    ) {
        out.clear();
        Self::find_in_scene_types(scene, entity, &[kind], scope, include_inactive, out);
    }
    fn find_in_scene_types(
        scene: &crate::runtime_scenes::RuntimeScenes,
        entity: Entity,
        kinds: &[TypeId],
        scope: ComponentSearch2D,
        include_inactive: bool,
        out: &mut Vec<ComponentHandle2D>,
    ) {
        let world = scene.world();
        let nodes = match scope {
            ComponentSearch2D::Object => vec![entity],
            ComponentSearch2D::Children => {
                descendants_matching(world, entity, include_inactive, |_| true)
            }
            ComponentSearch2D::Parents => {
                ancestors_matching(world, entity, include_inactive, |_| true)
            }
        };
        for node in nodes {
            for &kind in kinds {
                Self::append_scene_instances(scene, node, kind, out);
            }
        }
    }
    pub(crate) fn append_scene_instances(
        scene: &crate::runtime_scenes::RuntimeScenes,
        node: Entity,
        kind: TypeId,
        out: &mut Vec<ComponentHandle2D>,
    ) {
        Self::append_instances(scene.world(), node, kind, out);
        scene.with_suspended(node, |stored, inner| {
            let first = out.len();
            Self::append_instances(stored, inner, kind, out);
            for h in &mut out[first..] {
                h.entity = node;
            }
        });
    }
    pub fn find_scene_objects(
        scene: &crate::runtime_scenes::RuntimeScenes,
        kind: TypeId,
        include_inactive: bool,
        sort: bool,
    ) -> Vec<ComponentHandle2D> {
        let mut out = Vec::new();
        for e in scene
            .world()
            .iter()
            .filter(|e| scene.searchable(e.entity(), include_inactive))
        {
            Self::append_scene_instances(scene, e.entity(), kind, &mut out);
        }
        if sort {
            out.sort_unstable_by_key(|h| (h.entity, h.slot));
        }
        out
    }
    pub fn component_in_scene<T: Component>(
        scene: &crate::runtime_scenes::RuntimeScenes,
        owner: Entity,
        scope: ComponentSearch2D,
        include_inactive: bool,
    ) -> Option<ComponentHandle2D> {
        let mut found = Vec::new();
        Self::find_in_scene_by_type(
            scene,
            owner,
            TypeId::of::<T>(),
            scope,
            include_inactive,
            &mut found,
        );
        found.first().copied()
    }
    pub fn add_in_scene(
        &self,
        scene: &mut crate::runtime_scenes::RuntimeScenes,
        owner: Entity,
        name: &str,
    ) -> Result<ComponentHandle2D> {
        let kind = self
            .entries
            .get(name)
            .context("Unknown component type")?
            .kind;
        let mut handle = scene
            .with_component_store(owner, kind, |world, inner| self.add(world, inner, name))
            .context("Unknown object")??;
        handle.entity = owner;
        Ok(handle)
    }
    pub fn find_objects(
        world: &World,
        kind: TypeId,
        include_inactive: bool,
        sort: bool,
    ) -> Vec<ComponentHandle2D> {
        let mut out = Vec::new();
        for e in world
            .iter()
            .filter(|e| include_inactive || !e.has::<InactiveSceneObject>())
        {
            Self::append_instances(world, e.entity(), kind, &mut out);
        }
        if sort {
            out.sort_unstable_by_key(|h| (h.entity, h.slot));
        }
        out
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn component_descriptors_install_default_scripts_and_preserve_registrations() -> Result<()> {
        #[derive(Default)]
        struct Counter(i32);
        let mut registry = ComponentRegistry2D::default();
        let mut world = World::new();
        let owner = world.spawn((Transform::default(),));
        let descriptor = ComponentType2D::of::<Counter>();
        let first = registry.add_default::<Counter>(&mut world, owner)?;
        first.get_mut::<Counter>(&world).unwrap().0 = 7;
        let second = registry.add_component(&mut world, owner, descriptor)?;
        assert_ne!(first, second);
        assert_eq!(first.get::<Counter>(&world).unwrap().0, 7);
        assert_eq!(second.get::<Counter>(&world).unwrap().0, 0);
        assert_eq!(second.component_type, descriptor.type_id());
        registry.add_default::<crate::particles::ParticleSystem2D>(&mut world, owner)?;
        assert!(world.entity(owner)?.has::<crate::particles::ParticleRenderer2D>());
        registry.register("CustomNumber", || 42_i16)?;
        let number = registry.add_default::<i16>(&mut world, owner)?;
        assert_eq!(*number.get::<i16>(&world).unwrap(), 42);
        assert_eq!(number, registry.add_default::<i16>(&mut world, owner)?);
        let mut scene = crate::runtime_scenes::RuntimeScenes::default();
        scene.create("A");
        let actor = scene.spawn(())?;
        scene.set_object_active(actor, false)?;
        let mut fresh = ComponentRegistry2D::default();
        let h = fresh.add_component_in_scene(&mut scene, actor, descriptor)?;
        assert_eq!(h.write_in_scene(&mut scene, |v: &mut Counter| v.0 = 9), Some(()));
        scene.set_object_active(actor, true)?;
        assert_eq!(h.get::<Counter>(scene.world()).unwrap().0, 9);
        Ok(())
    }

    #[test]
    fn external_components_are_discoverable_without_registration() -> Result<()> {
        struct Player(u16);
        mod other { pub struct Player; }
        let registry = ComponentRegistry2D::default();
        let mut scenes = crate::runtime_scenes::RuntimeScenes::default();
        scenes.create("Search");
        let root = scenes.spawn(())?;
        let child = scenes.spawn((SceneParent(root), Player(31)))?;
        let world = scenes.world();
        let handle = registry.lookup(world, child, "Player").unwrap();
        assert_eq!(handle.get::<Player>(world).unwrap().0, 31);
        assert_eq!(registry.lookup(world, child, std::any::type_name::<Player>()), Some(handle));
        assert!(registry.lookup(world, child, "player").is_none());
        let mut value = 0;
        assert!(registry.visit(world, child, "Player", |v| value = v.downcast_ref::<Player>().unwrap().0));
        assert_eq!(value, 31);
        assert_eq!(registry.find(world, root, "Player", ComponentSearch2D::Children, false), vec![handle]);
        scenes.set_object_active(child, false)?;
        let mut found = vec![];
        registry.find_in_scene_into(&scenes, root, "Player", ComponentSearch2D::Children, true, &mut found);
        assert_eq!(found, vec![handle]);
        scenes.set_object_active(child, true)?;
        scenes.world_mut().insert_one(child, other::Player)?;
        assert!(registry.lookup(scenes.world(), child, "Player").is_none());
        assert_eq!(registry.lookup(scenes.world(), child, std::any::type_name::<Player>()), Some(handle));
        Ok(())
    }

    #[test]
    fn short_component_names_and_base_types_match_native_lookup() -> Result<()> {
        let mut world = World::new();
        let owner = world.spawn((Transform::default(),));
        let registry = ComponentRegistry2D::default();
        let h = registry.add_by_type(&mut world, owner, TypeId::of::<Collider2D>())?;
        assert_eq!(registry.lookup(&world, owner, "BoxCollider2D"), Some(h));
        assert_eq!(registry.lookup(&world, owner, "Collider2D"), Some(h));
        assert_eq!(
            registry
                .lookup(&world, owner, "Component")
                .unwrap()
                .component_type,
            TypeId::of::<Transform>()
        );
        assert!(registry
            .lookup(&world, owner, "UnityEngine.BoxCollider2D")
            .is_none());
        assert!(registry.lookup(&world, owner, "boxcollider2d").is_none());
        assert!(registry.add(&mut world,owner,"AudioHighPassFilter").is_err());
        registry.add(&mut world, owner, "AudioSource")?;
        assert!(world.entity(owner)?.has::<crate::audio::AudioPlayback2D>());
        registry.add(&mut world,owner,"AudioHighPassFilter")?;
        registry.add(&mut world,owner,"ParticleSystem")?;
        assert!(registry.lookup(&world,owner,"ParticleSystemRenderer").is_some());
        assert!(world.entity(owner)?.has::<crate::particles::ParticleState2D>());
        Ok(())
    }
    #[test]
    fn repeatable_scripts_on_suspended_objects_stay_queryable_and_wake_with_edits() -> Result<()> {
        let mut scene = crate::runtime_scenes::RuntimeScenes::default();
        scene.create("A");
        let p = scene.spawn(())?;
        let c = scene.spawn((SceneParent(p),))?;
        let mut registry = ComponentRegistry2D::default();
        registry.register_repeatable("Score", || 3_i16)?;
        let first = registry.add_in_scene(&mut scene, c, "Score")?;
        scene.set_object_active(c, false)?;
        let second = registry.add_in_scene(&mut scene, c, "Score")?;
        assert_eq!(
            second.write_in_scene(&mut scene, |s: &mut i16| *s = 17),
            Some(())
        );
        let mut results = vec![];
        registry.find_in_scene_into(
            &scene,
            p,
            "Score",
            ComponentSearch2D::Children,
            true,
            &mut results,
        );
        assert_eq!(results, [first, second]);
        registry.find_in_scene_into(
            &scene,
            p,
            "Score",
            ComponentSearch2D::Children,
            false,
            &mut results,
        );
        assert!(results.is_empty());
        assert_eq!(
            ComponentRegistry2D::component_in_scene::<i16>(
                &scene,
                p,
                ComponentSearch2D::Children,
                true
            ),
            Some(first)
        );
        assert_eq!(
            ComponentRegistry2D::find_scene_objects(&scene, TypeId::of::<i16>(), true, true),
            [first, second]
        );
        assert_eq!(second.read_in_scene(&scene, |n: &i16| *n), Some(17));
        scene.set_object_active(c, true)?;
        assert_eq!(*second.get::<i16>(scene.world()).unwrap(), 17);
        Ok(())
    }
    #[test]
    fn repeatable_components_remain_distinct_in_owner_and_hierarchy_queries() -> Result<()> {
        let mut r = ComponentRegistry2D::default();
        r.register_repeatable("Score", || 0i16)?;
        let mut w = World::new();
        let root = w.spawn(());
        let child = w.spawn((SceneParent(root),));
        let base = r.add_typed::<i16>(&mut w, root)?;
        let first = r.add(&mut w, child, "Score")?;
        let second = r.add(&mut w, child, "Score")?;
        *second.get_mut::<i16>(&w).unwrap() = 42;
        assert_eq!(*first.get::<i16>(&w).unwrap(), 0);
        assert_eq!(*second.get::<i16>(&w).unwrap(), 42);
        let mut out = vec![base; 12];
        ComponentRegistry2D::find_type_into(
            &w,
            child,
            TypeId::of::<i16>(),
            ComponentSearch2D::Parents,
            false,
            &mut out,
        );
        assert_eq!(out, [first, second, base]);
        assert_eq!(
            r.find(&w, root, "Score", ComponentSearch2D::Children, false),
            [base, first, second]
        );
        r.add(&mut w, child, "CircleCollider2D")?;
        r.add(&mut w, root, "EdgeCollider2D")?;
        r.find_into(
            &w,
            root,
            "Collider2D",
            ComponentSearch2D::Children,
            false,
            &mut out,
        );
        assert_eq!(
            out.iter().map(|h| h.entity).collect::<Vec<_>>(),
            [root, child]
        );
        assert!(out[0]
            .get::<crate::components::EdgeCollider2D>(&w)
            .is_some());
        w.despawn(child)?;
        assert!(second.get::<i16>(&w).is_none());
        Ok(())
    }
    #[test]
    fn named_types_traverse_ancestors_and_reject_stale_handles() -> Result<()> {
        let mut registry = ComponentRegistry2D::default();
        registry.register("Health", || 100u32)?;
        let mut world = World::new();
        let root = world.spawn(());
        let child = world.spawn((SceneParent(root),));
        let off = world.spawn((SceneParent(root), InactiveSceneObject));
        for e in [root, child, off] {
            registry.add(&mut world, e, "Health")?;
        }
        *world.get::<&mut u32>(child)? = 19;
        let key = registry.add(&mut world, child, "Health")?;
        assert_eq!(*key.get::<u32>(&world).unwrap(), 19);
        assert!(registry.visit(&world, child, "Health", |x| assert_eq!(
            x.downcast_ref::<u32>(),
            Some(&19)
        )));
        assert_eq!(
            registry
                .find(&world, root, "Health", ComponentSearch2D::Children, false)
                .len(),
            2
        );
        assert_eq!(
            registry.find(&world, child, "Health", ComponentSearch2D::Parents, false)[1].entity,
            root
        );
        assert_eq!(
            ComponentRegistry2D::find_objects(&world, TypeId::of::<u32>(), true, false).len(),
            3
        );
        world.despawn(child)?;
        assert!(key.get::<u32>(&world).is_none());
        Ok(())
    }
}
