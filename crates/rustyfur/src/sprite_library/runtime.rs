use super::*;
use crate::{assets::SpriteTexture, components::SceneParent, render_components::SpriteNormal};
use hecs::{Entity, World};
use std::sync::Arc;

type Labels = IndexMap<String, IndexMap<String, Option<Arc<RuntimeSprite2D>>>>;

/// A library of live sprite assets. Use this component in place of a UV-only
/// SpriteLibrary2D when the labels may refer to different textures.
#[derive(Clone, Default)]
pub struct RuntimeSpriteLibrary2D {
    base: Labels,
    overrides: Labels,
}

impl RuntimeSpriteLibrary2D {
    pub fn add_category_label(
        &mut self,
        category: &str,
        label: &str,
        sprite: Option<Arc<RuntimeSprite2D>>,
    ) {
        self.base
            .entry(category.into())
            .or_default()
            .insert(label.into(), sprite);
    }
    pub fn add_override(
        &mut self,
        category: &str,
        label: &str,
        sprite: Option<Arc<RuntimeSprite2D>>,
    ) {
        self.overrides
            .entry(category.into())
            .or_default()
            .insert(label.into(), sprite);
    }
    pub fn has_override(&self, category: &str, label: &str) -> bool {
        self.overrides
            .get(category)
            .is_some_and(|labels| labels.contains_key(label))
    }
    pub fn remove_override(&mut self, category: &str, label: &str) -> bool {
        self.overrides
            .get_mut(category)
            .is_some_and(|labels| labels.shift_remove(label).is_some())
    }
    pub fn remove_category_overrides(&mut self, category: &str) -> bool {
        self.overrides.shift_remove(category).is_some()
    }
    pub fn override_category_from_asset(&mut self, asset: &Self, category: &str) {
        if let Some(labels) = asset.base.get(category) {
            self.overrides
                .entry(category.into())
                .or_default()
                .extend(labels.clone());
        }
    }
    pub fn override_from_asset(&mut self, asset: &Self, category: &str, label: &str) {
        self.add_override(
            category,
            label,
            asset
                .base
                .get(category)
                .and_then(|v| v.get(label))
                .cloned()
                .flatten(),
        );
    }
    pub fn category_names(&self) -> impl Iterator<Item = &str> {
        self.base.keys().map(String::as_str)
    }
    pub fn category_label_names(&self, category: &str) -> impl Iterator<Item = &str> {
        self.base
            .get(category)
            .into_iter()
            .flat_map(|v| v.keys().map(String::as_str))
    }
    pub fn remove_category_label(
        &mut self,
        category: &str,
        label: &str,
        delete_empty: bool,
    ) -> bool {
        let Some(labels) = self.base.get_mut(category) else {
            return false;
        };
        let removed = labels.shift_remove(label).is_some();
        if delete_empty && labels.is_empty() {
            self.base.shift_remove(category);
        }
        removed
    }
    fn lookup(&self, category: &str, label: &str) -> Option<&Option<Arc<RuntimeSprite2D>>> {
        self.overrides
            .get(category)
            .and_then(|v| v.get(label))
            .or_else(|| self.base.get(category)?.get(label))
    }
    pub(super) fn entry(
        &self,
        resolver: &SpriteResolver2D,
    ) -> Option<&Option<Arc<RuntimeSprite2D>>> {
        self.lookup(&resolver.category, &resolver.label)
    }
    pub fn get_sprite(&self, category: &str, label: &str) -> Option<Arc<RuntimeSprite2D>> {
        self.lookup(category, label)?.clone()
    }
}

pub fn edit_runtime_sprite_library<R>(
    world: &mut World,
    owner: Entity,
    edit: impl FnOnce(&mut RuntimeSpriteLibrary2D) -> R,
) -> anyhow::Result<R> {
    let result = {
        let mut library = world.get::<&mut RuntimeSpriteLibrary2D>(owner)?;
        edit(&mut library)
    };
    refresh_sprite_resolvers(world, owner);
    Ok(result)
}

pub(super) fn nearest(
    world: &World,
    mut e: Entity,
) -> Option<hecs::Ref<'_, RuntimeSpriteLibrary2D>> {
    for _ in 0..world.len() {
        if let Ok(lib) = world.get::<&RuntimeSpriteLibrary2D>(e) {
            return Some(lib);
        }
        if world.entity(e).ok()?.has::<SpriteLibrary2D>() {
            return None;
        }
        e = world.get::<&SceneParent>(e).ok()?.0;
    }
    None
}

#[derive(Clone)]
pub(super) struct AtlasState {
    sprite: Sprite,
    texture: Option<SpriteTexture>,
    secondary: Option<SpriteSecondaryTextures2D>,
    normal: Option<SpriteNormal>,
    runtime: Option<RuntimeSprite2D>,
}

fn restore<T: hecs::Component>(world: &mut World, e: Entity, value: Option<T>) {
    if let Some(v) = value {
        let _ = world.insert_one(e, v);
    } else {
        let _ = world.remove_one::<T>(e);
    }
}

pub(super) fn restore_atlas(world: &mut World, e: Entity) {
    let Some(old) = world
        .get::<&mut SpriteLibraryBinding>(e)
        .ok()
        .and_then(|mut b| b.atlas.take())
    else {
        return;
    };
    if let Ok(mut sprite) = world.get::<&mut Sprite>(e) {
        *sprite = Sprite {
            tint: sprite.tint,
            flip_x: sprite.flip_x,
            ..old.sprite
        };
    }
    restore(world, e, old.texture);
    restore(world, e, old.secondary);
    restore(world, e, old.normal);
    restore(world, e, old.runtime);
    if let Ok(mut binding) = world.get::<&mut SpriteLibraryBinding>(e) {
        binding.hidden_size = None;
    }
}

pub(super) fn resolve(world: &mut World, e: Entity) -> Option<bool> {
    let entry = {
        let library = nearest(world, e)?;
        let resolver = world.get::<&SpriteResolver2D>(e).ok()?;
        library.entry(&resolver).cloned()
    };
    let Some(entry) = entry else {
        return Some(false);
    };
    let Ok(mut previous) = world.get::<&Sprite>(e).map(|s| *s) else {
        return Some(true);
    };
    if !world.entity(e).ok()?.has::<SpriteLibraryBinding>() {
        world.insert_one(e, SpriteLibraryBinding::default()).ok()?;
    }
    {
        let mut binding = world.get::<&mut SpriteLibraryBinding>(e).ok()?;
        if let Some(size) = binding.hidden_size {
            previous.size = size;
        }
        binding.atlas.get_or_insert_with(|| {
            Box::new(AtlasState {
                sprite: previous,
                texture: world.get::<&SpriteTexture>(e).ok().map(|t| (*t).clone()),
                secondary: world
                    .get::<&SpriteSecondaryTextures2D>(e)
                    .ok()
                    .map(|t| (*t).clone()),
                normal: world.get::<&SpriteNormal>(e).ok().map(|t| (*t).clone()),
                runtime: world.get::<&RuntimeSprite2D>(e).ok().map(|t| (*t).clone()),
            })
        });
    }
    let Some(asset) = entry else {
        return Some(crate::sprite_events::clear_sprite(world, e).is_ok());
    };
    let sprite = Sprite {
        tint: previous.tint,
        flip_x: previous.flip_x,
        ..asset.sprite
    };
    world
        .insert(
            e,
            (
                sprite,
                SpriteTexture::Image(asset.texture.clone()),
                asset.as_ref().clone(),
            ),
        )
        .ok()?;
    SpriteSecondaryTextures2D::new(asset.secondary.clone())
        .bind(world, e)
        .ok()?;
    crate::sprite_events::finish_sprite_assignment(world, e);
    Some(true)
}

/// Frame update for both shared-atlas and independent sprite assets. Changes
/// to the component set are deferred until the ECS query has been released.
pub fn update_all_sprite_resolvers(world: &mut World) {
    let mut pending = Vec::new();
    for (e, (resolver, binding, current, sprite)) in world
        .query::<(
            &SpriteResolver2D,
            Option<&SpriteLibraryBinding>,
            Option<&RuntimeSprite2D>,
            &Sprite,
        )>()
        .without::<&Animation>()
        .without::<&AnimationPlayer2D>()
        .iter()
    {
        let changed = if let Some(lib) = nearest(world, e) {
            match lib.entry(resolver) {
                None => false,
                Some(None) => binding.is_none_or(|b| b.hidden_size.is_none()),
                Some(Some(asset)) => {
                    current.is_none_or(|s| s.identity != asset.identity)
                        || sprite.uv != asset.sprite.uv
                        || binding.is_none_or(|b| b.atlas.is_none())
                }
            }
        } else {
            binding.is_some_and(|b| b.atlas.is_some())
        };
        if changed {
            pending.push(e);
        }
    }
    for e in pending {
        SpriteResolver2D::resolve(world, e);
    }
    update_sprite_resolvers(world);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::assets::{TextureAsset, runtime_sprite::SpriteCreate2D};
    use glam::Vec2;

    fn asset(width: u32, normal: bool) -> anyhow::Result<Arc<RuntimeSprite2D>> {
        let texture = Arc::new(TextureAsset {
            width,
            height: 2,
            rgba: vec![255; width as usize * 8],
        });
        let mut settings = SpriteCreate2D::new([0, 0, width, 2], Vec2::new(0.25, 0.75));
        settings.pixels_per_unit = 2.;
        if normal {
            settings.secondary.push(SecondarySpriteTexture2D {
                name: "_NormalMap".into(),
                texture: Arc::new(TextureAsset {
                    width,
                    height: 2,
                    rgba: vec![127; width as usize * 8],
                }),
            });
        }
        Ok(Arc::new(RuntimeSprite2D::create(texture, settings)?))
    }

    #[test]
    fn replace_same_uv_with_another_texture_hide_then_restore_original_atlas() -> anyhow::Result<()>
    {
        let a = asset(4, true)?;
        let b = asset(8, false)?;
        let mut library = RuntimeSpriteLibrary2D::default();
        library.add_category_label("Face", "Idle", Some(a.clone()));
        assert!(Arc::ptr_eq(
            &library.get_sprite("Face", "Idle").unwrap(),
            &a
        ));
        let mut world = World::new();
        let owner = world.spawn((library,));
        let mut initial = Sprite::solid(Vec2::splat(7.), [0.75; 4]);
        initial.flip_x = true;
        let child = world.spawn((initial, SpriteResolver2D::default(), SceneParent(owner)));
        let changes = Arc::new(std::sync::Mutex::new(Vec::new()));
        let sink = changes.clone();
        crate::sprite_events::register_sprite_change(&mut world, child, move |change| {
            sink.lock().unwrap().push(change)
        })?;
        assert!(SpriteResolver2D::set_category_and_label(
            &mut world, child, "Face", "Idle"
        ));
        assert!(Arc::ptr_eq(
            &world.get::<&SpriteNormal>(child)?.0,
            &a.secondary[0].texture
        ));
        assert_eq!(world.get::<&RuntimeSprite2D>(child)?.identity, a.identity);
        edit_runtime_sprite_library(&mut world, owner, |l| {
            l.add_override("Face", "Idle", Some(b.clone()))
        })?;
        assert_eq!(world.get::<&RuntimeSprite2D>(child)?.identity, b.identity);
        assert!(world.get::<&SpriteNormal>(child).is_err());
        assert_eq!(
            world.get::<&SpriteTexture>(child)?.image().unwrap().width,
            8
        );
        let current = *world.get::<&Sprite>(child)?;
        assert_eq!(current.size, Vec2::new(4., 1.));
        assert_eq!(current.pivot, b.sprite.pivot);
        assert!(current.flip_x && current.tint == initial.tint);
        assert!(!SpriteResolver2D::set_category_and_label(
            &mut world, child, "Face", "unknown"
        ));
        assert_eq!(world.get::<&RuntimeSprite2D>(child)?.identity, b.identity);
        assert!(SpriteResolver2D::set_category_and_label(
            &mut world, child, "Face", "Idle"
        ));
        edit_runtime_sprite_library(&mut world, owner, |l| l.add_override("Face", "Idle", None))?;
        assert_eq!(world.get::<&Sprite>(child)?.size, Vec2::ZERO);
        edit_runtime_sprite_library(&mut world, owner, |l| l.remove_override("Face", "Idle"))?;
        assert_eq!(world.get::<&RuntimeSprite2D>(child)?.identity, a.identity);
        let mut atlas = SpriteLibrary2D::default();
        atlas.add_category_label("Face", "Idle", [0., 0., 0.5, 1.]);
        let other = world.spawn((atlas,));
        world.insert_one(child, SceneParent(other))?;
        update_all_sprite_resolvers(&mut world);
        assert_eq!(world.get::<&Sprite>(child)?.size, initial.size);
        assert!(world.get::<&SpriteTexture>(child).is_err());
        assert!(world.get::<&RuntimeSprite2D>(child).is_err());
        assert!(world.get::<&SpriteNormal>(child).is_err());
        let changes = changes.lock().unwrap();
        assert_eq!(changes.len(), 5);
        assert!(changes[1].texture_changed && changes[2].is_null);
        Ok(())
    }
}
