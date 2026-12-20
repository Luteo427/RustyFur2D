pub mod editable_texture;
pub mod runtime_sprite;
pub mod resources;
mod sprite_ids;

use anyhow::{Context, ensure};
use serde::{Deserialize, Serialize};
use std::{
    collections::HashMap,
    path::{Path, PathBuf},
    sync::Arc,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct TextureHandle(usize);
#[derive(Clone)]
pub struct TextureAsset {
    pub width: u32,
    pub height: u32,
    pub rgba: Vec<u8>,
}
impl TextureAsset {
    /// CPU-side RGBA8 pixels; (0,0) is the upper-left texel.
    pub fn get_pixel(&self, x: u32, y: u32) -> Option<[u8; 4]> {
        self.rgba.get(self.pixel_range(x, y)?)?.try_into().ok()
    }

    /// Bilinear sampling in normalized UVs, clamped to the image edges.
    /// Texel centers are at ((x + 0.5)/width, (y + 0.5)/height).
    pub fn get_pixel_bilinear(&self, uv: glam::Vec2) -> Option<[f32; 4]> {
        if self.width == 0 || self.height == 0 || !uv.is_finite() {
            return None;
        }
        let size = glam::Vec2::new(self.width as f32, self.height as f32);
        let point = (uv.clamp(glam::Vec2::ZERO, glam::Vec2::ONE) * size - glam::Vec2::splat(0.5))
            .clamp(glam::Vec2::ZERO, size - glam::Vec2::ONE);
        let x = (point.x as u32).min(self.width - 1);
        let y = (point.y as u32).min(self.height - 1);
        let next_x = x.saturating_add(1).min(self.width - 1);
        let next_y = y.saturating_add(1).min(self.height - 1);
        let pixel = |x, y| {
            self.get_pixel(x, y)
                .map(|p| glam::Vec4::from_array(p.map(|b| b as f32 / 255.0)))
        };
        let top = pixel(x, y)?.lerp(pixel(next_x, y)?, point.x.fract());
        let bottom = pixel(x, next_y)?.lerp(pixel(next_x, next_y)?, point.x.fract());
        Some(top.lerp(bottom, point.y.fract()).to_array())
    }

    pub fn set_pixel(&mut self, x: u32, y: u32, color: [u8; 4]) -> anyhow::Result<()> {
        let range = self.pixel_range(x, y).context("Pixel outside texture")?;
        self.rgba
            .get_mut(range)
            .context("Incomplete RGBA8 texture")?
            .copy_from_slice(&color);
        Ok(())
    }

    /// Reads a rectangle in top-to-bottom row order from the base RGBA8 level.
    pub fn get_pixels32(&self, origin: [u32; 2], size: [u32; 2]) -> anyhow::Result<Vec<[u8; 4]>> {
        let rows = self.pixel_rows(origin, size)?;
        let mut result = Vec::new();
        for row in rows {
            result.extend(
                self.rgba[row]
                    .chunks_exact(4)
                    .map(|p| [p[0], p[1], p[2], p[3]]),
            );
        }
        Ok(result)
    }

    pub fn set_pixels32(
        &mut self,
        origin: [u32; 2],
        size: [u32; 2],
        pixels: &[[u8; 4]],
    ) -> anyhow::Result<()> {
        let rows = self.pixel_rows(origin, size)?;
        ensure!(
            pixels.len() == size[0] as usize * size[1] as usize,
            "Pixel count mismatch"
        );
        if size[0] == 0 {
            return Ok(());
        }
        for (row, data) in rows.zip(pixels.chunks_exact(size[0] as usize)) {
            self.rgba[row].copy_from_slice(bytemuck::cast_slice(data));
        }
        Ok(())
    }

    fn pixel_rows(
        &self,
        [x, y]: [u32; 2],
        [w, h]: [u32; 2],
    ) -> anyhow::Result<impl Iterator<Item = std::ops::Range<usize>> + use<>> {
        ensure!(
            x <= self.width && y <= self.height && w <= self.width - x && h <= self.height - y,
            "Pixel rectangle outside texture"
        );
        let width = self.width as usize;
        ensure!(
            width
                .checked_mul(self.height as usize)
                .and_then(|n| n.checked_mul(4))
                == Some(self.rgba.len()),
            "Invalid RGBA8 storage"
        );
        Ok((y..y + h).map(move |row| {
            let start = (row as usize * width + x as usize) * 4;
            start..start + w as usize * 4
        }))
    }

    fn pixel_range(&self, x: u32, y: u32) -> Option<std::ops::Range<usize>> {
        if x >= self.width || y >= self.height {
            return None;
        }
        let offset = (y as usize)
            .checked_mul(self.width as usize)?
            .checked_add(x as usize)?
            .checked_mul(4)?;
        Some(offset..offset.checked_add(4)?)
    }

    /// Replaces the base mip level atomically after checking the byte count.
    pub fn set_pixel_data(&mut self, rgba: &[u8]) -> anyhow::Result<()> {
        let bytes = (self.width as usize)
            .checked_mul(self.height as usize)
            .and_then(|n| n.checked_mul(4));
        ensure!(
            bytes == Some(rgba.len()),
            "RGBA8 size does not match texture dimensions"
        );
        self.rgba.clear();
        self.rgba.extend_from_slice(rgba);
        Ok(())
    }

    pub fn load(path: impl AsRef<Path>) -> anyhow::Result<Self> {
        let path = path.as_ref();
        let image = image::open(path)
            .with_context(|| format!("Loading {}", path.display()))?
            .to_rgba8();
        Ok(Self {
            width: image.width(),
            height: image.height(),
            rgba: image.into_raw(),
        })
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct SpriteImageId([u8; 16]);

/// An Assets-relative PNG reference. Older scenes serialized just the path.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(untagged)]
pub enum SpriteImage {
    Tracked { id: SpriteImageId, path: String },
    Legacy(String),
}

impl SpriteImage {
    pub fn from_asset_path(root: &Path, path: &Path) -> anyhow::Result<Self> {
        let image = Self::Legacy(relative_asset_path(root, path)?);
        image.validate()?;
        Ok(image)
    }

    pub fn as_str(&self) -> &str {
        match self {
            Self::Tracked { path, .. } | Self::Legacy(path) => path,
        }
    }

    pub fn validate(&self) -> anyhow::Result<()> {
        let path = self.as_str();
        ensure!(
            valid_asset_path(path) && sprite_ids::is_png(Path::new(path)),
            "Invalid sprite path: expect a PNG relative to Assets"
        );
        Ok(())
    }
}

pub(crate) fn relative_asset_path(root: &Path, path: &Path) -> anyhow::Result<String> {
    let relative = path
        .strip_prefix(root)
        .context("Choose a file inside Assets")?;
    let names = relative
        .components()
        .map(|component| match component {
            std::path::Component::Normal(name) => {
                name.to_str().context("Asset filename must be UTF-8")
            }
            _ => anyhow::bail!("Expected a path inside Assets"),
        })
        .collect::<anyhow::Result<Vec<_>>>()?;
    Ok(names.join("/"))
}

pub(crate) fn valid_asset_path(path: &str) -> bool {
    path.split('/').all(|part| {
        !part.is_empty() && part != "." && part != ".." && !part.contains(['\\', ':', '\0'])
    })
}

pub(crate) fn is_sprite_sidecar(path: &Path) -> bool {
    sprite_ids::is_sidecar(path)
}

pub(crate) fn validate_sprite_import(root: &Path, stage: &Path) -> anyhow::Result<()> {
    sprite_ids::SpriteIndex::validate_import(root, stage)
}

pub(crate) fn move_sprite_file(
    source: &Path,
    target: &Path,
    legacy_root: Option<&Path>,
) -> anyhow::Result<()> {
    use std::fs;
    let from_meta = sprite_ids::sidecar(source);
    let to_meta = sprite_ids::sidecar(target);
    ensure!(
        !target.try_exists()? && !to_meta.try_exists()?,
        "Destination or its texture metadata already exists"
    );
    if let Some(root) = legacy_root {
        let old_name = SpriteImage::from_asset_path(root, source)?;
        sprite_ids::remember_path(source, old_name.as_str())?;
    }
    let has_meta = from_meta.try_exists()?;
    fs::rename(source, target).with_context(|| format!("Moving {}", source.display()))?;
    if has_meta {
        if let Err(error) = fs::rename(&from_meta, &to_meta) {
            fs::rename(target, source).with_context(|| {
                format!(
                    "Moving sprite metadata failed ({error}); could not restore the PNG from {}",
                    target.display()
                )
            })?;
            return Err(error).context("Moving sprite metadata");
        }
    }
    Ok(())
}

/// The texture that the renderer should bind for a sprite.
#[derive(Clone)]
pub enum SpriteTexture {
    Image(Arc<TextureAsset>),
    Mipmapped(Arc<SpriteMipLevels>),
    Missing,
}

pub struct SpriteMipLevels {
    base: Arc<TextureAsset>,
    levels: Vec<TextureAsset>,
    hdr_levels: Option<FloatMipLevels>,
}

pub(crate) struct FloatMipLevels {
    pub(crate) full_precision: bool,
    pub(crate) bytes: Vec<Vec<u8>>,
}

impl SpriteTexture {
    pub fn image(&self) -> Option<&TextureAsset> {
        self.image_arc().map(AsRef::as_ref)
    }
    pub(crate) fn image_arc(&self) -> Option<&Arc<TextureAsset>> {
        match self {
            Self::Image(image) => Some(image),
            Self::Mipmapped(chain) => Some(&chain.base),
            Self::Missing => None,
        }
    }
    pub(crate) fn hdr_levels(&self) -> Option<&FloatMipLevels> {
        match self {
            Self::Mipmapped(chain) => chain.hdr_levels.as_ref(),
            _ => None,
        }
    }
    pub fn mip_levels(&self) -> &[TextureAsset] {
        match self {
            Self::Mipmapped(chain) => &chain.levels,
            _ => &[],
        }
    }
    /// Edits only this sprite. The renderer uploads the new pixels on its next sync.
    pub fn image_mut(&mut self) -> Option<&mut TextureAsset> {
        match self {
            Self::Mipmapped(chain) => {
                let base = Arc::new((*chain.base).clone());
                *self = Self::Image(base);
                self.image_mut()
            }
            Self::Image(image) => Some(Arc::make_mut(image)),
            Self::Missing => None,
        }
    }
}

#[derive(Default)]
pub struct Assets {
    textures: Vec<Arc<TextureAsset>>,
    paths: HashMap<PathBuf, TextureHandle>,
    sprite_index: Option<(PathBuf, sprite_ids::SpriteIndex)>,
}
impl Assets {
    pub fn load_texture(&mut self, path: impl AsRef<Path>) -> anyhow::Result<TextureHandle> {
        let path = path
            .as_ref()
            .canonicalize()
            .context("Texture path is unavailable")?;
        if let Some(handle) = self.paths.get(&path) {
            return Ok(*handle);
        }
        let asset = TextureAsset::load(&path)?;
        let handle = TextureHandle(self.textures.len());
        self.textures.push(Arc::new(asset));
        self.paths.insert(path, handle);
        Ok(handle)
    }
    pub fn sprite_texture(
        &mut self,
        root: &Path,
        image: &SpriteImage,
    ) -> anyhow::Result<Arc<TextureAsset>> {
        let path = self.resolve_sprite_path(root, image)?;
        let handle = self.load_texture(path)?;
        Ok(self.textures[handle.0].clone())
    }

    pub fn register_sprite(
        &mut self,
        root: &Path,
        path: &Path,
    ) -> anyhow::Result<(SpriteImage, Arc<TextureAsset>)> {
        let root = root
            .canonicalize()
            .context("Assets folder is unavailable")?;
        let canonical = path.canonicalize().context("Sprite image is unavailable")?;
        let legacy = SpriteImage::from_asset_path(&root, &canonical)?;
        let texture = self.load_texture(&canonical)?;
        let (id, changed) = sprite_ids::remember_path(&canonical, legacy.as_str())?;
        if changed {
            self.sprite_index = None;
        }
        let image = SpriteImage::Tracked {
            id,
            path: legacy.as_str().to_owned(),
        };
        self.resolve_sprite_path(&root, &image)?;
        Ok((image, self.textures[texture.0].clone()))
    }

    /// Optional authored local-space paths for a particular UV rectangle of a PNG.
    pub fn sprite_physics_shapes(
        &mut self,
        root: &Path,
        image: &SpriteImage,
        uv: [f32; 4],
    ) -> anyhow::Result<Option<Vec<crate::components::PolygonCollider2D>>> {
        sprite_ids::physics_shapes(&self.resolve_sprite_path(root, image)?, uv)
    }
    pub fn override_sprite_physics_shapes(
        &mut self,
        root: &Path,
        image: &SpriteImage,
        uv: [f32; 4],
        paths: Option<Vec<crate::components::PolygonCollider2D>>,
    ) -> anyhow::Result<()> {
        sprite_ids::set_physics_shapes(
            &self.resolve_sprite_path(root, image)?,
            image.as_str(),
            uv,
            paths,
        )
    }
    pub fn collider_from_sprite(
        &mut self,
        root: &Path,
        image: &SpriteImage,
        sprite: crate::components::Sprite,
        alpha: u8,
    ) -> anyhow::Result<crate::object_components::CompoundCollider2D> {
        if let Some(polygons) = self.sprite_physics_shapes(root, image, sprite.uv)? {
            return Ok(crate::object_components::CompoundCollider2D {
                polygons,
                ..Default::default()
            });
        }
        let texture = self.sprite_texture(root, image)?;
        crate::object_components::CompoundCollider2D::from_sprite_alpha(sprite, &texture, alpha)
    }

    pub fn sprite_attachments(
        &mut self,
        root: &Path,
        image: &SpriteImage,
    ) -> anyhow::Result<Vec<String>> {
        sprite_ids::attachments(&self.resolve_sprite_path(root, image)?)
    }

    /// Edit ordered project-relative resource references in the PNG's persistent metadata.
    pub fn edit_sprite_attachments<T>(
        &mut self,
        root: &Path,
        image: &SpriteImage,
        edit: impl FnOnce(&mut Vec<String>) -> anyhow::Result<T>,
    ) -> anyhow::Result<T> {
        let path = self.resolve_sprite_path(root, image)?;
        sprite_ids::edit_attachments(&path, image.as_str(), edit)
    }
    pub fn resolve_sprite_path(
        &mut self,
        root: &Path,
        image: &SpriteImage,
    ) -> anyhow::Result<PathBuf> {
        image.validate()?;
        let root = root
            .canonicalize()
            .context("Assets folder is unavailable")?;
        let (path, legacy_alias) = match image {
            SpriteImage::Legacy(path) => match root.join(path).canonicalize() {
                Ok(current) => (current, false),
                Err(error) if error.kind() == std::io::ErrorKind::NotFound => (
                    self.index(&root)?
                        .by_legacy_path(path)?
                        .map(Path::to_owned)
                        .with_context(|| format!("Missing sprite image {path}"))?,
                    true,
                ),
                Err(error) => {
                    return Err(error).with_context(|| format!("Resolving sprite image {path}"));
                }
            },
            SpriteImage::Tracked { id, path } => (
                self.index(&root)?
                    .by_id(*id)?
                    .map(Path::to_owned)
                    .with_context(|| format!("Missing sprite image {path} (asset ID not found)"))?,
                false,
            ),
        };
        let path = path
            .canonicalize()
            .with_context(|| format!("Resolving {}", path.display()))?;
        ensure!(
            path.is_file() && path.starts_with(&root),
            "Sprite image is outside Assets or unavailable"
        );
        match image {
            SpriteImage::Tracked { id, .. } => ensure!(
                sprite_ids::read_id(&path)? == Some(*id),
                "Sprite metadata changed at {}; refresh Assets",
                path.display()
            ),
            SpriteImage::Legacy(name) if legacy_alias => ensure!(
                sprite_ids::has_legacy_path(&path, name)?,
                "Sprite metadata changed at {}; refresh Assets",
                path.display()
            ),
            SpriteImage::Legacy(_) => {}
        }
        Ok(path)
    }

    pub(crate) fn read_sprite_reference(root: &Path, path: &Path) -> anyhow::Result<SpriteImage> {
        let legacy = SpriteImage::from_asset_path(root, path)?;
        Ok(match sprite_ids::read_id(path)? {
            Some(id) => SpriteImage::Tracked {
                id,
                path: legacy.as_str().to_owned(),
            },
            None => legacy,
        })
    }

    fn index(&mut self, root: &Path) -> anyhow::Result<&sprite_ids::SpriteIndex> {
        if self
            .sprite_index
            .as_ref()
            .is_none_or(|(cached, _)| cached != root)
        {
            self.sprite_index = Some((root.to_owned(), sprite_ids::SpriteIndex::scan(root)?));
        }
        Ok(&self
            .sprite_index
            .as_ref()
            .expect("Sprite index initialized")
            .1)
    }

    pub fn texture(&self, handle: TextureHandle) -> &TextureAsset {
        &self.textures[handle.0]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tracked_id_follows_a_png_moved_outside_the_editor_and_survives_a_scene_round_trip()
    -> anyhow::Result<()> {
        let root = tempfile::tempdir()?;
        let old = root.path().join("Original.png");
        image::RgbaImage::from_pixel(3, 2, image::Rgba([9, 18, 27, 255])).save(&old)?;
        let mut assets = Assets::default();
        let (tracked, first) = assets.register_sprite(root.path(), &old)?;
        let encoded = ron::to_string(&tracked)?;
        assert_eq!(ron::from_str::<SpriteImage>(&encoded)?, tracked);
        assert_eq!(
            ron::from_str::<SpriteImage>("\x22Original.png\x22")?,
            SpriteImage::Legacy("Original.png".into())
        );

        let folder = root.path().join("Sprites");
        std::fs::create_dir(&folder)?;
        let moved = folder.join("New.png");
        std::fs::rename(&old, &moved)?;
        std::fs::rename(sprite_ids::sidecar(&old), sprite_ids::sidecar(&moved))?;
        let mut refreshed = Assets::default();
        assert_eq!(
            refreshed.resolve_sprite_path(root.path(), &tracked)?,
            moved.canonicalize()?
        );
        let legacy = SpriteImage::Legacy("Original.png".into());
        assert_eq!(
            refreshed.resolve_sprite_path(root.path(), &legacy)?,
            moved.canonicalize()?
        );
        assert_eq!(
            refreshed.sprite_texture(root.path(), &tracked)?.rgba,
            first.rgba
        );
        Ok(())
    }

    #[test]
    fn duplicate_sprite_ids_and_stale_replaced_sidecars_are_rejected() -> anyhow::Result<()> {
        let root = tempfile::tempdir()?;
        let original = root.path().join("Original.png");
        let copy = root.path().join("Copy.png");
        image::RgbaImage::from_pixel(2, 2, image::Rgba([3, 7, 9, 255])).save(&original)?;
        let mut assets = Assets::default();
        let (tracked, _) = assets.register_sprite(root.path(), &original)?;
        std::fs::copy(&original, &copy)?;
        std::fs::copy(sprite_ids::sidecar(&original), sprite_ids::sidecar(&copy))?;
        assert!(
            format!(
                "{:#}",
                Assets::default()
                    .resolve_sprite_path(root.path(), &tracked)
                    .unwrap_err()
            )
            .contains("same sprite ID")
        );
        std::fs::remove_file(sprite_ids::sidecar(&original))?;
        let (replacement, _) = Assets::default().register_sprite(root.path(), &original)?;
        assert_ne!(tracked, replacement);
        assert!(assets.resolve_sprite_path(root.path(), &tracked).is_err());
        assert_eq!(
            Assets::default().resolve_sprite_path(root.path(), &tracked)?,
            copy.canonicalize()?
        );
        Ok(())
    }
}

#[cfg(test)]
mod pixel_tests {
    use super::*;
    #[test]
    fn texture_edits_are_isolated_and_sampling_clamps_texels() -> anyhow::Result<()> {
        let asset = Arc::new(TextureAsset {
            width: 2,
            height: 1,
            rgba: vec![0; 8],
        });
        let mut sprite = SpriteTexture::Image(asset.clone());
        let img = sprite.image_mut().unwrap();
        img.set_pixel(1, 0, [255; 4])?;
        assert_eq!(asset.get_pixel(1, 0), Some([0; 4]));
        assert_eq!(
            img.get_pixel_bilinear(glam::Vec2::splat(0.5)),
            Some([0.5; 4])
        );
        assert_eq!(
            img.get_pixel_bilinear(glam::Vec2::splat(2.0)),
            Some([1.0; 4])
        );
        assert!(img.set_pixel_data(&[127; 7]).is_err());
        assert!(img.set_pixel(2, 0, [0; 4]).is_err());
        Ok(())
    }
}

#[cfg(test)]
mod rect_pixel_tests {
    use super::*;
    #[test]
    fn subrectangle_writes_validate_before_mutation() -> anyhow::Result<()> {
        let mut image = TextureAsset {
            width: 3,
            height: 2,
            rgba: vec![0; 24],
        };
        let colors = [[10; 4], [20; 4], [30; 4], [40; 4]];
        image.set_pixels32([1, 0], [2, 2], &colors)?;
        assert_eq!(image.get_pixels32([1, 0], [2, 2])?, colors);
        assert!(image.set_pixels32([1, 0], [2, 2], &colors[..2]).is_err());
        assert_eq!(image.get_pixel(0, 1), Some([0; 4]));
        assert!(image.get_pixels32([2, 0], [2, 2]).is_err());
        Ok(())
    }
}
