use super::*;
use crate::{
    components::{Tag, Transform},
    motion::InactiveSceneObject,
};
use hecs::Component;

pub(super) struct InactiveSelf;
pub(super) struct Suspended {
    components: World,
    entity: Entity,
}
fn move_field<T: Component>(
    from: &mut World,
    source: Entity,
    to: &mut World,
    dest: Entity,
) -> Result<()> {
    if let Ok(value) = from.remove_one::<T>(source) {
        to.insert_one(dest, value)?;
    }
    Ok(())
}
pub(crate) fn suspend(world: &mut World, e: Entity) -> Result<()> {
    let mut components = World::new();
    let source = components.spawn(world.take(e)?);
    world.spawn_at(e, (InactiveSceneObject,));
    move_field::<crate::coroutines::behaviour::BehaviourLifetime>(
        &mut components,
        source,
        world,
        e,
    )?;
    if let Ok(life) = world.get::<&crate::coroutines::behaviour::BehaviourLifetime>(e) {
        life.transition();
    }
    move_field::<crate::scripting::RustScripts>(&mut components, source, world, e)?;
    move_field::<crate::network::RemoteAuthority2D>(&mut components, source, world, e)?;
    move_field::<super::EmbeddedSceneAssets>(&mut components, source, world, e)?;
    move_field::<String>(&mut components, source, world, e)?;
    move_field::<Transform>(&mut components, source, world, e)?;
    move_field::<Tag>(&mut components, source, world, e)?;
    move_field::<SceneParent>(&mut components, source, world, e)?;
    move_field::<crate::hierarchy::component_lookup::ComponentRevisions>(&mut components, source, world, e)?;
    move_field::<SceneId>(&mut components, source, world, e)?;
    move_field::<super::object_reference::ObjectIdentity>(&mut components, source, world, e)?;
    move_field::<InactiveSelf>(&mut components, source, world, e)?;
    move_field::<crate::hierarchy::SiblingOrder>(&mut components, source, world, e)?;
    world.insert_one(
        e,
        Suspended {
            components,
            entity: source,
        },
    )?;
    Ok(())
}
fn wake(world: &mut World, e: Entity) -> Result<()> {
    if let Ok(mut suspended) = world.remove_one::<Suspended>(e) {
        world.insert(e, suspended.components.take(suspended.entity)?)?;
    }
    if let Ok(life) = world.get::<&crate::coroutines::behaviour::BehaviourLifetime>(e) {
        life.transition();
    }
    let _ = world.remove_one::<InactiveSceneObject>(e);
    Ok(())
}

pub(crate) fn with_component<T: Component, R>(
    world: &World,
    e: Entity,
    read: impl FnOnce(&T) -> R,
) -> Option<R> {
    if let Ok(data) = world.get::<&T>(e) {
        return Some(read(&data));
    }
    let stored = world.get::<&Suspended>(e).ok()?;
    let data = stored.components.get::<&T>(stored.entity).ok()?;
    Some(read(&data))
}
pub(crate) fn with_component_mut<T: Component, R>(
    world: &World,
    e: Entity,
    write: impl FnOnce(&mut T) -> R,
) -> Option<R> {
    if let Ok(mut data) = world.get::<&mut T>(e) {
        return Some(write(&mut data));
    }
    let stored = world.get::<&Suspended>(e).ok()?;
    let mut data = stored.components.get::<&mut T>(stored.entity).ok()?;
    Some(write(&mut data))
}
impl RuntimeScenes {
    pub fn active_self(&self, e: Entity) -> bool {
        self.world.entity(e).is_ok_and(|v| !v.has::<InactiveSelf>())
    }
    pub fn active_in_hierarchy(&self, e: Entity) -> bool {
        self.world
            .entity(e)
            .is_ok_and(|v| !v.has::<InactiveSceneObject>())
    }
    /// Activate or suspend gameplay components while retaining entity identity, state and hierarchy.
    pub fn set_object_active(&mut self, e: Entity, active: bool) -> Result<Vec<Entity>> {
        ensure!(self.scene_of(e).is_some(), "Object has no runtime scene");
        if active {
            let _ = self.world.remove_one::<InactiveSelf>(e);
        } else {
            self.world.insert_one(e, InactiveSelf)?;
        }
        self.refresh_activity(e)
    }
    pub fn set_object_active_with_scripts(
        &mut self,
        object: Entity,
        active: bool,
        scripts: &mut crate::scripting::ScriptSystem,
    ) -> Result<Vec<Entity>> {
        let changed = self.set_object_active(object, active)?;
        scripts.hierarchy_activity_changed(&self.world, &changed);
        Ok(changed)
    }
    pub fn set_object_parent(&mut self, e: Entity, parent: Option<Entity>) -> Result<()> {
        self.set_object_parent_with_pose(e, parent, true)?;
        Ok(())
    }
    pub fn set_object_parent_with_pose(
        &mut self,
        e: Entity,
        parent: Option<Entity>,
        keep_world: bool,
    ) -> Result<Vec<Entity>> {
        ensure!(
            self.scene_of(e).is_some() && parent.is_none_or(|p| self.scene_of(p).is_some()),
            "Unknown scene object"
        );
        let old_parent = self.world.get::<&SceneParent>(e).ok().map(|p| p.0);
        crate::hierarchy::set_parent_with_pose(&mut self.world, e, parent, keep_world)?;
        if old_parent != parent {
            self.transform_changes.reparented(&self.world, e);
        }
        self.refresh_activity(e)
    }
    /// Inspect live or suspended gameplay state without enrolling it in simulation queries.
    pub fn with_component<T: Component, R>(
        &self,
        e: Entity,
        read: impl FnOnce(&T) -> R,
    ) -> Option<R> {
        with_component(&self.world, e, read)
    }
    pub fn with_component_mut<T: Component, R>(
        &mut self,
        e: Entity,
        write: impl FnOnce(&mut T) -> R,
    ) -> Option<R> {
        let track = std::any::TypeId::of::<T>() == std::any::TypeId::of::<Transform>()
            && self.transform_changes.watches(e);
        let before = track.then(|| self.with_component::<Transform, _>(e, |t| *t)).flatten();
        let result = with_component_mut(&self.world, e, write);
        if let Some(before) = before {
            self.transform_changes.record_write(&self.world, e, before);
        }
        result
    }
    pub(crate) fn with_suspended<R>(
        &self,
        e: Entity,
        read: impl FnOnce(&World, Entity) -> R,
    ) -> Option<R> {
        let suspended = self.world.get::<&Suspended>(e).ok()?;
        Some(read(&suspended.components, suspended.entity))
    }
    pub(crate) fn with_component_store<R>(
        &mut self,
        e: Entity,
        kind: std::any::TypeId,
        write: impl FnOnce(&mut World, Entity) -> R,
    ) -> Option<R> {
        let live = self.world.entity(e).ok()?;
        if live.component_types().any(|id| id == kind) || !live.has::<Suspended>() {
            return Some(write(&mut self.world, e));
        }
        let mut suspended = self.world.get::<&mut Suspended>(e).ok()?;
        let source = suspended.entity;
        Some(write(&mut suspended.components, source))
    }
    pub(super) fn refresh_activity(&mut self, root: Entity) -> Result<Vec<Entity>> {
        let parent_active = self
            .world
            .get::<&SceneParent>(root)
            .map_or(true, |p| self.active_in_hierarchy(p.0));
        self.refresh_forest(vec![(root, parent_active)])
    }
    pub(super) fn refresh_forest(&mut self, mut stack: Vec<(Entity, bool)>) -> Result<Vec<Entity>> {
        let mut children: HashMap<Entity, Vec<Entity>> = HashMap::new();
        for (e, p) in self.world.query::<&SceneParent>().iter() {
            children.entry(p.0).or_default().push(e);
        }
        let mut changed = Vec::new();
        let mut visited = HashSet::new();
        while let Some((e, parent_active)) = stack.pop() {
            if !visited.insert(e) {
                continue;
            }
            let effective = parent_active && self.active_self(e);
            if effective != self.active_in_hierarchy(e) {
                if effective {
                    wake(&mut self.world, e)?;
                } else {
                    suspend(&mut self.world, e)?;
                }
                changed.push(e);
            }
            if let Some(mut nodes) = children.remove(&e) {
                crate::hierarchy::sort_siblings(&self.world, &mut nodes);
                stack.extend(nodes.into_iter().rev().map(|n| (n, effective)));
            }
        }
        crate::sorting_layers::refresh_memberships(&mut self.world, visited);
        Ok(changed)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn reparent_can_preserve_local_positions_across_scenes() -> Result<()> {
        let mut scenes = RuntimeScenes::default();
        let first = scenes.create("First");
        let old = scenes.spawn((Transform::at(glam::Vec3::X * 4.),))?;
        let child = scenes.spawn((SceneParent(old), Transform::at(glam::Vec3::X * 5.)))?;
        let leaf = scenes.spawn((SceneParent(child), Transform::at(glam::Vec3::X * 6.)))?;
        let other = scenes.create("Other");
        scenes.set_active(other)?;
        let new = scenes.spawn((Transform {
            position: glam::Vec3::Y * 3.,
            scale: glam::Vec3::new(2., 2., 1.),
            ..Default::default()
        },))?;
        scenes.set_object_parent_with_pose(child, Some(new), false)?;
        assert_eq!(
            scenes.world.get::<&Transform>(child)?.position,
            glam::Vec3::new(2., 3., 0.)
        );
        assert_eq!(
            scenes.world.get::<&Transform>(leaf)?.position,
            glam::Vec3::new(4., 3., 0.)
        );
        assert_eq!(scenes.scene_of(leaf), Some(other));
        scenes.unload(first)?;
        assert!(scenes.world.contains(leaf));
        scenes.set_object_parent(child, None)?;
        assert_eq!(
            scenes.world.get::<&Transform>(child)?.position,
            glam::Vec3::new(2., 3., 0.)
        );
        Ok(())
    }
    #[test]
    fn disabled_authored_object_wakes_with_its_original_sprite() -> Result<()> {
        let scene: Scene = ron::from_str(
            r#"(objects:[(kind:Sprite,active:false,name:"Sleeping",transform:(position:(2.,3.,0.),rotation:(0.,0.,0.,1.),scale:(1.,1.,1.)),sprite:(size:(3.,4.),uv:(0.,0.,1.,1.),tint:(1.,1.,1.,1.),flip_x:false),collider:None)])"#,
        )?;
        let tmp = tempfile::tempdir()?;
        let mut set = RuntimeScenes::default();
        let id = set.load_additive("Town", &scene, tmp.path(), &mut Assets::default())?;
        let object = set.roots(id)[0];
        assert!(!set.active_self(object));
        assert_eq!(
            set.with_component(object, |s: &crate::components::Sprite| s.size),
            Some(glam::Vec2::new(3., 4.))
        );
        assert_eq!(set.set_object_active(object, true)?, [object]);
        assert_eq!(
            set.world.get::<&crate::components::Sprite>(object)?.size,
            glam::Vec2::new(3., 4.)
        );
        Ok(())
    }
    #[test]
    fn activation_keeps_mutated_components_child_intent_and_entity_ids() -> Result<()> {
        let mut s = RuntimeScenes::default();
        s.create("Town");
        let p = s.spawn(("parent".to_owned(), 4i32))?;
        let c = s.spawn((SceneParent(p), 2i32))?;
        assert_eq!(s.set_object_active(p, false)?, [p, c]);
        assert!(s.active_self(c) && !s.active_in_hierarchy(c));
        assert_eq!(s.world().query::<&i32>().iter().count(), 0);
        s.with_component_mut(c, |n: &mut i32| *n += 5).unwrap();
        s.set_object_active(c, false)?;
        assert_eq!(s.set_object_active(p, true)?, [p]);
        let g = s.spawn((SceneParent(c), 9i32))?;
        assert!(!s.active_in_hierarchy(g));
        s.set_object_parent(g, Some(p))?;
        assert!(s.active_in_hierarchy(g));
        s.set_object_active(c, true)?;
        assert_eq!(s.with_component(c, |n: &i32| *n), Some(7));
        assert_eq!(s.world().query::<&i32>().iter().count(), 3);
        Ok(())
    }
}
