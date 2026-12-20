use crate::{
    components::{SceneParent, Tag},
    motion::InactiveSceneObject,
};
use anyhow::{ensure, Result};
use hecs::{Component, Entity, World};
use std::collections::{HashMap, HashSet};
pub mod component_lookup;
pub(crate) mod affine;
pub use affine::{world_matrix,local_transform};
pub mod tags;

pub fn find_by_name(world: &World, name: &str) -> Option<Entity> {
    let absolute = name.starts_with('/');
    let name = name.strip_prefix('/').unwrap_or(name);
    let mut ancestors = name.rsplit('/');
    let leaf = ancestors.next()?;
    if leaf.is_empty() || ancestors.clone().any(str::is_empty) {
        return None;
    }
    world
        .query::<&String>()
        .without::<&InactiveSceneObject>()
        .iter()
        .filter(|(candidate, n)| {
            if n.as_str() != leaf {
                return false;
            }
            let mut cursor = *candidate;
            for part in ancestors.clone() {
                let Ok(parent) = world.get::<&SceneParent>(cursor) else {
                    return false;
                };
                cursor = parent.0;
                if world.get::<&InactiveSceneObject>(cursor).is_ok()
                    || !world
                        .get::<&String>(cursor)
                        .is_ok_and(|s| s.as_str() == part)
                {
                    return false;
                }
            }
            !absolute || world.get::<&SceneParent>(cursor).is_err()
        })
        .map(|(e, _)| e)
        .min()
}
pub fn find_by_tag(world: &World, tag: &str) -> Vec<Entity> {
    let mut entities = Vec::new();
    find_by_tag_into(world, tag, &mut entities);
    entities
}
pub fn find_by_tag_into(world: &World, tag: &str, entities: &mut Vec<Entity>) {
    entities.clear();
    visit_tag(world, tag, |e| entities.push(e));
    entities.sort_unstable();
}
fn visit_tag(world: &World, tag: &str, mut visit: impl FnMut(Entity)) {
    if tag == "Untagged" {
        for (e, (_, value)) in world
            .query::<(&String, Option<&Tag>)>()
            .without::<&InactiveSceneObject>()
            .iter()
        {
            if value.is_none_or(|t| t.0.is_empty() || t.0 == "Untagged") {
                visit(e);
            }
        }
    } else {
        for (e, value) in world
            .query::<&Tag>()
            .without::<&InactiveSceneObject>()
            .iter()
        {
            if value.0 == tag {
                visit(e);
            }
        }
    }
}
pub fn compare_tag(world: &World, entity: Entity, tag: &str) -> bool {
    if let Ok(t) = world.get::<&Tag>(entity) {
        return t.0 == tag || (t.0.is_empty() && tag == "Untagged");
    }
    tag == "Untagged" && world.get::<&String>(entity).is_ok()
}

pub fn first_by_tag(world: &World, tag: &str) -> Option<Entity> {
    let mut first = None;
    visit_tag(world, tag, |e| {
        first = Some(first.map_or(e, |old: Entity| old.min(e)))
    });
    first
}
pub fn children(world: &World, parent: Entity) -> Vec<Entity> {
    let mut out: Vec<_> = world
        .query::<&SceneParent>()
        .iter()
        .filter(|(_, p)| p.0 == parent)
        .map(|(e, _)| e)
        .collect();
    sort_siblings(world, &mut out);
    out
}
#[derive(Clone, Copy)]
pub(crate) struct SiblingOrder(pub(crate) usize);

fn order(world: &World, e: Entity) -> (usize, Entity) {
    (
        world
            .get::<&SiblingOrder>(e)
            .map_or(usize::MAX, |key| key.0),
        e,
    )
}

pub(crate) fn sort_siblings(world: &World, entities: &mut [Entity]) {
    entities.sort_unstable_by_key(|&e| order(world, e));
}

fn siblings(world: &World, entity: Entity) -> Result<Vec<Entity>> {
    ensure!(world.contains(entity), "Unknown entity");
    if let Ok(parent) = world.get::<&SceneParent>(entity) {
        return Ok(children(world, parent.0));
    }
    let id = world
        .get::<&crate::runtime_scenes::SceneId>(entity)
        .ok()
        .map(|s| *s);
    let mut group: Vec<_> = world
        .query::<Option<&crate::runtime_scenes::SceneId>>()
        .without::<&SceneParent>()
        .iter()
        .filter(|(_, scene)| scene.copied() == id)
        .map(|(e, _)| e)
        .collect();
    sort_siblings(world, &mut group);
    Ok(group)
}

pub fn sibling_index(world: &World, entity: Entity) -> Result<usize> {
    siblings(world, entity)?
        .iter()
        .position(|&e| e == entity)
        .ok_or_else(|| anyhow::anyhow!("Missing sibling"))
}

pub fn set_sibling_index(world: &mut World, entity: Entity, index: usize) -> Result<()> {
    let mut group = siblings(world, entity)?;
    group.retain(|&e| e != entity);
    group.insert(index.min(group.len()), entity);
    for (i, e) in group.into_iter().enumerate() {
        world.insert_one(e, SiblingOrder(i))?;
    }
    Ok(())
}

pub fn set_as_first_sibling(world: &mut World, entity: Entity) -> Result<()> {
    set_sibling_index(world, entity, 0)
}
pub fn set_as_last_sibling(world: &mut World, entity: Entity) -> Result<()> {
    set_sibling_index(world, entity, usize::MAX)
}

/// Resolves slash-separated child names relative to the parent, including inactive nodes.
pub fn find_child(world: &World, parent: Entity, path: &str) -> Option<Entity> {
    path.split('/').try_fold(parent, |e, segment| {
        if segment.is_empty() {
            return None;
        }
        children(world, e).into_iter().find(|&child| {
            world
                .get::<&String>(child)
                .is_ok_and(|name| name.as_str() == segment)
        })
    })
}

pub fn child_at(world: &World, parent: Entity, index: usize) -> Option<Entity> {
    children(world, parent).get(index).copied()
}

pub fn detach_children(world: &mut World, parent: Entity) -> Result<()> {
    ensure!(world.contains(parent), "Unknown parent");
    for child in children(world, parent) {
        set_parent(world, child, None)?;
    }
    Ok(())
}

pub fn is_child_of(world: &World, entity: Entity, ancestor: Entity) -> bool {
    if !world.contains(entity) || !world.contains(ancestor) {
        return false;
    }
    let mut next = Some(entity);
    let mut visited = HashSet::new();
    while let Some(e) = next {
        if e == ancestor {
            return true;
        }
        if !visited.insert(e) {
            break;
        }
        next = world.get::<&SceneParent>(e).ok().map(|p| p.0);
    }
    false
}
/// RustyFur stores planar transforms in world space. Reparenting preserves them.
pub fn set_parent(world: &mut World, entity: Entity, parent: Option<Entity>) -> Result<()> {
    set_parent_with_pose(world, entity, parent, true)
}
pub fn set_parent_with_pose(
    world: &mut World,
    entity: Entity,
    parent: Option<Entity>,
    keep_world: bool,
) -> Result<()> {
    use crate::runtime_scenes::SceneId;
    ensure!(world.contains(entity), "Unknown entity");
    let previous = world.get::<&SceneParent>(entity).ok().map(|p| p.0);
    if previous == parent {
        return Ok(());
    }
    let scene_of = |e| world.get::<&SceneId>(e).ok().map(|id| *id);
    let mut move_to = None;
    if let Some(p) = parent {
        ensure!(
            world.contains(p) && !is_child_of(world, p, entity),
            "Missing parent or cyclic hierarchy"
        );
        let from = scene_of(entity);
        let to = scene_of(p);
        ensure!(
            from.is_some() == to.is_some(),
            "Cannot mix managed and unmanaged scene objects"
        );
        if from != to {
            move_to = to;
        }
    }
    let poses = affine::plan(world,entity,parent,keep_world)?;
    if let Some(id) = move_to {
        for e in descendants_with::<SceneId>(world, entity, true) {
            world.insert_one(e, id)?;
        }
    }
    if let Some(p) = parent {
        world.insert_one(entity, SceneParent(p))?;
    } else if previous.is_some() {
        world.remove_one::<SceneParent>(entity)?;
    }
    for (e, state) in poses {
        world.insert(e, (state.pose, state))?;
    }
    set_as_last_sibling(world, entity)?;
    let subtree = descendants_with::<crate::components::Transform>(world,entity,true);
    crate::sorting_layers::refresh_memberships(world,subtree);
    Ok(())
}
pub fn descendants_with<T: Component>(
    world: &World,
    root: Entity,
    include_inactive: bool,
) -> Vec<Entity> {
    descendants_matching(world, root, include_inactive, |e| {
        world.entity(e).is_ok_and(|r| r.has::<T>())
    })
}
fn descendants_matching(
    world: &World,
    root: Entity,
    include_inactive: bool,
    matches: impl Fn(Entity) -> bool,
) -> Vec<Entity> {
    if !world.contains(root) {
        return Vec::new();
    }
    let mut graph: HashMap<Entity, Vec<Entity>> = HashMap::new();
    for (e, parent) in world.query::<&SceneParent>().iter() {
        graph.entry(parent.0).or_default().push(e);
    }
    for group in graph.values_mut() {
        sort_siblings(world, group);
        group.reverse();
    }
    let mut stack = vec![root];
    let mut visited = HashSet::new();
    let mut result = Vec::new();
    while let Some(e) = stack.pop() {
        if !visited.insert(e) {
            continue;
        }
        if e != root && !include_inactive && world.get::<&InactiveSceneObject>(e).is_ok() {
            continue;
        }
        if matches(e) {
            result.push(e);
        }
        if let Some(children) = graph.remove(&e) {
            stack.extend(children);
        }
    }
    result
}
pub fn ancestors_with<T: Component>(
    world: &World,
    start: Entity,
    include_inactive: bool,
) -> Vec<Entity> {
    ancestors_matching(world, start, include_inactive, |e| {
        world.entity(e).is_ok_and(|r| r.has::<T>())
    })
}
fn ancestors_matching(
    world: &World,
    start: Entity,
    include_inactive: bool,
    matches: impl Fn(Entity) -> bool,
) -> Vec<Entity> {
    let mut current = Some(start);
    let mut visited = HashSet::new();
    let mut result = Vec::new();
    while let Some(e) = current {
        if !visited.insert(e) {
            break;
        }
        if (e == start || include_inactive || world.get::<&InactiveSceneObject>(e).is_err())
            && matches(e)
        {
            result.push(e);
        }
        current = world.get::<&SceneParent>(e).ok().map(|p| p.0);
    }
    result
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn absolute_and_relative_scene_paths_and_default_tags() {
        let mut world = World::new();
        let town = world.spawn(("Town".to_owned(),));
        let house = world.spawn(("House".to_owned(), SceneParent(town)));
        let door = world.spawn((
            "Door".to_owned(),
            SceneParent(house),
            Tag("Exit".to_owned()),
        ));
        assert_eq!(find_by_name(&world, "House/Door"), Some(door));
        assert_eq!(find_by_name(&world, "/Town/House/Door"), Some(door));
        assert_eq!(find_by_name(&world, "/House/Door"), None);
        assert_eq!(first_by_tag(&world, "Exit"), Some(door));
        assert!(compare_tag(&world, house, "Untagged"));
        assert_eq!(find_by_tag(&world, "Untagged").len(), 2);
    }
    #[test]
    fn sibling_order_drives_traversal_and_reparenting() -> Result<()> {
        let mut world = World::new();
        let p = world.spawn(());
        let a = world.spawn((SceneParent(p), 1u32));
        let b = world.spawn((SceneParent(p), 2u32));
        set_as_first_sibling(&mut world, b)?;
        assert_eq!(children(&world, p), [b, a]);
        assert_eq!(descendants_with::<u32>(&world, p, true), [b, a]);
        assert_eq!(sibling_index(&world, a)?, 1);
        set_parent(&mut world, b, None)?;
        set_parent(&mut world, b, Some(p))?;
        assert_eq!(children(&world, p), [a, b]);
        Ok(())
    }
    #[test]
    fn typed_lookup_and_parent_change_handle_cycles() -> Result<()> {
        let mut world = World::new();
        let a = world.spawn((Tag("npc".into()),));
        let b = world.spawn((SceneParent(a), Tag("npc".into())));
        assert!(set_parent(&mut world, a, Some(b)).is_err());
        assert_eq!(descendants_with::<Tag>(&world, a, false), [a, b]);
        assert_eq!(ancestors_with::<Tag>(&world, b, false), [b, a]);
        set_parent(&mut world, b, None)?;
        assert!(!is_child_of(&world, b, a));
        assert_eq!(children(&world, a), []);
        Ok(())
    }
}

/// A translation direction can be interpreted in world axes or in an entity's rotated axes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TranslationSpace2D {
    World,
    Local,
    RelativeTo(Entity),
}

pub fn translate(
    world: &mut World,
    entity: Entity,
    offset: glam::Vec3,
    space: TranslationSpace2D,
) -> Result<()> {
    use crate::components::Transform;
    ensure!(offset.is_finite(), "Invalid translation");
    let _ = world.get::<&Transform>(entity)?;
    let relative = match space {
        TranslationSpace2D::World => None,
        TranslationSpace2D::Local => Some(entity),
        TranslationSpace2D::RelativeTo(e) => Some(e),
    };
    let delta = if let Some(e) = relative {
        world
            .get::<&Transform>(e)?
            .transform_direction(offset.truncate())
            .extend(offset.z)
    } else {
        offset
    };
    let subtree = descendants_with::<Transform>(world, entity, true);
    for &e in &subtree {
        ensure!(
            (world.get::<&Transform>(e)?.position + delta).is_finite(),
            "Translation overflow"
        );
    }
    for e in subtree {
        world.get::<&mut Transform>(e)?.position += delta;
    }
    Ok(())
}

#[cfg(test)]
mod translation_tests {
    use super::*;
    use crate::components::Transform;
    use glam::{Quat, Vec3};
    #[test]
    fn relative_translation_rotates_without_scaling_and_moves_descendants() -> Result<()> {
        let mut world = World::new();
        let base = world.spawn((Transform {
            rotation: Quat::from_rotation_z(std::f32::consts::FRAC_PI_2),
            scale: Vec3::splat(3.),
            ..Default::default()
        },));
        let root = world.spawn((Transform::default(),));
        let child = world.spawn((SceneParent(root), Transform::at(Vec3::Y)));
        translate(
            &mut world,
            root,
            Vec3::new(1., 0., 2.),
            TranslationSpace2D::RelativeTo(base),
        )?;
        assert!(world
            .get::<&Transform>(child)?
            .position
            .abs_diff_eq(Vec3::new(0., 2., 2.), 1e-5));
        let tr = *world.get::<&Transform>(base)?;
        let p = Vec3::new(2., 0.5, -4.);
        assert!(tr
            .inverse_transform_point_with_depth(tr.transform_point_with_depth(p))
            .unwrap()
            .abs_diff_eq(p, 1e-5));
        Ok(())
    }
}
