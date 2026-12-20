use crate::components::Transform;
use glam::Vec2;
use serde::{Deserialize, Serialize};
use std::path::Path;
use std::sync::Arc;

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct SpriteMaterial2D {
    #[serde(skip_serializing_if = "String::is_empty")]
    pub asset: String,
    pub shader: String,
    pub normal_map: String,
    pub unlit: bool,
    pub use_polygon_mesh: bool,
}

impl SpriteMaterial2D {
    pub(crate) fn valid(&self) -> bool {
        let reference = |path: &str, suffix: &str| {
            path.is_empty()
                || (crate::assets::valid_asset_path(path)
                    && std::path::Path::new(path)
                        .extension()
                        .is_some_and(|value| value.eq_ignore_ascii_case(suffix)))
        };
        reference(&self.asset, "rfmaterial")
            && reference(&self.shader, "wgsl")
            && reference(&self.normal_map, "png")
    }

    pub(crate) fn load_asset(root: &Path, asset: &str) -> anyhow::Result<Self> {
        use anyhow::{ensure, Context};
        ensure!(
            crate::assets::valid_asset_path(asset),
            "Invalid material asset path"
        );
        let root = root.canonicalize()?;
        let path = root
            .join(asset)
            .canonicalize()
            .with_context(|| format!("Opening material {asset}"))?;
        ensure!(
            path.starts_with(&root) && path.is_file() && path.metadata()?.len() <= 64 * 1024,
            "Material must be a file of at most 64 KiB inside Assets"
        );
        let material: Self = ron::from_str(&std::fs::read_to_string(path)?)?;
        ensure!(
            material.asset.is_empty() && material.valid(),
            "Invalid material asset contents"
        );
        Ok(material)
    }
}

#[derive(Clone)]
pub(crate) struct SpriteNormal(pub Arc<crate::assets::TextureAsset>);

#[derive(Clone)]
pub(crate) struct SpriteShader {
    pub id: u64,
    pub source: Arc<str>,
}

impl SpriteShader {
    pub(crate) fn new(source: Arc<str>) -> Self {
        use std::hash::{DefaultHasher, Hash, Hasher};
        let mut hash = DefaultHasher::new();
        source.hash(&mut hash);
        Self {
            id: hash.finish(),
            source,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ShadowCaster2D {
    pub size: Vec2,
    pub opacity: f32,
    pub use_polygon: bool,
}

impl Default for ShadowCaster2D {
    fn default() -> Self {
        Self {
            size: Vec2::ONE,
            opacity: 1.0,
            use_polygon: false,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct CompositeShadow2D {
    pub opacity: f32,
}

impl Default for CompositeShadow2D {
    fn default() -> Self {
        Self { opacity: 1.0 }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct CameraRenderSettings2D {
    pub lighting: bool,
    pub color_grading: bool,
    pub bloom: f32,
    pub bloom_threshold: f32,
    pub bloom_radius: f32,
}

impl Default for CameraRenderSettings2D {
    fn default() -> Self {
        Self {
            lighting: true,
            color_grading: true,
            bloom: 0.0,
            bloom_threshold: 0.6,
            bloom_radius: 6.0,
        }
    }
}

impl CameraRenderSettings2D {
    pub(crate) fn valid(self) -> bool {
        (0.0..=4.0).contains(&self.bloom)
            && (0.0..=1.0).contains(&self.bloom_threshold)
            && (1.0..=64.0).contains(&self.bloom_radius)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ColorVolume2D {
    pub global: bool,
    pub radius: f32,
    pub exposure: f32,
    pub saturation: f32,
    pub weight: f32,
}

impl Default for ColorVolume2D {
    fn default() -> Self {
        Self {
            global: true,
            radius: 6.0,
            exposure: 0.0,
            saturation: 1.0,
            weight: 1.0,
        }
    }
}

pub(crate) struct ShadowGroups2D(pub Vec<hecs::Entity>);

pub(crate) fn grade(world: &hecs::World, target: Vec2) -> [f32; 2] {
    let mut exposure = 0.0_f32;
    let mut saturation = 1.0_f32;
    for (_, (transform, volume)) in world.query::<(&Transform, &ColorVolume2D)>().iter() {
        let falloff = if volume.global {
            1.0
        } else {
            (1.0 - target.distance(transform.position.truncate()) / volume.radius).clamp(0.0, 1.0)
        };
        let weight = volume.weight * falloff;
        exposure += volume.exposure * weight;
        saturation *= 1.0 + (volume.saturation - 1.0) * weight;
    }
    [
        2.0_f32.powf(exposure.clamp(-8.0, 8.0)),
        saturation.clamp(0.0, 4.0),
    ]
}
