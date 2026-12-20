use crate::animation::{AnimationPlayer2D, Animator2D};
use crate::assets::{Assets, SpriteImage, SpriteTexture};
use crate::audio::{AudioListener2D, AudioPlayback2D, AudioSource2D};
use crate::components::{
    CapsuleCollider2D, CircleCollider2D, Collider2D, ConstantForce2D, EdgeCollider2D, Light2D,
    PlatformEffector2D, PolygonCollider2D, Rigidbody2D, Sprite, Transform, TriggerZone2D, Velocity,
};
use crate::object_components::{
    ObjectComponent, ObjectComponentKind,
};
use crate::prefab::PrefabId;
use crate::sprite_library::{SpriteLibrary2D, SpriteLibraryBinding, SpriteResolver2D};
use crate::tiles::{Grid2D, Tilemap2D};
use anyhow::Context;
use serde::{Deserialize, Serialize};
use std::path::Path;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Scene {
    pub objects: Vec<SceneObject>,
}

/// A scene parsed and validated away from the render thread.
pub struct SceneLoad(std::thread::JoinHandle<anyhow::Result<Scene>>);

impl SceneLoad {
    pub fn start(path: std::path::PathBuf) -> anyhow::Result<Self> {
        let worker = std::thread::Builder::new()
            .name("scene-loader".into())
            .spawn(move || Scene::load(path))?;
        Ok(Self(worker))
    }

    pub fn is_finished(&self) -> bool {
        self.0.is_finished()
    }

    /// Waits for a load to complete. Frame loops can call `is_finished` first.
    pub fn finish(self) -> anyhow::Result<Scene> {
        self.0
            .join()
            .map_err(|_| anyhow::anyhow!("Scene loader stopped unexpectedly"))?
    }
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, Default)]
pub enum ObjectKind {
    #[serde(alias = "Cube")]
    Empty,
    #[default]
    Sprite,
    Camera {
        height: f32,
    },
}
fn active_default() -> bool {
    true
}

fn is_false(value: &bool) -> bool {
    !*value
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct SceneObject {
    #[serde(default)]
    pub kind: ObjectKind,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub camera: Option<f32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pixel_perfect: Option<u16>,
    #[serde(default = "active_default")]
    pub active: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub animation: Option<crate::components::Animation>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub animator: Option<Animator2D>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub parent: Option<usize>,
    pub name: String,
    /// Named binary assets baked into this object by scene authoring or build tools.
    #[serde(default, skip_serializing_if = "std::collections::BTreeMap::is_empty")]
    pub embedded_assets: std::collections::BTreeMap<String, Vec<u8>>,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub tag: String,
    pub transform: Transform,
    pub sprite: Sprite,
    pub collider: Option<Collider2D>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub circle_collider: Option<CircleCollider2D>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub capsule_collider: Option<CapsuleCollider2D>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub polygon_collider: Option<PolygonCollider2D>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub edge_collider: Option<EdgeCollider2D>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub platform_effector: Option<PlatformEffector2D>,
    #[serde(default, skip_serializing_if = "is_false")]
    pub trigger_zone: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub prefab_source: Option<PrefabId>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub prefab_origin: Option<Box<Scene>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sprite_image: Option<SpriteImage>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub audio_source: Option<AudioSource2D>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub audio_listener: Option<AudioListener2D>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub grid: Option<Grid2D>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tilemap: Option<Tilemap2D>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub body: Option<Rigidbody2D>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub force: Option<ConstantForce2D>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub collision_settings: Option<crate::physics::CollisionSettings2D>,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub physics_material: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub rust_scripts: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub material: Option<crate::render_components::SpriteMaterial2D>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub light: Option<Light2D>,
    #[serde(default,skip_serializing_if="Option::is_none")]
    pub light_targets:Option<crate::components::LightTargets2D>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sprite_library: Option<SpriteLibrary2D>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sprite_resolver: Option<SpriteResolver2D>,
    #[serde(
        default,
        skip_serializing_if = "Vec::is_empty",
        deserialize_with = "crate::object_components::deserialize_scene_components"
    )]
    pub components: Vec<ObjectComponent>,
}
impl SceneObject {
    pub(crate) fn remap_grid_targets(&mut self, map: impl Fn(usize) -> Option<usize>) {
        if let Some(tilemap) = &mut self.tilemap {
            tilemap.information.remap_scene_indices(&map);
        }
        for component in &mut self.components {
            if let ObjectComponent::GridInformation(grid) = component {
                grid.1.remap_scene_indices(&map);
            }
        }
    }

    pub fn has_collision_geometry(&self) -> bool {
        self.collider.is_some()
            || self.circle_collider.is_some()
            || self.capsule_collider.is_some()
            || self.polygon_collider.is_some()
            || self.edge_collider.is_some()
            || self.tilemap.as_ref().is_some_and(|map| map.collider)
            || self.components.iter().any(|component| {
                matches!(
                    component,
                    ObjectComponent::CustomCollider2D(_) | ObjectComponent::CompositeCollider2D(_)
                )
            })
    }

    pub fn camera_height(&self) -> Option<f32> {
        self.camera.or(match self.kind {
            ObjectKind::Camera { height } => Some(height),
            _ => None,
        })
    }

    pub(crate) fn set_camera_height(&mut self, height: Option<f32>) {
        if matches!(self.kind, ObjectKind::Camera { .. }) {
            self.kind = ObjectKind::Empty;
        }
        self.camera = height;
        if height.is_none() {
            self.pixel_perfect = None;
        }
    }
}

impl Scene {
    pub fn active_in_hierarchy(&self, index: usize) -> bool {
        let mut current = Some(index);
        while let Some(i) = current {
            let o = &self.objects[i];
            if !o.active {
                return false;
            }
            current = o.parent;
        }
        true
    }
    pub fn sprite_library_owner(&self, index: usize) -> Option<usize> {
        let mut node = Some(index);
        while let Some(i) = node {
            let object = self.objects.get(i)?;
            if object.sprite_library.is_some() {
                return Some(i);
            }
            node = object.parent;
        }
        None
    }

    pub fn tile_grid(&self, index: usize) -> Grid2D {
        let mut node = Some(index);
        while let Some(i) = node {
            let object = &self.objects[i];
            if let Some(grid) = object.grid {
                return grid;
            }
            node = object.parent;
        }
        Grid2D::default()
    }

    pub(crate) fn descends_from(&self, index: usize, parent: usize) -> bool {
        let mut ancestor = self.objects[index].parent;
        while let Some(i) = ancestor {
            if i == parent {
                return true;
            }
            ancestor = self.objects[i].parent;
        }
        false
    }
    pub(crate) fn append_scene(&mut self, other: Scene) -> usize {
        let start = self.objects.len();
        self.objects.extend(other.objects.into_iter().map(|mut o| {
            o.remap_grid_targets(|i| i.checked_add(start));
            o.parent = o.parent.map(|i| i + start);
            o
        }));
        start
    }
    pub(crate) fn subset(&self, indices: &[usize]) -> Scene {
        let mut map = vec![None; self.objects.len()];
        for (new, &old) in indices.iter().enumerate() {
            map[old] = Some(new);
        }
        Scene {
            objects: indices
                .iter()
                .map(|&i| {
                    let mut o = self.objects[i].clone();
                    o.remap_grid_targets(|index| map.get(index).copied().flatten());
                    o.parent = o.parent.and_then(|p| map[p]);
                    o
                })
                .collect(),
        }
    }
    pub(crate) fn branch(&self, index: usize) -> Scene {
        let indices = std::iter::once(index)
            .chain((0..self.objects.len()).filter(|&i| self.descends_from(i, index)))
            .collect::<Vec<_>>();
        self.subset(&indices)
    }
    pub(crate) fn move_children(&mut self, index: usize, before: Transform) {
        let after = self.objects[index].transform;
        if before == after {
            return;
        }
        let delta = after.matrix() * before.matrix().inverse();
        for i in 0..self.objects.len() {
            if self.descends_from(i, index) {
                let t = &mut self.objects[i].transform;
                t.position = delta.transform_point3(t.position);
                t.rotation = (after.rotation * before.rotation.inverse() * t.rotation).normalize();
                t.scale *= after.scale / before.scale;
            }
        }
    }

    pub(crate) fn transform_branches(
        &mut self,
        roots: &[usize],
        pivot: Transform,
        target: Transform,
    ) {
        if pivot == target {
            return;
        }
        let matrix = target.matrix() * pivot.matrix().inverse();
        let rotation = target.rotation * pivot.rotation.inverse();
        let scale = target.scale / pivot.scale;
        for index in 0..self.objects.len() {
            if roots
                .iter()
                .any(|&root| index == root || self.descends_from(index, root))
            {
                let current = &mut self.objects[index].transform;
                current.position = matrix.transform_point3(current.position);
                current.rotation = (rotation * current.rotation).normalize();
                current.scale *= scale;
            }
        }
    }
    pub fn load(path: impl AsRef<Path>) -> anyhow::Result<Self> {
        let text = std::fs::read_to_string(path.as_ref()).context("Reading scene")?;
        let scene: Self = ron::from_str(&text).context("Parsing RON scene")?;
        scene.validate()?;
        Ok(scene)
    }
    pub fn validate(&self) -> anyhow::Result<()> {
        for index in 0..self.objects.len() {
            let mut parent = self.objects[index].parent;
            let mut count = 0;
            while let Some(i) = parent {
                anyhow::ensure!(
                    i < self.objects.len() && count < self.objects.len(),
                    "Invalid or cyclic object hierarchy"
                );
                parent = self.objects[i].parent;
                count += 1;
            }
        }
        anyhow::ensure!(
            self.objects
                .iter()
                .filter(|o| o.light.is_some_and(|l| !l.global))
                .count()
                <= Light2D::MAX_POINTS,
            "Too many Point Light 2D components"
        );
        for o in &self.objects {
            anyhow::ensure!(
                o.tag.len() <= 64 && o.tag.trim() == o.tag && !o.tag.chars().any(char::is_control),
                "Invalid tag for {}",
                o.name
            );
            let mut kinds = std::collections::HashSet::new();
            for component in &o.components {
                anyhow::ensure!(
                    kinds.insert(component.kind()),
                    "Duplicate component on '{}'",
                    o.name
                );
                component.validate()?;
            }
            if let Some(library) = &o.sprite_library {
                library.validate()?;
            }
            if let Some(targets)=&o.light_targets {targets.validate()?;}
            if let Some(light) = o.light {
                light.validate()?;
            }
            anyhow::ensure!(
                !o.tilemap.as_ref().is_some_and(|map|map.collider)
                    || o.body.is_none_or(|body|body.body_type!=crate::components::BodyType2D::Dynamic),
                "Tilemap Collider 2D requires a static or kinematic body"
            );
            if let Some(body) = o.body {
                body.validate()?;
            }
            if let Some(settings) = o.collision_settings {
                settings.validate()?;
            }
            anyhow::ensure!(
                o.physics_material.is_empty()
                    || crate::physics::PhysicsMaterial2D::valid_path(&o.physics_material),
                "Invalid physics material for {}",
                o.name
            );
            anyhow::ensure!(
                o.material
                    .as_ref()
                    .is_none_or(crate::render_components::SpriteMaterial2D::valid),
                "Invalid sprite material on {}",
                o.name
            );
            let mut scripts = std::collections::BTreeSet::new();
            anyhow::ensure!(
                o.rust_scripts
                    .iter()
                    .all(|path| crate::scripting::valid_script(path) && scripts.insert(path)),
                "Bad or duplicate script on {}",
                o.name
            );
            if let Some(force) = o.force {
                anyhow::ensure!(force.force.is_finite(), "Invalid Constant Force 2D");
            }
            if let Some(grid) = o.grid {
                grid.validate()?;
            }
            if let Some(tilemap) = &o.tilemap {
                tilemap.validate()?;
            }
            if let Some(height) = o.camera_height() {
                anyhow::ensure!(height.is_finite() && height > 0., "Invalid camera height");
            }
            if let Some(ppu) = o.pixel_perfect {
                anyhow::ensure!(
                    o.camera_height().is_some() && (1..=512).contains(&ppu),
                    "Pixel Perfect Camera requires a camera and 1 to 512 pixels per unit"
                );
            }
            if let Some(clip) = &o.animation {
                clip.validate_clip()
                    .with_context(|| format!("Animation on {}", o.name))?;
            }
            if let Some(animator) = &o.animator {
                anyhow::ensure!(
                    o.animation.is_none(),
                    "Object {} has two animation controllers",
                    o.name
                );
                animator
                    .validate()
                    .with_context(|| format!("Animator on {}", o.name))?;
            }
            anyhow::ensure!(
                o.transform.position.is_finite()
                    && o.transform.scale.is_finite()
                    && o.transform.scale.truncate().abs().min_element() > 0.0001
                    && o.transform.scale.z == 1.0
                    && o.transform.rotation.is_finite()
                    && o.transform.rotation.x == 0.0
                    && o.transform.rotation.y == 0.0
                    && (o.transform.rotation.length_squared() - 1.0).abs() < 0.001,
                "Invalid transform: {}",
                o.name
            );
            anyhow::ensure!(
                o.sprite
                    .tint
                    .iter()
                    .all(|v| v.is_finite() && (0.0..=1.0).contains(v))
                    && o.sprite
                        .uv
                        .iter()
                        .all(|v| v.is_finite() && (0.0..=1.0).contains(v)),
                "Invalid sprite color or UV: {}",
                o.name
            );
            anyhow::ensure!(
                o.sprite.size.is_finite() && o.sprite.size.min_element() > 0.0,
                "Invalid sprite size: {}",
                o.name
            );
            anyhow::ensure!(
                o.sprite.pivot.is_finite()
                    && o.sprite.pivot.min_element() >= 0.0
                    && o.sprite.pivot.max_element() <= 1.0
                    && o.sprite
                        .nine_slice
                        .is_none_or(crate::components::SpriteSlice2D::valid),
                "Invalid sprite pivot or nine-slice: {}",
                o.name
            );
            if let Some(image) = &o.sprite_image {
                image
                    .validate()
                    .with_context(|| format!("Sprite image on {}", o.name))?;
            }
            if let Some(source) = &o.audio_source {
                source
                    .validate()
                    .with_context(|| format!("Audio Source on {}", o.name))?;
            }
            if let Some(listener) = o.audio_listener {
                listener
                    .validate()
                    .with_context(|| format!("Audio Listener on {}", o.name))?;
            }
            if let Some(c) = o.circle_collider {
                anyhow::ensure!(
                    c.radius.is_finite() && c.radius > 0.0 && c.offset.is_finite(),
                    "Invalid Circle Collider 2D: {}",
                    o.name
                );
            }
            if let Some(c) = o.capsule_collider {
                anyhow::ensure!(
                    c.radius.is_finite()
                        && c.radius > 0.0
                        && c.half_segment.is_finite()
                        && c.half_segment >= 0.0
                        && c.offset.is_finite(),
                    "Invalid Capsule Collider 2D: {}",
                    o.name
                );
            }
            if let Some(c) = &o.polygon_collider {
                c.validate()
                    .with_context(|| format!("Polygon Collider 2D on {}", o.name))?;
            }
            if let Some(c) = &o.edge_collider {
                c.validate()
                    .with_context(|| format!("Edge Collider 2D on {}", o.name))?;
            }
            if let Some(c) = o.collider {
                anyhow::ensure!(
                    c.half_extents.is_finite() && c.half_extents.min_element() > 0.0,
                    "Invalid collider: {}",
                    o.name
                );
            }
        }
        Ok(())
    }
    pub fn save(&self, path: impl AsRef<Path>) -> anyhow::Result<()> {
        self.validate()?;
        let text = ron::ser::to_string_pretty(self, ron::ser::PrettyConfig::default())?;
        use std::io::Write;
        let path = path.as_ref();
        let parent = path
            .parent()
            .filter(|p| !p.as_os_str().is_empty())
            .unwrap_or(Path::new("."));
        let mut temporary =
            tempfile::NamedTempFile::new_in(parent).context("Creating scene transaction")?;
        temporary
            .write_all(text.as_bytes())
            .context("Writing scene transaction")?;
        temporary
            .as_file()
            .sync_all()
            .context("Flushing scene transaction")?;
        temporary.persist(path).context("Replacing scene file")?;
        Ok(())
    }
    fn sprite_images(&self) -> impl Iterator<Item = (usize, &SpriteImage)> {
        self.objects
            .iter()
            .enumerate()
            .filter_map(|(index, object)| {
                if object.kind == ObjectKind::Sprite && self.active_in_hierarchy(index) {
                    object.sprite_image.as_ref().map(|image| (index, image))
                } else {
                    None
                }
            })
    }

    pub fn preload_sprite_images(&self, root: &Path, assets: &mut Assets) -> Vec<String> {
        let mut images = std::collections::BTreeSet::new();
        self.sprite_images()
            .filter_map(|(_, image)| images.insert(image).then_some(image))
            .filter_map(|image| {
                assets
                    .sprite_texture(root, image)
                    .err()
                    .map(|error| format!("{}: {error:#}", image.as_str()))
            })
            .collect()
    }

    /// Warm the texture cache and collect recoverable asset errors for the editor and Player.
    pub fn check_tile_chunks(&self, root: &Path) -> Vec<String> {
        self.objects
            .iter()
            .filter_map(|o| o.tilemap.as_ref())
            .flat_map(|map| map.check_chunks(root))
            .collect()
    }

    pub fn prepare_assets(
        &self,
        root: &Path,
        assets: &mut Assets,
    ) -> std::collections::BTreeSet<String> {
        self.preload_sprite_images(root, assets)
            .into_iter()
            .chain(self.check_audio_clips(root))
            .chain(self.check_physics_materials(root))
            .collect()
    }

    pub fn spawn_with_textures(
        &self,
        world: &mut hecs::World,
        root: &Path,
        assets: &mut Assets,
    ) -> (Vec<hecs::Entity>, std::collections::BTreeSet<String>) {
        let entities = self.spawn(world);
        let mut bindings = std::collections::HashMap::new();
        let mut errors = std::collections::BTreeSet::new();
        if self.objects.iter().any(|o| o.light_targets.as_ref().is_some_and(|t| !t.project_layers.is_empty())) {
            match crate::sorting_layers::SortingLayers2D::load(root) {
                Ok(layers) => {
                    for &entity in &entities {
                        if let Ok(mut targets) = world.get::<&mut crate::components::LightTargets2D>(entity) {
                            targets.refresh_project_layers(&layers);
                        }
                    }
                }
                Err(error) => { errors.insert(format!("Sorting layers: {error:#}")); }
            }
        }
        for (index, image) in self.sprite_images() {
            let texture =
                bindings
                    .entry(image)
                    .or_insert_with(|| match assets.sprite_texture(root, image) {
                        Ok(texture) => SpriteTexture::Image(texture),
                        Err(error) => {
                            errors.insert(format!("{}: {error:#}", image.as_str()));
                            SpriteTexture::Missing
                        }
                    });
            world
                .insert_one(entities[index], texture.clone())
                .expect("New entity exists");
        }
        let mut physics_materials = std::collections::HashMap::new();
        for (index, &entity) in entities.iter().take(self.objects.len()).enumerate() {
            if self.active_in_hierarchy(index) {
                let object = &self.objects[index];
                for component in &object.components {
                    if let ObjectComponent::LegacyAnimation(config)=component {
                        match config.load(root) {
                            Ok(animation)=>{world.insert_one(entity,animation).expect("New entity exists");}
                            Err(error)=>{errors.insert(format!("{}: {error:#}",object.name));}
                        }
                    }
                }
                if !object.physics_material.is_empty() {
                    let material = physics_materials
                        .entry(object.physics_material.as_str())
                        .or_insert_with(|| {
                            match crate::physics::PhysicsMaterial2D::load(
                                root,
                                &object.physics_material,
                            ) {
                                Ok(material) => Some(material),
                                Err(error) => {
                                    errors.insert(format!(
                                        "Physics material {}: {error:#}",
                                        object.physics_material
                                    ));
                                    None
                                }
                            }
                        });
                    if let Some(material) = *material {
                        let settings = crate::physics::CollisionSettings2D {
                            friction: material.friction,
                            friction_combine: material.friction_combine,
                            bounce_combine: material.bounce_combine,
                            restitution: material.restitution,
                            ..object.collision_settings.unwrap_or_default()
                        };
                        world
                            .insert(entity, (settings, material))
                            .expect("New entity exists");
                    }
                }
                if let Err(error) =
                    crate::rig2d::attach_skin(world, entity, root, &object.components)
                {
                    errors.insert(format!("{}: {error:#}", object.name));
                }
            }
        }
        use crate::render_components::SpriteMaterial2D;
        let mut shaders =
            std::collections::HashMap::<String, crate::render_components::SpriteShader>::new();
        let mut normals =
            std::collections::HashMap::<String, std::sync::Arc<crate::assets::TextureAsset>>::new();
        let mut materials = std::collections::HashMap::<&str, Option<SpriteMaterial2D>>::new();
        for (index, object) in self.objects.iter().enumerate() {
            let Some(material) = object
                .material
                .as_ref()
                .filter(|material| material.valid() && self.active_in_hierarchy(index))
            else {
                continue;
            };
            let material = if material.asset.is_empty() {
                material
            } else {
                let shared = materials.entry(&material.asset).or_insert_with(|| {
                    match SpriteMaterial2D::load_asset(root, &material.asset) {
                        Ok(asset) => Some(asset),
                        Err(error) => {
                            errors.insert(format!("Material {}: {error:#}", material.asset));
                            None
                        }
                    }
                });
                if let Some(shared) = shared {
                    let _ = world.insert_one(entities[index], shared.clone());
                    shared
                } else {
                    material
                }
            };
            let normal = material.normal_map.as_str();
            if !normal.is_empty() {
                let map = (|| -> anyhow::Result<_> {
                    if let Some(texture) = normals.get(normal) {
                        return Ok(texture.clone());
                    }
                    let root = root.canonicalize()?;
                    let path = root.join(normal).canonicalize()?;
                    anyhow::ensure!(
                        path.starts_with(&root) && path.is_file(),
                        "Normal map is outside Assets or unavailable"
                    );
                    let texture = std::sync::Arc::new(crate::assets::TextureAsset::load(path)?);
                    normals.insert(normal.to_owned(), texture.clone());
                    Ok(texture)
                })();
                match map {
                    Ok(texture) => {
                        let _ = world.insert_one(
                            entities[index],
                            crate::render_components::SpriteNormal(texture),
                        );
                    }
                    Err(error) => {
                        errors.insert(format!("Normal map {normal}: {error:#}"));
                    }
                }
            }
            let shader = material.shader.as_str();
            if shader.is_empty() {
                continue;
            }
            if !shaders.contains_key(shader) {
                let source = (|| -> anyhow::Result<std::sync::Arc<str>> {
                    anyhow::ensure!(material.valid(), "Invalid material shader path");
                    let root = root.canonicalize()?;
                    let path = root.join(shader).canonicalize()?;
                    anyhow::ensure!(
                        path.starts_with(&root) && path.is_file(),
                        "Material shader is outside Assets or unavailable"
                    );
                    anyhow::ensure!(
                        path.metadata()?.len() <= 256 * 1024,
                        "Shader Graph function exceeds 256 KiB"
                    );
                    Ok(std::fs::read_to_string(path)?.into())
                })();
                match source {
                    Ok(source) => {
                        shaders.insert(
                            shader.to_owned(),
                            crate::render_components::SpriteShader::new(source),
                        );
                    }
                    Err(error) => {
                        errors.insert(format!("Material {shader}: {error:#}"));
                        continue;
                    }
                }
            }
            if let Some(source) = shaders.get(shader) {
                let _ = world.insert_one(entities[index], source.clone());
            }
        }
        crate::native_audio_events::bind(self, world, &entities, root, &mut errors);
        (entities, errors)
    }

    pub fn check_physics_materials(&self, root: &Path) -> Vec<String> {
        self.objects
            .iter()
            .map(|object| object.physics_material.as_str())
            .filter(|material| !material.is_empty())
            .collect::<std::collections::BTreeSet<_>>()
            .into_iter()
            .filter_map(|asset| {
                crate::physics::PhysicsMaterial2D::load(root, asset)
                    .err()
                    .map(|error| format!("Physics material {asset}: {error:#}"))
            })
            .collect()
    }

    pub fn check_audio_clips(&self, root: &Path) -> Vec<String> {
        let mut clips = std::collections::BTreeSet::new();
        self.objects
            .iter()
            .enumerate()
            .filter(|(index, _)| self.active_in_hierarchy(*index))
            .filter_map(|(_, object)| object.audio_source.as_ref()?.clip.as_ref())
            .filter(|clip| clips.insert(*clip))
            .filter_map(|clip| {
                clip.check(root)
                    .err()
                    .map(|error| format!("{}: {error:#}", clip.as_str()))
            })
            .collect()
    }

    pub fn spawn(&self, world: &mut hecs::World) -> Vec<hecs::Entity> {
        let mut entities = Vec::with_capacity(self.objects.len());
        for (i, o) in self.objects.iter().enumerate() {
            let e = world.spawn((o.name.clone(), o.transform));
            if !o.embedded_assets.is_empty() {
                world.insert_one(e, crate::runtime_scenes::EmbeddedSceneAssets::from_bytes(&o.embedded_assets)).unwrap();
            }
            if !o.tag.is_empty() {
                world
                    .insert_one(e, crate::components::Tag(o.tag.clone()))
                    .expect("New entity exists");
            }
            if !self.active_in_hierarchy(i) {
                world
                    .insert_one(e, crate::motion::InactiveSceneObject)
                    .expect("New entity exists");
                entities.push(e);
                continue;
            }
            match o.kind {
                ObjectKind::Empty | ObjectKind::Camera { .. } => {}
                ObjectKind::Sprite => world.insert_one(e, o.sprite).expect("New entity exists"),
            }
            if let Some(tilemap) = &o.tilemap {
                world
                    .insert(e, (tilemap.clone(), self.tile_grid(i)))
                    .expect("New entity exists");
                if o.grid.is_none() {
                    world.insert_one(e, crate::tiles::InheritedTileGrid).expect("New entity exists");
                }
            } else if let Some(grid) = o.grid {
                world.insert_one(e, grid).expect("New entity exists");
            }
            if let Some(animator) = &o.animator {
                if let Ok(player) = AnimationPlayer2D::new(animator) {
                    if let (Ok(mut sprite), Some(frame)) = (world.get::<&mut Sprite>(e), player.sampled_sprite_frame(animator)) {
                        sprite.uv = frame;
                    }
                    world
                        .insert(e, (animator.clone(), player))
                        .expect("New entity exists");
                }
            } else if let Some(clip) = &o.animation {
                world
                    .insert_one(e, clip.clone())
                    .expect("New entity exists");
            }
            if let Some(library) = &o.sprite_library {
                world
                    .insert_one(e, library.clone())
                    .expect("New entity exists");
            }
            if let Some(light) = o.light {
                world.insert_one(e, light).expect("New entity exists");
                if let Some(targets)=&o.light_targets {world.insert_one(e,targets.clone()).expect("New entity exists");}
            }
            if let Some(body) = o.body {
                world
                    .insert(
                        e,
                        (
                            body,
                            Velocity(body.initial_velocity),
                            crate::physics::BodySleep2D::default(),
                        ),
                    )
                    .expect("New entity exists");
            }
            if let Some(settings) = o.collision_settings {
                world
                    .insert(
                        e,
                        (
                            settings,
                            crate::physics::AngularVelocity2D(settings.initial_angular_velocity),
                        ),
                    )
                    .expect("New entity exists");
            }
            if !o.rust_scripts.is_empty() {
                world
                    .insert_one(e, crate::scripting::RustScripts(o.rust_scripts.clone()))
                    .expect("New entity exists");
            }
            if let Some(material) = &o.material {
                world
                    .insert_one(e, material.clone())
                    .expect("New entity exists");
            }
            if let Some(force) = o.force {
                world.insert_one(e, force).expect("New entity exists");
            }
            if let Some(c) = o.collider {
                world.insert_one(e, c).expect("New entity exists");
            }
            if let Some(collider) = o.circle_collider {
                world.insert_one(e, collider).expect("New entity exists");
            }
            if let Some(collider) = o.capsule_collider {
                world.insert_one(e, collider).expect("New entity exists");
            }
            if let Some(collider) = &o.polygon_collider {
                world
                    .insert_one(e, collider.clone())
                    .expect("New entity exists");
            }
            if let Some(collider) = &o.edge_collider {
                world
                    .insert_one(e, collider.clone())
                    .expect("New entity exists");
            }
            if let Some(effector) = o.platform_effector {
                world.insert_one(e, effector).expect("New entity exists");
            }
            if o.trigger_zone {
                world
                    .insert_one(e, TriggerZone2D)
                    .expect("New entity exists");
            }
            if let Some(source) = &o.audio_source {
                world
                    .insert(
                        e,
                        (source.clone(), AudioPlayback2D::new(source.play_on_awake)),
                    )
                    .expect("New entity exists");
            }
            if let Some(listener) = o.audio_listener {
                world.insert_one(e, listener).expect("New entity exists");
            }
            for component in &o.components {
                component.spawn(world, e);
            }
            let rules: Vec<_> = o
                .components
                .iter()
                .filter_map(ObjectComponent::motion_rule)
                .collect();
            if !rules.is_empty() {
                world
                    .insert_one(e, crate::motion::MotionRules(rules))
                    .expect("New entity exists");
            }
            entities.push(e);
        }
        for (index, &entity) in entities.iter().enumerate() {
            if !self.active_in_hierarchy(index) {
                continue;
            }
            let mut shadow_groups = Vec::new();
            let mut ancestor = Some(index);
            while let Some(owner) = ancestor {
                let object = &self.objects[owner];
                for component in &object.components {
                    match component.kind() {
                        ObjectComponentKind::CompositeShadowCaster2D if owner != index => {
                            shadow_groups.push(entities[owner])
                        }
                        _ => {}
                    }
                }
                ancestor = object.parent;
            }
            if !shadow_groups.is_empty()
                && self.objects[index]
                    .components
                    .iter()
                    .any(|component| matches!(component, ObjectComponent::ShadowCaster2D(_)))
            {
                world
                    .insert_one(
                        entity,
                        crate::render_components::ShadowGroups2D(shadow_groups),
                    )
                    .expect("Shadow caster exists");
            }
        }
        for (i, object) in self.objects.iter().enumerate() {
            if object.kind != ObjectKind::Sprite
                || object.sprite_image.is_some()
                || !self.active_in_hierarchy(i)
            {
                continue;
            }
            let Some(resolver) = &object.sprite_resolver else {
                continue;
            };
            world
                .insert(
                    entities[i],
                    (
                        resolver.clone(),
                        SpriteLibraryBinding::default(),
                    ),
                )
                .expect("New entity exists");
        }
        for (index, object) in self.objects.iter().enumerate() {
            if object.tilemap.is_none() && object.components.is_empty() {
                continue;
            }
            if !self.active_in_hierarchy(index) {
                continue;
            }
            for component in &object.components {
                if let ObjectComponent::GridInformation(grid) = component {
                    if let Some(bound) = grid.1.bound_scene_objects(world, &entities) {
                        world.get::<&mut crate::object_components::GridInformation2D>(entities[index])
                            .expect("Spawned grid information").1 = bound;
                    }
                }
            }
            if let Some(bound) = object.tilemap.as_ref()
                .and_then(|map| map.information.bound_scene_objects(world, &entities))
            {
                world.get::<&mut Tilemap2D>(entities[index])
                    .expect("Spawned tilemap").information = bound;
            }
        }
        self.compose_colliders(world, &entities);
        for (index, object) in self.objects.iter().enumerate() {
            if let Some(parent) = object.parent {
                let _ = world.insert_one(
                    entities[index],
                    crate::components::SceneParent(entities[parent]),
                );
            }
        }
        crate::sprite_library::update_sprite_resolvers(world);
        crate::sorting_layers::refresh_memberships(world, entities.iter().copied());
        crate::spline::bind_scene(self, world, &mut entities);
        entities
    }

    fn compose_colliders(&self, world: &mut hecs::World, entities: &[hecs::Entity]) {
        let mut owners=std::collections::BTreeSet::new();
        for (index, object) in self.objects.iter().enumerate() {
            if object.body.is_some()
                || object.trigger_zone
                || object.platform_effector.is_some()
                || !self.active_in_hierarchy(index)
            {
                continue;
            }
            let mut ancestor = object.parent;
            let mut owner = None;
            while let Some(parent) = ancestor {
                let candidate = &self.objects[parent];
                if candidate.components.iter().any(|component| matches!(component, ObjectComponent::CompositeCollider2D(config) if config.enabled)) {
                    owner = Some(parent);
                    break;
                }
                ancestor = candidate.parent;
            }
            let Some(owner) = owner else {
                continue;
            };
            if object.collider.is_none() && object.polygon_collider.is_none() && object.edge_collider.is_none(){continue;}
            let entity=entities[index];let owner=entities[owner];
            let source=crate::physics::composite_collider::CompositeSource2D{
                owner,box_collider:object.collider,polygon:object.polygon_collider.clone(),edge:object.edge_collider.clone()
            };
            world.insert_one(entity,source).expect("New composite source");
            owners.insert(owner);
        }
        for owner in owners {
            if crate::physics::composite_collider::generate_composite_geometry(world,owner).is_ok(){
                for key in crate::physics::composite_collider::composited_colliders(world,owner){
                    match key.kind{
                        crate::physics::ColliderKind2D::Box=>{let _=world.remove_one::<Collider2D>(key.entity);}
                        crate::physics::ColliderKind2D::Polygon=>{let _=world.remove_one::<PolygonCollider2D>(key.entity);}
                        crate::physics::ColliderKind2D::Edge=>{let _=world.remove_one::<EdgeCollider2D>(key.entity);}
                        _=>{}
                    }
                }
            }
        }
    }
}
