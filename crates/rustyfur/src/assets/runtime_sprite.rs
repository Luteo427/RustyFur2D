use super::{SpriteTexture, TextureAsset};
mod attachments;
mod strip;
mod contour;
pub use attachments::{ScriptableObject2D, SpriteObjectError};
use crate::{
    components::{Sprite, SpriteSlice2D},
    object_components::CompoundCollider2D,
};
use anyhow::{Result, ensure};
use glam::Vec2;
use std::sync::{Arc, RwLock};

/// Sprite asset metadata. Parent indices and quaternion components are stored verbatim.
#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SpriteBone2D {
    pub name: String,
    pub guid: String,
    pub position: [f32; 3],
    pub rotation: [f32; 4],
    pub length: f32,
    pub parent_id: i32,
    pub color: [u8; 4],
}
#[derive(Clone)]
pub struct SecondarySpriteTexture2D {
    pub name: String,
    pub texture: Arc<TextureAsset>,
}

/// Named textures sampled with the same UVs as the sprite's main texture.
#[derive(Clone, Default)]
pub struct SpriteSecondaryTextures2D(Arc<[SecondarySpriteTexture2D]>);

impl SpriteSecondaryTextures2D {
    pub fn entries(&self) -> &[SecondarySpriteTexture2D] {
        &self.0
    }

    pub fn texture(&self, name: &str) -> Option<&Arc<TextureAsset>> {
        self.0
            .iter()
            .find(|entry| entry.name == name)
            .map(|entry| &entry.texture)
    }

    pub(crate) fn new(entries: Vec<SecondarySpriteTexture2D>) -> Self {
        Self(entries.into())
    }

    pub(crate) fn bind(&self, world: &mut hecs::World, entity: hecs::Entity) -> Result<()> {
        use crate::render_components::SpriteNormal;
        if let Some(texture) = self.texture("_NormalMap") {
            world.insert_one(entity, SpriteNormal(texture.clone()))?;
        } else {
            let retire = world.get::<&Self>(entity).ok().is_some_and(|previous| {
                previous.texture("_NormalMap").is_some_and(|old| {
                    world
                        .get::<&SpriteNormal>(entity)
                        .is_ok_and(|normal| Arc::ptr_eq(old, &normal.0))
                })
            });
            if retire {
                world.remove_one::<SpriteNormal>(entity)?;
            }
        }
        world.insert_one(entity, self.clone())?;
        Ok(())
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SpriteMeshType2D {
    FullRect,
    #[default]
    Tight,
}

#[derive(Clone)]
pub struct SpriteCreate2D {
    /// Pixel rectangle measured from the lower-left of the texture.
    pub rect: [u32; 4],
    pub pivot: Vec2,
    pub pixels_per_unit: f32,
    pub extrude: u32,
    pub mesh_type: SpriteMeshType2D,
    /// Left, bottom, right and top in pixels.
    pub border: [f32; 4],
    pub fallback_physics: bool,
    pub secondary: Vec<SecondarySpriteTexture2D>,
}
impl SpriteCreate2D {
    pub fn new(rect: [u32; 4], pivot: Vec2) -> Self {
        Self {
            rect,
            pivot,
            pixels_per_unit: 100.,
            extrude: 0,
            mesh_type: Default::default(),
            border: [0.; 4],
            fallback_physics: false,
            secondary: Default::default(),
        }
    }
}
#[derive(Clone)]
pub struct RuntimeSprite2D {
    pub(crate) identity: crate::object_reference::JsonObjectRef,
    pub sprite: Sprite,
    pub rect: [u32; 4],
    pub texture: Arc<TextureAsset>,
    pub secondary: Vec<SecondarySpriteTexture2D>,
    physics_shapes: Vec<Vec<Vec2>>,
    bones: Arc<RwLock<Vec<SpriteBone2D>>>,
    scriptable_objects: Arc<RwLock<Vec<ScriptableObject2D>>>,
    pub border_pixels: [f32; 4],
    /// Local mesh pieces normalized relative to the bottom-left of the sprite rectangle.
    pub(crate) geometry: Option<Vec<Vec<Vec2>>>,
}

impl RuntimeSprite2D {
    pub fn create(texture: Arc<TextureAsset>, settings: SpriteCreate2D) -> Result<Self> {
        let [x, y, w, h] = settings.rect;
        ensure!(
            w > 0
                && h > 0
                && x.checked_add(w).is_some_and(|n| n <= texture.width)
                && y.checked_add(h).is_some_and(|n| n <= texture.height),
            "Sprite rectangle outside texture"
        );
        ensure!(
            settings.pivot.is_finite()
                && settings.pixels_per_unit.is_finite()
                && settings.pixels_per_unit > 0.,
            "Invalid sprite pivot or pixels per unit"
        );
        let [l, b, r, t] = settings.border;
        ensure!(
            settings.border.iter().all(|f| f.is_finite() && *f >= 0.)
                && l + r <= w as f32
                && b + t <= h as f32,
            "Invalid sprite border"
        );
        let mut names = std::collections::BTreeSet::new();
        for entry in &settings.secondary {
            ensure!(
                !entry.name.is_empty()
                    && names.insert(&entry.name)
                    && !Arc::ptr_eq(&entry.texture, &texture),
                "Invalid secondary sprite texture"
            );
        }
        let size = Vec2::new(w as f32, h as f32) / settings.pixels_per_unit;
        let mut sprite = Sprite::solid(size, [1.; 4]);
        sprite.pivot = settings.pivot;
        sprite.uv = [
            x as f32 / texture.width as f32,
            (texture.height - y - h) as f32 / texture.height as f32,
            (x + w) as f32 / texture.width as f32,
            (texture.height - y) as f32 / texture.height as f32,
        ];
        let tight = settings.mesh_type == SpriteMeshType2D::Tight && w >= 32 && h >= 32;
        let top = texture.height - y - h;
        let rows = texture.pixel_rows([x, top], [w, h])?;
        let mut physics_shapes = vec![];
        let mut geometry = None;
        if settings.fallback_physics || tight {
            let alpha: Vec<u8> = rows
                .flat_map(|r| texture.rgba[r].chunks_exact(4).map(|p| p[3]))
                .collect();
            if settings.fallback_physics {
                let solid: Vec<_> = alpha.iter().map(|&a| a > 200).collect();
                if let Some(path) = strip::strip(&solid, w, h) {
                    physics_shapes.push(path.into_iter().map(|p| (p - sprite.pivot) * size).collect());
                } else {
                    let pixels = Vec2::new(w as f32, h as f32);
                    physics_shapes = contour::outlines(solid, w, h, 2).into_iter().map(|path| {
                        path.into_iter().map(|p| (p / pixels - sprite.pivot) * size).collect()
                    }).collect();
                }
            }
            if tight && alpha.iter().any(|&a| a > 0) {
                let mask: Vec<_> = alpha.into_iter().map(|a| a > 0).collect();
                let padding = (settings.extrude as usize).saturating_add(1).max(2);
                if let Some(path) = strip::strip(&mask, w, h).filter(|_| padding == 2) {
                    geometry = Some(vec![path]);
                } else {
                    let paths = contour::outlines(mask.clone(), w, h, padding);
                    geometry = contour::mesh(&paths,Vec2::new(w as f32,h as f32));
                    if geometry.is_none() {
                        // Retain the run-based mesh if the sweep could not cover the mask.
                        let expanded = expand_outline(mask, w as usize, h as usize, padding);
                        let image = TextureAsset {
                            width: w,
                            height: h,
                            rgba: expanded
                                .into_iter()
                                .flat_map(|b| [0, 0, 0, if b { 255 } else { 0 }])
                                .collect(),
                        };
                        let mut normalized = Sprite::solid(Vec2::ONE, [1.; 4]);
                        normalized.uv = [0., 0., 1., 1.];
                        normalized.pivot = Vec2::ZERO;
                        geometry = Some(
                            CompoundCollider2D::from_sprite_alpha(normalized, &image, 0)?
                                .polygons
                                .into_iter()
                                .map(|p| p.points)
                                .collect(),
                        );
                    }
                }
            }
        }
        Ok(Self {
            identity: crate::object_reference::JsonObjectRef::allocate(),
            sprite,
            rect: settings.rect,
            texture,
            secondary: settings.secondary,
            physics_shapes,
            bones: Default::default(),
            scriptable_objects: Default::default(),
            border_pixels: settings.border,
            geometry,
        })
    }
    /// Returns an independent copy of the ordered records attached to this sprite asset.
    pub fn bones(&self) -> Vec<SpriteBone2D> {
        self.bones.read().unwrap_or_else(|e| e.into_inner()).clone()
    }

    /// Replaces all records for every renderer referencing the same sprite.
    pub fn set_bones(&self, bones: &[SpriteBone2D]) {
        let replacement = bones.to_vec();
        *self.bones.write().unwrap_or_else(|e| e.into_inner()) = replacement;
    }

    pub fn physics_shape_count(&self) -> usize {
        self.physics_shapes.len()
    }
    pub fn physics_shape(&self, index: usize) -> Option<&[Vec2]> {
        self.physics_shapes.get(index).map(Vec::as_slice)
    }
    pub fn copy_physics_shape(&self, index: usize, out: &mut Vec<Vec2>) -> Option<usize> {
        let path = self.physics_shape(index)?;
        out.clear();
        out.extend_from_slice(path);
        Some(out.len())
    }
    pub fn override_physics_shapes(&mut self, paths: Vec<Vec<Vec2>>) -> Result<()> {
        ensure!(
            paths
                .iter()
                .all(|p| p.len() >= 3 && p.iter().all(|v| v.is_finite())),
            "Invalid sprite physics shape"
        );
        self.physics_shapes = paths;
        Ok(())
    }
    pub fn secondary_textures_into(&self, out: &mut [Option<SecondarySpriteTexture2D>]) -> usize {
        let n = out.len().min(self.secondary.len());
        for (dst, src) in out[..n].iter_mut().zip(&self.secondary) {
            *dst = Some(src.clone());
        }
        n
    }
    pub fn override_geometry(&mut self, vertices: &[Vec2], triangles: &[u16]) -> Result<()> {
        let size = Vec2::new(self.rect[2] as f32, self.rect[3] as f32);
        ensure!(
            vertices.len() <= usize::from(u16::MAX) + 1
                && vertices
                    .iter()
                    .all(|p| p.is_finite() && p.cmpge(Vec2::ZERO).all() && p.cmple(size).all()),
            "Invalid sprite mesh coordinates"
        );
        ensure!(
            triangles.len() % 3 == 0 && triangles.iter().all(|i| usize::from(*i) < vertices.len()),
            "Invalid sprite triangles"
        );
        self.geometry = Some(
            triangles
                .chunks_exact(3)
                .map(|t| t.iter().map(|i| vertices[usize::from(*i)] / size).collect())
                .collect(),
        );
        Ok(())
    }
    /// Nine-slice borders are asset metadata until a renderer selects sliced drawing.
    pub fn sliced(&self) -> Option<SpriteSlice2D> {
        let [l, b, r, t] = self.border_pixels;
        let uv = self.sprite.uv;
        let width = (uv[2] - uv[0]) * self.texture.width as f32;
        if width <= 0. {
            return None;
        }
        let world = self.sprite.size.x / width;
        Some(SpriteSlice2D {
            reference_size: self.sprite.size,
            borders: [l * world, r * world, b * world, t * world],
        })
    }
    pub fn attach(&self, world: &mut hecs::World, entity: hecs::Entity) -> Result<()> {
        world.insert(
            entity,
            (
                self.sprite,
                SpriteTexture::Image(self.texture.clone()),
                self.clone(),
            ),
        )?;
        SpriteSecondaryTextures2D::new(self.secondary.clone()).bind(world, entity)?;
        crate::sprite_events::finish_sprite_assignment(world, entity);
        Ok(())
    }
}
// Distance to the nearest visible texel in the four-connected pixel grid.
// Two passes keep the cost independent of extrusion size.
fn expand_outline(mask: Vec<bool>, w: usize, h: usize, radius: usize) -> Vec<bool> {
    let mut distances: Vec<usize> = mask.iter()
        .map(|&solid| if solid { 0 } else { usize::MAX }).collect();
    for i in 0..distances.len() {
        if i % w > 0 { distances[i] = distances[i].min(distances[i - 1].saturating_add(1)); }
        if i >= w { distances[i] = distances[i].min(distances[i - w].saturating_add(1)); }
    }
    for i in (0..distances.len()).rev() {
        if i % w + 1 < w { distances[i] = distances[i].min(distances[i + 1].saturating_add(1)); }
        if i / w + 1 < h { distances[i] = distances[i].min(distances[i + w].saturating_add(1)); }
    }
    distances.into_iter().map(|d| d != usize::MAX && d <= radius).collect()
}

pub(crate) fn alpha_contours(mask: &[bool], w: u32, h: u32, size: Vec2, pivot: Vec2) -> Vec<Vec<Vec2>> {
    let mut edges = std::collections::BTreeSet::new();
    let solid = |x: u32, y: u32| mask[(h - 1 - y) as usize * w as usize + x as usize];
    for y in 0..h {
        for x in 0..w {
            if !solid(x, y) {
                continue;
            }
            if y == 0 || !solid(x, y - 1) {
                edges.insert(((x, y), 0u8));
            }
            if x + 1 == w || !solid(x + 1, y) {
                edges.insert(((x + 1, y), 1));
            }
            if y + 1 == h || !solid(x, y + 1) {
                edges.insert(((x + 1, y + 1), 2));
            }
            if x == 0 || !solid(x - 1, y) {
                edges.insert(((x, y + 1), 3));
            }
        }
    }
    let mut paths = Vec::new();
    while let Some((start, mut dir)) = edges.pop_first() {
        let mut path = vec![];
        let mut p = start;
        let first = dir;
        let mut last;
        loop {
            let (x, y) = p;
            last = dir;
            p = match dir {
                0 => (x + 1, y),
                1 => (x, y + 1),
                2 => (x - 1, y),
                _ => (x, y - 1),
            };
            if p == start {
                break;
            }
            let next = [(dir + 1) % 4, dir, (dir + 3) % 4]
                .into_iter()
                .find(|d| edges.remove(&(p, *d)))
                .expect("Closed pixel boundary");
            if dir != next {
                path.push(p);
            }
            dir = next;
        }
        if first != last {
            path.push(start);
        }
        let points = path
            .into_iter()
            .map(|(x, y)| (Vec2::new(x as f32 / w as f32, y as f32 / h as f32) - pivot) * size)
            .collect();
        paths.push(points);
    }
    paths
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn sprite_bones_round_trip_independently_of_the_renderer_and_rig() -> Result<()> {
        let texture = Arc::new(TextureAsset {
            width: 1,
            height: 1,
            rgba: vec![255; 4],
        });
        let settings = SpriteCreate2D::new([0, 0, 1, 1], Vec2::ZERO);
        let sprite = RuntimeSprite2D::create(texture.clone(), settings.clone())?;
        let unrelated = RuntimeSprite2D::create(texture, settings)?;
        let mut world = hecs::World::new();
        let actor = world.spawn(());
        sprite.attach(&mut world, actor)?;
        let attached = world.get::<&RuntimeSprite2D>(actor)?;
        let bone = SpriteBone2D {
            name: "Fox".into(),
            guid: "loose-id".into(),
            position: [2., 3., -7.],
            rotation: [1., 2., 3., 4.],
            length: -5.,
            parent_id: 17,
            color: [1, 3, 5, 7],
        };
        let expected = vec![
            SpriteBone2D {
                parent_id: -1,
                ..bone.clone()
            },
            bone,
        ];
        sprite.set_bones(&expected);
        let mut copy = attached.bones();
        assert_eq!(copy, expected);
        copy[1].name.clear();
        assert_eq!(attached.bones(), expected);
        assert!(unrelated.bones().is_empty());
        attached.set_bones(&[]);
        assert!(sprite.bones().is_empty());
        Ok(())
    }
    #[test]
    fn tight_mesh_and_fallback_use_separate_alpha_thresholds() -> Result<()> {
        for alpha in [0, 1, 200, 201, 255] {
            let mut image = TextureAsset { width: 32, height: 32, rgba: vec![0; 4096] };
            for y in 8..24 {
                for x in 8..24 { image.set_pixel(x, y, [0,0,0,alpha])?; }
            }
            let image = Arc::new(image);
            for (extrude, low) in [(0,6.), (1,6.), (2,5.), (3,4.), (8,0.)] {
                let mut cfg = SpriteCreate2D::new([0,0,32,32], Vec2::ZERO);
                cfg.mesh_type = SpriteMeshType2D::Tight;
                cfg.pixels_per_unit = 1.;
                cfg.extrude = extrude;
                cfg.fallback_physics = true;
                let asset = RuntimeSprite2D::create(image.clone(), cfg)?;
                assert_eq!(asset.physics_shape_count(), usize::from(alpha > 200));
                if alpha > 200 {
                    let p = asset.physics_shape(0).unwrap();
                    assert_eq!(p.iter().copied().reduce(Vec2::min), Some(Vec2::splat(6.)));
                    assert_eq!(p.iter().copied().reduce(Vec2::max), Some(Vec2::splat(26.)));
                }
                if alpha == 0 { assert!(asset.geometry.is_none()); continue; }
                let mut points = asset.geometry.as_ref().unwrap().iter().flatten().copied();
                assert_eq!(points.clone().reduce(Vec2::min), Some(Vec2::splat(low / 32.)));
                assert_eq!(points.by_ref().reduce(Vec2::max), Some(Vec2::splat(1. - low / 32.)));
            }
        }
        Ok(())
    }

    #[test]
    fn lower_left_rect_pivot_hole_and_independent_physics_shapes() -> Result<()> {
        let mut image = TextureAsset {
            width: 8,
            height: 8,
            rgba: vec![0; 256],
        };
        for y in 4..8 {
            for x in 2..6 {
                if x == 2 || x == 5 || y == 4 || y == 7 {
                    image.rgba[(y * 8 + x) * 4 + 3] = 255;
                }
            }
        }
        let mut cfg = SpriteCreate2D::new([2, 0, 4, 4], Vec2::new(0.25, 0.75));
        cfg.pixels_per_unit = 2.;
        cfg.fallback_physics = true;
        let mut s = RuntimeSprite2D::create(Arc::new(image), cfg)?;
        assert_eq!(s.sprite.uv, [0.25, 0.5, 0.75, 1.]);
        assert_eq!(s.sprite.size, Vec2::splat(2.));
        // Native fallback padding closes a two-pixel hole in a 4x4 sprite.
        assert_eq!(s.physics_shape_count(), 1);
        let ring: Vec<bool> = (0..16).map(|i| ![5, 6, 9, 10].contains(&i)).collect();
        assert_eq!(alpha_contours(&ring, 4, 4, Vec2::ONE, Vec2::ZERO).len(), 2);
        assert!(s.physics_shapes.iter().all(|p| p.len() == 4));
        assert!(s.geometry.is_none());
        assert!(s.override_physics_shapes(vec![vec![]]).is_err());
        assert_eq!(s.physics_shape_count(), 1);
        s.override_physics_shapes(vec![vec![Vec2::ZERO, Vec2::X, Vec2::Y]])?;
        let mut path = vec![Vec2::ONE; 9];
        assert_eq!(s.copy_physics_shape(0, &mut path), Some(3));
        assert_eq!(
            expand_outline(
                vec![false, false, false, false, true, false, false, false, false],
                3,
                3,
                1
            ),
            [false, true, false, true, true, true, false, true, false]
        );
        Ok(())
    }
}
