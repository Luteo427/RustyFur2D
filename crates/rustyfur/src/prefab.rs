use crate::components::Transform;
use crate::object_components::ObjectComponent;
use crate::scene::Scene;
use anyhow::{ensure, Context};
use glam::Vec2;
use serde::{Deserialize, Serialize};
use std::{io::Write, path::Path};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct PrefabId([u8; 16]);

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct PrefabAsset {
    version: u32,
    id: PrefabId,
    scene: Scene,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    base: Option<PrefabBase>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
struct PrefabBase {
    id: PrefabId,
    baseline: Scene,
}

impl PrefabAsset {
    const VERSION: u32 = 1;

    /// Capture one complete branch, with its root detached from its scene parent.
    pub fn capture(scene: &Scene, root: usize) -> anyhow::Result<Self> {
        scene.validate()?;
        ensure!(root < scene.objects.len(), "Select a scene object");
        let mut scene = scene.branch(root);
        scene.objects[0].prefab_source = None;
        clear_origins(&mut scene);
        let mut id = [0; 16];
        getrandom::fill(&mut id)
            .map_err(|error| anyhow::anyhow!("Generating prefab ID: {error}"))?;
        Ok(Self {
            version: Self::VERSION,
            id: PrefabId(id),
            scene,
            base: None,
        })
    }

    pub(crate) fn capture_variant(scene: &Scene, root: usize, base: &Self) -> anyhow::Result<Self> {
        let mut variant = Self::capture(scene, root)?;
        let mut baseline = base.instantiate_with_transform(variant.scene.objects[0].transform);
        baseline.objects[0].prefab_source = None;
        clear_origins(&mut baseline);
        ensure!(
            same_layout(&baseline, &variant.scene),
            "A variant needs the same hierarchy as its base"
        );
        variant.base = Some(PrefabBase {
            id: base.id,
            baseline,
        });
        Ok(variant)
    }

    pub fn base_id(&self) -> Option<PrefabId> {
        self.base.as_ref().map(|base| base.id)
    }

    pub(crate) fn resolve(
        &self,
        lookup: &impl Fn(PrefabId) -> anyhow::Result<Self>,
    ) -> anyhow::Result<Self> {
        self.resolve_inner(lookup, &mut std::collections::HashSet::new())
    }

    fn resolve_inner(
        &self,
        lookup: &impl Fn(PrefabId) -> anyhow::Result<Self>,
        seen: &mut std::collections::HashSet<PrefabId>,
    ) -> anyhow::Result<Self> {
        ensure!(
            seen.len() < 64 && seen.insert(self.id),
            "Cyclic prefab variant chain"
        );
        let Some(base) = &self.base else {
            return Ok(self.clone());
        };
        let source = lookup(base.id)?.resolve_inner(lookup, seen)?;
        let mut latest = source.instantiate_with_transform(self.scene.objects[0].transform);
        latest.objects[0].prefab_source = None;
        clear_origins(&mut latest);
        let merged = merge_overrides(&base.baseline, &self.scene, latest)?;
        Ok(Self {
            scene: merged,
            ..self.clone()
        })
    }

    pub fn load(path: impl AsRef<Path>) -> anyhow::Result<Self> {
        let path = path.as_ref();
        let text =
            std::fs::read_to_string(path).with_context(|| format!("Reading {}", path.display()))?;
        let prefab: Self =
            ron::from_str(&text).with_context(|| format!("Parsing {}", path.display()))?;
        ensure!(
            prefab.version == Self::VERSION,
            "Unsupported prefab version {}",
            prefab.version
        );
        prefab.scene.validate()?;
        if let Some((root, children)) = prefab.scene.objects.split_first() {
            ensure!(
                root.parent.is_none() && children.iter().all(|object| object.parent.is_some()),
                "Prefab must have one root object, listed first"
            );
            ensure!(
                root.prefab_source.is_none()
                    && children
                        .iter()
                        .all(|object| object.prefab_source != Some(prefab.id)),
                "Prefab contains a direct cycle in its instance links"
            );
        } else {
            anyhow::bail!("Prefab is empty");
        }
        if let Some(base) = &prefab.base {
            base.baseline.validate()?;
            ensure!(
                base.id != prefab.id && same_layout(&base.baseline, &prefab.scene),
                "Invalid prefab variant base"
            );
        }
        Ok(prefab)
    }

    /// Create an asset without replacing an existing prefab.
    pub fn save_new(&self, path: impl AsRef<Path>) -> anyhow::Result<()> {
        let path = path.as_ref();
        self.stage_file(path)?
            .persist_noclobber(path)
            .with_context(|| format!("Creating {}", path.display()))?;
        Ok(())
    }

    pub(crate) fn updated_from_branch(&self, mut branch: Scene) -> anyhow::Result<Self> {
        branch.validate()?;
        let root = branch
            .objects
            .first_mut()
            .context("Prefab branch is empty")?;
        let before = root.transform;
        root.transform = self.scene.objects[0].transform;
        branch.move_children(0, before);
        branch.objects[0].prefab_source = None;
        clear_origins(&mut branch);
        ensure!(
            branch
                .objects
                .iter()
                .all(|object| object.prefab_source != Some(self.id)),
            "A prefab cannot contain an instance of itself"
        );
        if let Some(base) = &self.base {
            ensure!(
                same_layout(&base.baseline, &branch),
                "A variant needs the same hierarchy as its base"
            );
        }
        branch.validate()?;
        Ok(Self {
            version: self.version,
            id: self.id,
            scene: branch,
            base: self.base.clone(),
        })
    }

    pub(crate) fn write_update(&self, path: &Path, original: &Self) -> anyhow::Result<()> {
        ensure!(self.id == original.id, "Prefab ID changed");
        let staged = self.stage_file(path)?;
        ensure!(
            Self::load(path)? == *original,
            "The source prefab changed on disk. Open Apply to Source again."
        );
        staged
            .persist(path)
            .with_context(|| format!("Updating {}", path.display()))?;
        Ok(())
    }

    fn stage_file(&self, path: &Path) -> anyhow::Result<tempfile::NamedTempFile> {
        let text = ron::ser::to_string_pretty(self, Default::default())?;
        let directory = path
            .parent()
            .filter(|parent| !parent.as_os_str().is_empty())
            .unwrap_or(Path::new("."));
        let mut temporary = tempfile::NamedTempFile::new_in(directory)?;
        temporary.write_all(text.as_bytes())?;
        temporary.as_file().sync_all()?;
        Ok(temporary)
    }

    pub fn id(&self) -> PrefabId {
        self.id
    }

    pub(crate) fn source_scene(&self) -> &Scene {
        &self.scene
    }

    pub fn root_name(&self) -> &str {
        &self.scene.objects[0].name
    }

    pub fn object_count(&self) -> usize {
        self.scene.objects.len()
    }

    /// Create an independent branch at a new XY position, keeping the source Z.
    pub fn instantiate_at(&self, position: Vec2) -> Scene {
        let mut transform = self.scene.objects[0].transform;
        transform.position = position.extend(transform.position.z);
        self.instantiate_with_transform(transform)
    }

    pub fn root_transform(&self)->Transform {self.scene.objects[0].transform}
    pub(crate) fn runtime_branch(&self,transform:Transform)->Scene {
        let mut scene = self.scene.clone();
        let root = &mut scene.objects[0];
        let before = root.transform;
        root.transform = transform;
        root.prefab_source = Some(self.id);
        scene.move_children(0, before);
        scene
    }

    pub(crate) fn instantiate_with_transform(&self, transform: Transform) -> Scene {
        let mut scene = self.runtime_branch(transform);
        let mut origin = scene.clone();
        clear_origins(&mut origin);
        scene.objects[0].prefab_origin = Some(Box::new(origin));
        scene
    }
}

fn clear_origins(scene: &mut Scene) {
    for object in &mut scene.objects {
        object.prefab_origin = None;
    }
}

fn same_layout(a: &Scene, b: &Scene) -> bool {
    a.objects.len() == b.objects.len()
        && a.objects
            .iter()
            .zip(&b.objects)
            .all(|(a, b)| a.parent == b.parent)
}

// Components are unique by kind within a validated scene object.
fn merge_components(
    base: &[ObjectComponent],
    local: &[ObjectComponent],
    source: &mut Vec<ObjectComponent>,
) {
    if local == base {
        return;
    }
    // Preserve the authored order when the asset has not changed its components.
    if source == base {
        *source = local.to_vec();
        return;
    }
    source.retain(|item| {
        !base.iter().any(|old| old.kind() == item.kind())
            || local.iter().any(|new| new.kind() == item.kind())
    });
    for item in local {
        if base.iter().any(|old| old == item) {
            continue;
        }
        if let Some(slot) = source.iter_mut().find(|old| old.kind() == item.kind()) {
            slot.clone_from(item);
        } else {
            source.push(item.clone());
        }
    }
}

// Use a chain of names rather than a joined path: names may contain separators.
fn prefab_path(scene: &Scene, mut index: usize) -> Vec<&str> {
    let mut path = Vec::new();
    while let Some(parent) = scene.objects[index].parent {
        path.push(scene.objects[index].name.as_str());
        index = parent;
    }
    path
}

struct PrefabPaths<'a> {
    paths: Vec<Vec<&'a str>>,
    unique: std::collections::HashMap<Vec<&'a str>, Option<usize>>,
}

impl<'a> PrefabPaths<'a> {
    fn new(scene: &'a Scene) -> Self {
        let paths: Vec<_> = (0..scene.objects.len())
            .map(|i| prefab_path(scene, i))
            .collect();
        let mut unique = std::collections::HashMap::new();
        for (i, path) in paths.iter().enumerate() {
            unique
                .entry(path.clone())
                .and_modify(|slot| *slot = None)
                .or_insert(Some(i));
        }
        Self { paths, unique }
    }

    fn destination(&self, index: usize, source: &Self, aligned: bool) -> Option<usize> {
        let path = &self.paths[index];
        if index == 0 || (aligned && source.paths[index] == *path) {
            return Some(index);
        }
        if self.unique.get(path) != Some(&Some(index)) {
            return None;
        }
        match source.unique.get(path) {
            Some(target) => *target,
            // Legacy assets identify a renamed node by slot when both layouts agree.
            None if aligned && !self.unique.contains_key(&source.paths[index]) => Some(index),
            None => None,
        }
    }
}

pub(crate) fn merge_overrides(
    original: &Scene,
    current: &Scene,
    mut latest: Scene,
) -> anyhow::Result<Scene> {
    ensure!(
        same_layout(original, current),
        "Local prefab hierarchy changed. Revert the instance to replace its hierarchy."
    );
    let aligned = same_layout(original, &latest);
    let paths = PrefabPaths::new(original);
    let source_paths = PrefabPaths::new(&latest);
    let mut destinations = Vec::new();
    let mut used = std::collections::HashSet::new();
    for (index, (baseline, authored)) in original.objects.iter().zip(&current.objects).enumerate() {
        let mut local = authored.clone();
        local.prefab_origin.clone_from(&baseline.prefab_origin);
        if local == *baseline {
            continue;
        }
        let target = paths
            .destination(index, &source_paths, aligned)
            .with_context(|| {
                format!(
                    "Cannot match overridden prefab object '{}' after hierarchy changes",
                    baseline.name
                )
            })?;
        ensure!(
            used.insert(target),
            "Two prefab overrides resolve to the same object"
        );
        destinations.push((index, target));
    }
    for (index, target) in destinations {
        let baseline = &original.objects[index];
        let authored = &current.objects[index];
        let source = &mut latest.objects[target];
        fn keep<T: Clone + PartialEq>(source: &mut T, original: &T, authored: &T) {
            if original != authored {
                source.clone_from(authored);
            }
        }
        macro_rules! field { ($($name:ident),*) => { $(keep(&mut source.$name, &baseline.$name, &authored.$name);)* }; }
        field!(
            kind,
            tag,
            camera,
            pixel_perfect,
            active,
            animation,
            animator,
            name,
            collider,
            circle_collider,
            capsule_collider,
            polygon_collider,
            edge_collider,
            platform_effector,
            trigger_zone,
            prefab_source,
            sprite_image,
            audio_source,
            audio_listener,
            grid,
            tilemap,
            body,
            force,
            collision_settings,
            physics_material,
            rust_scripts,
            material,
            light,
            sprite_library,
            sprite_resolver
        );
        merge_components(
            &baseline.components,
            &authored.components,
            &mut source.components,
        );
        if baseline.transform.position != authored.transform.position {
            source.transform.position = authored.transform.position;
        }
        if baseline.transform.rotation != authored.transform.rotation {
            source.transform.rotation = authored.transform.rotation;
        }
        if baseline.transform.scale != authored.transform.scale {
            source.transform.scale = authored.transform.scale;
        }
        if baseline.sprite.size != authored.sprite.size {
            source.sprite.size = authored.sprite.size;
        }
        if baseline.sprite.pivot != authored.sprite.pivot {
            source.sprite.pivot = authored.sprite.pivot;
        }
        if baseline.sprite.nine_slice != authored.sprite.nine_slice {
            source.sprite.nine_slice = authored.sprite.nine_slice;
        }
        if baseline.sprite.uv != authored.sprite.uv {
            source.sprite.uv = authored.sprite.uv;
        }
        if baseline.sprite.tint != authored.sprite.tint {
            source.sprite.tint = authored.sprite.tint;
        }
        if baseline.sprite.flip_x != authored.sprite.flip_x {
            source.sprite.flip_x = authored.sprite.flip_x;
        }
    }
    latest.validate()?;
    Ok(latest)
}
