use crate::animation::AnimationPlayer2D;
use crate::assets::runtime_sprite::{
    RuntimeSprite2D, SecondarySpriteTexture2D, SpriteSecondaryTextures2D,
};
use crate::components::{Animation, Sprite};
use indexmap::IndexMap;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

mod runtime;
pub use runtime::{RuntimeSpriteLibrary2D, edit_runtime_sprite_library, update_all_sprite_resolvers};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct SpriteLibrary2D {
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub overrides: BTreeMap<String, BTreeMap<String, Option<[f32; 4]>>>,
    pub categories: IndexMap<String, IndexMap<String, [f32; 4]>>,
}

impl SpriteLibrary2D {
    pub fn category_names(&self) -> impl Iterator<Item = &str> {
        self.categories.keys().map(String::as_str)
    }

    pub fn category_label_names(&self, category: &str) -> impl Iterator<Item = &str> {
        self.categories
            .get(category)
            .into_iter()
            .flat_map(|labels| labels.keys().map(String::as_str))
    }
    fn entry(&self, resolver: &SpriteResolver2D) -> Option<Option<[f32; 4]>> {
        if let Some(value) = self
            .overrides
            .get(&resolver.category)
            .and_then(|labels| labels.get(&resolver.label))
        {
            return Some(*value);
        }
        self.categories
            .get(&resolver.category)?
            .get(&resolver.label)
            .copied()
            .map(Some)
    }
    pub fn get(&self, resolver: &SpriteResolver2D) -> Option<[f32; 4]> {
        self.entry(resolver).flatten()
    }

    pub fn has_override(&self, category: &str, label: &str) -> bool {
        self.overrides
            .get(category)
            .is_some_and(|labels| labels.contains_key(label))
    }
    pub fn add_override(&mut self, category: &str, label: &str, sprite: Option<[f32; 4]>) {
        self.overrides
            .entry(category.to_owned())
            .or_default()
            .insert(label.to_owned(), sprite);
    }
    pub fn override_from_asset(&mut self, source: &Self, category: &str, label: &str) {
        let sprite = source
            .categories
            .get(category)
            .and_then(|labels| labels.get(label))
            .copied();
        self.add_override(category, label, sprite);
    }
    pub fn override_category_from_asset(&mut self, source: &Self, category: &str) {
        if let Some(labels) = source.categories.get(category) {
            let overrides = self.overrides.entry(category.to_owned()).or_default();
            overrides.extend(labels.iter().map(|(name, &uv)| (name.clone(), Some(uv))));
        }
    }
    pub fn remove_override(&mut self, category: &str, label: &str) -> bool {
        self.overrides
            .get_mut(category)
            .is_some_and(|labels| labels.remove(label).is_some())
    }
    pub fn remove_category_overrides(&mut self, category: &str) -> bool {
        self.overrides.remove(category).is_some()
    }
    pub fn add_category_label(&mut self, category: &str, label: &str, uv: [f32; 4]) {
        self.categories
            .entry(category.to_owned())
            .or_default()
            .insert(label.to_owned(), uv);
    }
    pub fn remove_category_label(
        &mut self,
        category: &str,
        label: &str,
        delete_empty: bool,
    ) -> bool {
        let Some(labels) = self.categories.get_mut(category) else {
            return false;
        };
        let removed = labels.shift_remove(label).is_some();
        if delete_empty && labels.is_empty() {
            self.categories.shift_remove(category);
        }
        removed
    }
    pub(crate) fn validate(&self) -> anyhow::Result<()> {
        for (category, labels) in &self.overrides {
            anyhow::ensure!(
                !category.trim().is_empty(),
                "Sprite override category is empty"
            );
            for (name, uv) in labels {
                anyhow::ensure!(
                    !name.trim().is_empty()
                        && uv.is_none_or(|v| v.iter().all(|n| (0.0..=1.0).contains(n))
                            && v[0] <= v[2]
                            && v[1] <= v[3]),
                    "Invalid sprite override {category}/{name}"
                );
            }
        }
        for (category, entries) in &self.categories {
            anyhow::ensure!(!category.trim().is_empty(), "Sprite category is empty");
            for (label, uv) in entries {
                anyhow::ensure!(
                    !label.trim().is_empty()
                        && uv.iter().all(|v| v.is_finite() && (0.0..=1.0).contains(v))
                        && uv[0] <= uv[2]
                        && uv[1] <= uv[3],
                    "Invalid sprite library entry {category}/{label}"
                );
            }
        }
        Ok(())
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct SpriteResolver2D {
    pub category: String,
    pub label: String,
}
impl SpriteResolver2D {
    fn library(
        world: &hecs::World,
        mut entity: hecs::Entity,
    ) -> Option<hecs::Ref<'_, SpriteLibrary2D>> {
        // A malformed parent cycle cannot traverse more entities than the world contains.
        for _ in 0..world.len() {
            if world.entity(entity).is_ok_and(|e|e.has::<RuntimeSpriteLibrary2D>()) {
                return None;
            }
            if let Ok(library) = world.get::<&SpriteLibrary2D>(entity) {
                return Some(library);
            }
            entity = world.get::<&crate::components::SceneParent>(entity).ok()?.0;
        }
        None
    }
    pub fn resolved_names<'a>(
        &'a self,
        world: &hecs::World,
        entity: hecs::Entity,
    ) -> Option<(&'a str, &'a str)> {
        if let Some(library) = runtime::nearest(world,entity) {
            return library.entry(self).map(|_| (self.category.as_str(), self.label.as_str()));
        }
        let Some(library) = Self::library(world, entity) else {
            return Some(("", ""));
        };
        library
            .entry(self)
            .map(|_| (self.category.as_str(), self.label.as_str()))
    }
    pub fn set_category_and_label(
        world: &mut hecs::World,
        entity: hecs::Entity,
        category: &str,
        label: &str,
    ) -> bool {
        let Ok(mut resolver) = world.get::<&mut Self>(entity) else {
            return false;
        };
        resolver.category = category.to_owned();
        resolver.label = label.to_owned();
        drop(resolver);
        Self::resolve(world, entity)
    }
    pub fn resolve(world: &mut hecs::World, entity: hecs::Entity) -> bool {
        if let Some(result) = runtime::resolve(world,entity) {
            return result;
        }
        let value = world
            .get::<&Self>(entity)
            .ok()
            .and_then(|r| Self::library(world, entity)?.entry(&r));
        let Some(value) = value else {
            return false;
        };
        if world.entity(entity).is_ok_and(|e| e.has::<Sprite>()) {
            runtime::restore_atlas(world, entity);
            if world.get::<&SpriteLibraryBinding>(entity).is_err() {
                let _ = world.insert_one(entity, SpriteLibraryBinding::default());
            }
            if let Ok((sprite, binding)) =
                world.query_one_mut::<(&mut Sprite, &mut SpriteLibraryBinding)>(entity)
            {
                binding.apply(sprite, value);
            }
            crate::sprite_events::dispatch_sprite_change(world, entity);
        }
        true
    }
}

/// Renderable sub-sprites on one texture. Two categories may use the same label.
#[derive(Clone)]
pub struct SpriteAtlas2D {
    secondary: SpriteSecondaryTextures2D,
    texture: crate::assets::SpriteTexture,
    entries: Vec<(String, Sprite)>,
}

/// Runtime atlas built from packed texture pages. Duplicate sprite names resolve in page order.
pub struct RuntimeSpriteAtlas2D {
    tag: String,
    pages: Vec<SpriteAtlas2D>,
    scale: f32,
}

/// Placement in the original page, in pixels from its lower-left corner.
pub struct PackedAtlasSprite2D {
    pub name: String,
    pub sprite: Sprite,
    pub rect: [u32; 4],
}

pub struct PackedAtlasPage2D {
    pub texture: crate::assets::SpriteTexture,
    pub secondary: Vec<SecondarySpriteTexture2D>,
    pub sprites: Vec<PackedAtlasSprite2D>,
}

impl RuntimeSpriteAtlas2D {
    /// Bind already packed images. Scaling changes the sampling rectangle in pixels,
    /// while the source sprite retains its world size and pivot.
    pub fn from_packed_pages(
        tag: impl Into<String>,
        scale: f32,
        pages: Vec<PackedAtlasPage2D>,
    ) -> anyhow::Result<Self> {
        anyhow::ensure!(scale.is_finite() && scale > 0., "Invalid atlas scale");
        let mut result = Vec::with_capacity(pages.len());
        for page in pages {
            let texture = page
                .texture
                .image()
                .ok_or_else(|| anyhow::anyhow!("Missing atlas texture"))?;
            anyhow::ensure!(
                texture.width > 0 && texture.height > 0,
                "Empty atlas texture"
            );
            let sx = scale as f64 / f64::from(texture.width);
            let sy = scale as f64 / f64::from(texture.height);
            let mut entries = Vec::with_capacity(page.sprites.len());
            for placement in page.sprites {
                let [x, y, w, h] = placement.rect.map(f64::from);
                let right = (x + w) * sx;
                let top = (y + h) * sy;
                anyhow::ensure!(
                    w > 0. && h > 0. && right <= 1. && top <= 1.,
                    "Atlas sprite exceeds its page"
                );
                let mut sprite = placement.sprite;
                sprite.uv = [
                    (x * sx) as f32,
                    (1. - top) as f32,
                    right as f32,
                    (1. - y * sy) as f32,
                ];
                entries.push((placement.name, sprite));
            }
            result.push(SpriteAtlas2D {
                texture: page.texture,
                secondary: SpriteSecondaryTextures2D::new(page.secondary),
                entries,
            });
        }
        Self::create(tag, 1., result)
    }
    pub fn create(
        tag: impl Into<String>,
        scale: f32,
        pages: Vec<SpriteAtlas2D>,
    ) -> anyhow::Result<Self> {
        let tag = tag.into();
        anyhow::ensure!(
            !tag.is_empty() && scale.is_finite() && scale > 0. && !pages.is_empty(),
            "Invalid runtime sprite atlas"
        );
        Ok(Self { tag, scale, pages })
    }
    pub fn tag(&self) -> &str {
        &self.tag
    }
    pub fn sprite(&self, name: &str) -> Option<(Sprite, crate::assets::SpriteTexture)> {
        self.sprite_with_textures(name)
            .map(|(sprite, texture, _)| (sprite, texture))
    }
    pub fn sprite_with_textures(
        &self,
        name: &str,
    ) -> Option<(
        Sprite,
        crate::assets::SpriteTexture,
        SpriteSecondaryTextures2D,
    )> {
        self.pages.iter().find_map(|page| {
            let mut s = page.get_sprite(name)?;
            s.size *= self.scale;
            Some((s, page.texture(), page.secondary.clone()))
        })
    }
    pub fn bind(
        &self,
        world: &mut hecs::World,
        entity: hecs::Entity,
        name: &str,
    ) -> anyhow::Result<()> {
        let (sprite, texture, secondary) = self
            .sprite_with_textures(name)
            .ok_or_else(|| anyhow::anyhow!("Sprite {name} is missing from atlas {}", self.tag))?;
        world.insert(entity, (sprite, texture))?;
        // A runtime sprite may have supplied custom geometry for the previous texture.
        if world.entity(entity)?.has::<RuntimeSprite2D>() {
            world.remove_one::<RuntimeSprite2D>(entity)?;
        }
        secondary.bind(world, entity)?;
        crate::sprite_events::finish_sprite_assignment(world, entity);
        Ok(())
    }
}

impl SpriteAtlas2D {
    pub fn from_library(
        texture: crate::assets::SpriteTexture,
        template: Sprite,
        library: &SpriteLibrary2D,
    ) -> anyhow::Result<Self> {
        anyhow::ensure!(texture.image().is_some(), "Atlas texture is missing");
        library.validate()?;
        let entries = library
            .categories
            .values()
            .flat_map(|entries| {
                entries
                    .iter()
                    .map(|(name, &uv)| (name.clone(), Sprite { uv, ..template }))
            })
            .collect();
        Ok(Self {
            texture,
            entries,
            secondary: Default::default(),
        })
    }

    pub fn with_secondary_textures(mut self, textures: Vec<SecondarySpriteTexture2D>) -> Self {
        self.secondary = SpriteSecondaryTextures2D::new(textures);
        self
    }

    pub fn texture(&self) -> crate::assets::SpriteTexture {
        self.texture.clone()
    }

    pub fn can_bind(&self, sprite: &Sprite, texture: &crate::assets::SpriteTexture) -> bool {
        self.texture
            .image()
            .zip(texture.image())
            .is_some_and(|(a, b)| std::ptr::eq(a, b))
            && self.entries.iter().any(|(_, entry)| entry.uv == sprite.uv)
    }

    pub fn get_sprite(&self, name: &str) -> Option<Sprite> {
        self.entries
            .iter()
            .find(|(key, _)| key == name)
            .map(|(_, sprite)| *sprite)
    }

    /// Copies matching sprites into the supplied buffer and returns the count written.
    pub fn get_sprites(&self, output: &mut [Sprite], name: Option<&str>) -> usize {
        let mut count = 0;
        for (target, (_, sprite)) in output.iter_mut().zip(
            self.entries
                .iter()
                .filter(|(key, _)| name.is_none_or(|name| name == key)),
        ) {
            *target = *sprite;
            count += 1;
        }
        count
    }
}

#[cfg(test)]
mod atlas_tests {
    use super::*;
    use crate::assets::{SpriteTexture, TextureAsset};
    use std::sync::Arc;
    #[test]
    fn packed_rect_uses_the_scaled_image_and_preserves_the_sprite_geometry() -> anyhow::Result<()> {
        let mut sprite = Sprite::solid(glam::vec2(3., 7.), [1.; 4]);
        sprite.pivot = glam::vec2(0.1, 0.8);
        let page = |rect| PackedAtlasPage2D {
            texture: SpriteTexture::Image(Arc::new(TextureAsset {
                width: 16,
                height: 16,
                rgba: vec![255; 16 * 16 * 4],
            })),
            secondary: vec![],
            sprites: vec![PackedAtlasSprite2D {
                name: "actor".into(),
                rect,
                sprite,
            }],
        };
        let atlas =
            RuntimeSpriteAtlas2D::from_packed_pages("actors", 0.5, vec![page([2, 3, 8, 8])])?;
        let (packed, _) = atlas.sprite("actor").unwrap();
        assert_eq!(
            packed,
            Sprite {
                uv: [0.0625, 0.65625, 0.3125, 0.90625],
                ..sprite
            }
        );
        assert!(
            RuntimeSpriteAtlas2D::from_packed_pages("actors", 0.5, vec![page([u32::MAX, 0, 1, 1])])
                .is_err()
        );
        Ok(())
    }
    #[test]
    fn binding_pages_replaces_named_maps_and_retires_only_the_installed_normal()
    -> anyhow::Result<()> {
        use crate::render_components::SpriteNormal;
        let image = || {
            Arc::new(TextureAsset {
                width: 1,
                height: 1,
                rgba: vec![255; 4],
            })
        };
        let normal = image();
        let mask = image();
        let page = |name: &str| {
            let mut library = SpriteLibrary2D::default();
            library.add_category_label("Actor", name, [0., 0., 1., 1.]);
            SpriteAtlas2D::from_library(
                SpriteTexture::Image(image()),
                Sprite::solid(glam::Vec2::ONE, [1.; 4]),
                &library,
            )
        };
        let lit = page("lit")?.with_secondary_textures(vec![
            SecondarySpriteTexture2D {
                name: "_NormalMap".into(),
                texture: normal.clone(),
            },
            SecondarySpriteTexture2D {
                name: "_MaskTex".into(),
                texture: mask.clone(),
            },
        ]);
        let atlas = RuntimeSpriteAtlas2D::create("actor", 1., vec![lit, page("plain")?])?;
        let mut world = hecs::World::new();
        let actor = world.spawn(());
        atlas.bind(&mut world, actor, "lit")?;
        assert!(atlas.bind(&mut world, actor, "missing").is_err());
        assert!(Arc::ptr_eq(&world.get::<&SpriteNormal>(actor)?.0, &normal));
        assert!(Arc::ptr_eq(
            world
                .get::<&SpriteSecondaryTextures2D>(actor)?
                .texture("_MaskTex")
                .unwrap(),
            &mask
        ));
        atlas.bind(&mut world, actor, "plain")?;
        assert!(world.get::<&SpriteNormal>(actor).is_err());
        assert!(
            world
                .get::<&SpriteSecondaryTextures2D>(actor)?
                .entries()
                .is_empty()
        );
        atlas.bind(&mut world, actor, "lit")?;
        let external = image();
        world.insert_one(actor, SpriteNormal(external.clone()))?;
        atlas.bind(&mut world, actor, "plain")?;
        assert!(Arc::ptr_eq(
            &world.get::<&SpriteNormal>(actor)?.0,
            &external
        ));
        Ok(())
    }
    #[test]
    fn atlas_keeps_repeated_names_and_sprite_texture_identity() -> anyhow::Result<()> {
        let texture = || {
            SpriteTexture::Image(Arc::new(TextureAsset {
                width: 2,
                height: 1,
                rgba: vec![255; 8],
            }))
        };
        let template = Sprite::solid(glam::Vec2::ONE, [1.; 4]);
        let mut library = SpriteLibrary2D::default();
        for (category, uv) in [("A", [0., 0., 0.5, 1.]), ("B", [0.5, 0., 1., 1.])] {
            library
                .categories
                .entry(category.into())
                .or_default()
                .insert("idle".into(), uv);
        }
        let atlas = SpriteAtlas2D::from_library(texture(), template, &library)?;
        let mut out = [template; 3];
        assert_eq!(atlas.get_sprites(&mut out, Some("idle")), 2);
        assert_ne!(out[0].uv, out[1].uv);
        assert_eq!(out[2], template);
        assert_eq!(atlas.get_sprite("idle"), Some(out[0]));
        assert!(atlas.can_bind(&out[1], &atlas.texture()));
        assert!(!atlas.can_bind(&out[1], &texture()));
        library.categories.clear();
        library
            .categories
            .entry("C".into())
            .or_default()
            .insert("jump".into(), [0., 0., 1., 1.]);
        let second = SpriteAtlas2D::from_library(texture(), template, &library)?;
        let runtime = RuntimeSpriteAtlas2D::create("Actors", 0.5, vec![atlas, second.clone()])?;
        let mut world = hecs::World::new();
        let actor = world.spawn(());
        runtime.bind(&mut world, actor, "jump")?;
        let sprite = *world.get::<&Sprite>(actor)?;
        assert_eq!(sprite.size, template.size * 0.5);
        assert!(second.can_bind(&sprite, &*world.get::<&SpriteTexture>(actor)?));
        Ok(())
    }
}

#[derive(Clone, Default)]
pub(crate) struct SpriteLibraryBinding {
    pub hidden_size: Option<glam::Vec2>,
    atlas: Option<Box<runtime::AtlasState>>,
}
impl SpriteLibraryBinding {
    fn apply(&mut self, sprite: &mut Sprite, value: Option<[f32; 4]>) {
        if let Some(uv) = value {
            if let Some(size) = self.hidden_size.take() {
                sprite.size = size;
            }
            sprite.uv = uv;
        } else {
            self.hidden_size.get_or_insert(sprite.size);
            sprite.size = glam::Vec2::ZERO;
        }
    }
}

/// Apply a runtime library change and refresh all bound renderers before returning.
pub fn edit_sprite_library<R>(
    world: &hecs::World,
    owner: hecs::Entity,
    edit: impl FnOnce(&mut SpriteLibrary2D) -> R,
) -> anyhow::Result<R> {
    let result = {
        let mut library = world.get::<&mut SpriteLibrary2D>(owner)?;
        edit(&mut library)
    };
    for entity in crate::hierarchy::descendants_with::<SpriteResolver2D>(world, owner, false) {
        let value = world
            .get::<&SpriteResolver2D>(entity)
            .ok()
            .and_then(|r| SpriteResolver2D::library(world, entity)?.entry(&r));
        if let Some(value) = value {
            if let (Ok(mut sprite), Ok(mut binding)) = (
                world.get::<&mut Sprite>(entity),
                world.get::<&mut SpriteLibraryBinding>(entity),
            ) {
                binding.apply(&mut sprite, value);
            }
            crate::sprite_events::dispatch_sprite_change(world, entity);
        }
    }
    Ok(result)
}
/// Explicitly resolve every active descendant, including nested libraries and the owner.
pub fn refresh_sprite_resolvers(world: &mut hecs::World, owner: hecs::Entity) {
    for entity in crate::hierarchy::descendants_with::<SpriteResolver2D>(world, owner, false) {
        SpriteResolver2D::resolve(world, entity);
    }
}
/// Refresh sprites that use a library. UV animation takes precedence when present.
pub fn update_sprite_resolvers(world: &hecs::World) {
    for (entity, (sprite, resolver, binding, animation, animator)) in world
        .query::<(
            &mut Sprite,
            &SpriteResolver2D,
            &mut SpriteLibraryBinding,
            Option<&Animation>,
            Option<&AnimationPlayer2D>,
        )>()
        .iter()
    {
        if animation.is_some() || animator.is_some() {
            if let Some(size) = binding.hidden_size.take() {
                sprite.size = size;
            }
            continue;
        }
        if let Some(value) =
            SpriteResolver2D::library(world, entity).and_then(|lib| lib.entry(resolver))
        {
            binding.apply(sprite, value);
        }
    }
}

#[cfg(test)]
mod override_tests {
    use super::*;
    #[test]
    fn resolver_follows_current_parent_and_asset_retains_authoring_order() -> anyhow::Result<()> {
        let mut world = hecs::World::new();
        let mut lib = SpriteLibrary2D::default();
        let a = [0., 0., 0.5, 1.];
        let b = [0.5, 0., 1., 1.];
        for (c, l) in [("Z", "Wolf"), ("A", "B"), ("Z", "Ant"), ("Z", "Wolf")] {
            lib.add_category_label(c, l, a);
        }
        let saved: SpriteLibrary2D = ron::from_str(&ron::to_string(&lib)?)?;
        assert_eq!(saved.category_names().collect::<Vec<_>>(), ["Z", "A"]);
        assert_eq!(
            saved.category_label_names("Z").collect::<Vec<_>>(),
            ["Wolf", "Ant"]
        );
        assert_eq!(saved.category_label_names("missing").count(), 0);
        let first = world.spawn((lib,));
        let mut other = SpriteLibrary2D::default();
        other.add_category_label("Z", "Wolf", b);
        other.add_override("Z", "Blank", None);
        let second = world.spawn((other,));
        let e = world.spawn((
            SpriteResolver2D::default(),
            Sprite::solid(glam::Vec2::ONE, [1.; 4]),
            crate::components::SceneParent(first),
        ));
        assert!(SpriteResolver2D::set_category_and_label(
            &mut world, e, "Z", "Wolf"
        ));
        assert_eq!(world.get::<&Sprite>(e)?.uv, a);
        world.insert_one(e, crate::components::SceneParent(second))?;
        update_sprite_resolvers(&world);
        assert_eq!(world.get::<&Sprite>(e)?.uv, b);
        assert!(!SpriteResolver2D::set_category_and_label(
            &mut world, e, "Z", "Unknown"
        ));
        assert_eq!(world.get::<&Sprite>(e)?.uv, b);
        assert_eq!(
            world.get::<&SpriteResolver2D>(e)?.resolved_names(&world, e),
            None
        );
        let changes = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
        let received = changes.clone();
        crate::sprite_events::register_sprite_change(&mut world, e, move |event| {
            received.lock().unwrap().push(event.is_null);
        })?;
        assert!(SpriteResolver2D::set_category_and_label(
            &mut world, e, "Z", "Blank"
        ));
        assert_eq!(world.get::<&Sprite>(e)?.size, glam::Vec2::ZERO);
        assert!(SpriteResolver2D::resolve(&mut world, e));
        assert!(SpriteResolver2D::set_category_and_label(
            &mut world, e, "Z", "Wolf"
        ));
        crate::sprite_events::dispatch_sprite_changes(&world);
        assert_eq!(*changes.lock().unwrap(), vec![true, false]);
        world.remove_one::<crate::components::SceneParent>(e)?;
        assert_eq!(
            world.get::<&SpriteResolver2D>(e)?.resolved_names(&world, e),
            Some(("", ""))
        );
        Ok(())
    }
    #[test]
    fn overrides_combine_categories_hide_missing_sprites_and_restore_the_asset()
    -> anyhow::Result<()> {
        let mut source = SpriteLibrary2D::default();
        let base = [0., 0., 0.5, 1.];
        let other = [0.5, 0., 1., 1.];
        source.add_category_label("Face", "Idle", other);
        let mut lib = SpriteLibrary2D::default();
        lib.add_category_label("Face", "Idle", base);
        lib.add_override("Face", "Smile", Some(other));
        lib.override_category_from_asset(&source, "Face");
        assert!(lib.has_override("Face", "Smile"));
        let mut world = hecs::World::new();
        let owner = world.spawn((lib,));
        let resolver = SpriteResolver2D {
            category: "Face".into(),
            label: "Idle".into(),
        };
        let child = world.spawn((
            Sprite::solid(glam::Vec2::ONE, [1.; 4]),
            resolver,
            SpriteLibraryBinding::default(),
            crate::components::SceneParent(owner),
        ));
        update_sprite_resolvers(&world);
        assert_eq!(world.get::<&Sprite>(child)?.uv, other);
        source.remove_category_label("Face", "Idle", false);
        assert!(source.categories.contains_key("Face"));
        world
            .get::<&mut SpriteLibrary2D>(owner)?
            .override_from_asset(&source, "Face", "Idle");
        update_sprite_resolvers(&world);
        assert_eq!(world.get::<&Sprite>(child)?.size, glam::Vec2::ZERO);
        world
            .get::<&mut SpriteLibrary2D>(owner)?
            .remove_category_overrides("Face");
        update_sprite_resolvers(&world);
        let sprite = world.get::<&Sprite>(child)?;
        assert_eq!(sprite.size, glam::Vec2::ONE);
        assert_eq!(sprite.uv, base);
        Ok(())
    }
}
