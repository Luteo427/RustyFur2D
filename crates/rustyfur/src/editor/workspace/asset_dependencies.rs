use super::*;
use crate::{
    assets::{valid_asset_path, Assets},
    object_components::ObjectComponent as C,
    prefab::{PrefabAsset, PrefabId},
};
use anyhow::Context;
use std::{
    collections::{BTreeMap, BTreeSet, HashMap},
    thread::JoinHandle,
};

#[derive(Default)]
pub(super) struct DependencyView {
    target: PathBuf,
    scan: Option<JoinHandle<Result<AssetGraph>>>,
    result: Option<Result<AssetGraph>>,
}

#[derive(Default)]
struct AssetGraph {
    outgoing: BTreeMap<PathBuf, BTreeSet<PathBuf>>,
    skipped: Vec<PathBuf>,
    resources:Vec<PathBuf>,
}

pub(super) fn build_dependencies(
    root: &Path,
    document: &SceneDocument,
    included_assets: &[String],
) -> Result<Vec<String>> {
    let root = root.canonicalize()?;
    let document_path = canonical_document_path(document.path())?;
    let graph = AssetGraph::scan(
        &root,
        vec![(document_path.clone(), document.scene().clone())],
    )?;
    let mut dependencies = graph.dependencies(&document_path);
    for resource in &graph.resources {
        dependencies.insert(resource.clone());
        dependencies.extend(graph.dependencies(resource));
    }
    for relative in included_assets {
        anyhow::ensure!(
            valid_asset_path(relative),
            "Invalid build asset path {relative}"
        );
        let asset = root
            .join(relative)
            .canonicalize()
            .with_context(|| format!("Opening build asset {relative}"))?;
        anyhow::ensure!(
            asset.starts_with(&root) && asset.is_file(),
            "Build asset must be a file inside Assets: {relative}"
        );
        dependencies.extend(graph.dependencies(&asset));
    }
    dependencies
        .into_iter()
        .map(|path| {
            anyhow::ensure!(
                path.is_file(),
                "Missing build dependency {}",
                path.display()
            );
            Ok(path
                .strip_prefix(&root)?
                .to_string_lossy()
                .replace('\\', "/"))
        })
        .collect()
}

fn canonical_document_path(path: &Path) -> Result<PathBuf> {
    if let Ok(path) = path.canonicalize() {
        return Ok(path);
    }
    let name = path.file_name().context("Scene has no filename")?;
    let parent = path
        .parent()
        .filter(|parent| !parent.as_os_str().is_empty());
    Ok(parent.unwrap_or(Path::new(".")).canonicalize()?.join(name))
}

impl Editor {
    pub(super) fn scan_asset_dependencies(&mut self, asset: &Path) {
        let root = self.project_asset_root().to_owned();
        let target = match asset.canonicalize() {
            Ok(path) => path,
            Err(error) => {
                self.report(Err(error.into()), "");
                return;
            }
        };
        let documents: Vec<_> = std::iter::once(&self.document)
            .chain(&self.inactive_scenes)
            .map(|scene| (scene.path().to_owned(), scene.scene().clone()))
            .collect();
        let view = &mut self.workspace.commands.dependencies;
        view.target = target;
        if view.scan.is_none() {
            match std::thread::Builder::new()
                .name("asset-dependency-scan".into())
                .spawn(move || AssetGraph::scan(&root, documents))
            {
                Ok(scan) => {
                    view.scan = Some(scan);
                    view.result = None;
                }
                Err(error) => {
                    view.result = Some(Err(error.into()));
                }
            }
        }
    }

    pub(super) fn asset_dependencies_window(&mut self, ui: &mut egui::Ui) {
        let root = self.project_asset_root().to_owned();
        let canonical_root = root.canonicalize().unwrap_or_else(|_| root.clone());
        let view = &mut self.workspace.commands.dependencies;
        ui.label(view.target.display().to_string());
        if view.scan.as_ref().is_some_and(|scan| scan.is_finished()) {
            view.result = Some(
                view.scan
                    .take()
                    .expect("Finished scan")
                    .join()
                    .unwrap_or_else(|_| anyhow::bail!("Asset scan stopped")),
            );
        }
        let Some(result) = &view.result else {
            ui.spinner();
            return;
        };
        let graph = match result {
            Ok(graph) => graph,
            Err(error) => {
                ui.colored_label(Color32::LIGHT_RED, format!("{error:#}"));
                return;
            }
        };
        let mut reveal = None;
        egui::ScrollArea::vertical()
            .max_height(420.0)
            .show(ui, |ui| {
                let references = graph.references(&view.target);
                ui.strong(format!("References ({})", references.len()));
                for path in &references {
                    if ui
                        .link(
                            path.strip_prefix(&canonical_root)
                                .unwrap_or(path)
                                .display()
                                .to_string(),
                        )
                        .clicked()
                    {
                        reveal = Some(path.clone());
                    }
                }
                let dependencies = graph.dependencies(&view.target);
                ui.strong(format!("Dependencies ({})", dependencies.len()));
                for path in &dependencies {
                    let label = path
                        .strip_prefix(&canonical_root)
                        .unwrap_or(path)
                        .display()
                        .to_string();
                    if !path.is_file() {
                        ui.colored_label(Color32::GOLD, format!("Missing: {label}"));
                    } else if ui.link(label).clicked() {
                        reveal = Some(path.clone());
                    }
                }
                if !graph.skipped.is_empty() {
                    egui::CollapsingHeader::new("Files that could not be parsed").show(ui, |ui| {
                        for path in &graph.skipped {
                            ui.label(path.display().to_string());
                        }
                    });
                }
            });
        if let Some(path) = reveal {
            self.workspace.reveal_asset = Some(match path.strip_prefix(&canonical_root) {
                Ok(relative) => root.join(relative),
                Err(_) => path,
            });
            self.show_panel(Panel::Project);
        }
    }
}

impl AssetGraph {
    fn scan(root: &Path, documents: Vec<(PathBuf, Scene)>) -> Result<Self> {
        let root = root.canonicalize()?;
        let mut graph = Self::default();
        let mut documents: BTreeMap<_, _> = documents
            .into_iter()
            .filter_map(|(path, scene)| Some((canonical_document_path(&path).ok()?, scene)))
            .collect();
        let mut prefabs = Vec::new();
        let mut ids = HashMap::new();
        for path in super::commands::files(&root)? {
            if path.strip_prefix(&root)?.parent().is_some_and(|parent|parent.components().any(|part|part.as_os_str().eq_ignore_ascii_case("Resources"))){
                graph.resources.push(path.clone());
            }
            if super::prefabs::is_prefab(&path) {
                match PrefabAsset::load(&path) {
                    Ok(prefab) => {
                        ids.insert(prefab.id(), path.clone());
                        prefabs.push((path, prefab));
                    }
                    Err(_) => graph.skipped.push(path),
                }
            } else if path
                .extension()
                .is_some_and(|extension| extension.eq_ignore_ascii_case("rfmaterial"))
            {
                let relative = crate::assets::relative_asset_path(&root, &path)?;
                match crate::render_components::SpriteMaterial2D::load_asset(&root, &relative) {
                    Ok(material) => {
                        let references = [material.shader, material.normal_map]
                            .into_iter()
                            .filter(|file| valid_asset_path(file))
                            .map(|file| normalized(&root, &file))
                            .collect();
                        graph.outgoing.insert(path, references);
                    }
                    Err(_) => graph.skipped.push(path),
                }
            } else if path.extension().is_some_and(|extension| extension == "ron")
                && !documents.contains_key(&path)
            {
                match Scene::load(&path) {
                    Ok(scene) => {
                        documents.insert(path, scene);
                    }
                    Err(_) => graph.skipped.push(path),
                }
            }
        }
        let mut assets = Assets::default();
        for (owner, scene) in documents.iter().chain(
            prefabs
                .iter()
                .map(|(path, prefab)| (path, prefab.source_scene())),
        ) {
            graph
                .outgoing
                .insert(owner.clone(), dependencies(scene, &root, &ids, &mut assets));
        }
        for (path, prefab) in &prefabs {
            if let Some(base) = prefab.base_id().and_then(|id| ids.get(&id)) {
                graph
                    .outgoing
                    .entry(path.clone())
                    .or_default()
                    .insert(base.clone());
            }
        }
        if let Ok(groups) = crate::project_data::AddressablesGroups::load(&root) {
            graph.outgoing.insert(
                root.join("addressables.rfaddress"),
                groups
                    .0
                    .values()
                    .flat_map(|entries| entries.values())
                    .filter(|path| valid_asset_path(path))
                    .map(|path| normalized(&root, path))
                    .collect(),
            );
        }
        Ok(graph)
    }

    fn dependencies(&self, target: &Path) -> BTreeSet<PathBuf> {
        self.reachable(target, |path| {
            self.outgoing
                .get(path)
                .into_iter()
                .flat_map(|paths| paths.iter().cloned())
                .collect()
        })
    }

    fn references(&self, target: &Path) -> BTreeSet<PathBuf> {
        self.reachable(target, |path| {
            self.outgoing
                .iter()
                .filter(|(_, edges)| edges.contains(path))
                .map(|(path, _)| path.clone())
                .collect()
        })
    }

    fn reachable(
        &self,
        target: &Path,
        neighbors: impl Fn(&Path) -> Vec<PathBuf>,
    ) -> BTreeSet<PathBuf> {
        let mut visited = BTreeSet::from([target.to_owned()]);
        let mut pending = vec![target.to_owned()];
        while let Some(path) = pending.pop() {
            for neighbor in neighbors(&path) {
                if visited.insert(neighbor.clone()) {
                    pending.push(neighbor);
                }
            }
        }
        visited.remove(target);
        visited
    }
}

fn normalized(root: &Path, path: &str) -> PathBuf {
    let path = root.join(path);
    path.canonicalize()
        .ok()
        .filter(|path| path.starts_with(root))
        .unwrap_or(path)
}

fn dependencies(
    scene: &Scene,
    root: &Path,
    prefabs: &HashMap<PrefabId, PathBuf>,
    assets: &mut Assets,
) -> BTreeSet<PathBuf> {
    let mut paths = BTreeSet::new();
    for object in &scene.objects {
        if let Some(id) = object.prefab_source {
            paths.extend(prefabs.get(&id).cloned());
        }
        if let Some(image) = &object.sprite_image {
            paths.insert(
                assets
                    .resolve_sprite_path(root, image)
                    .unwrap_or_else(|_| normalized(root, image.as_str())),
            );
        }
        let mut insert = |path: &str| {
            if valid_asset_path(path) {
                paths.insert(normalized(root, path));
            }
        };
        if let Some(clip) = object
            .audio_source
            .as_ref()
            .and_then(|source| source.clip.as_ref())
        {
            insert(clip.as_str());
        }
        for file in &object.rust_scripts {
            insert(file);
        }
        insert(&object.physics_material);
        if let Some(map) = &object.tilemap {
            for prefab in map.tile_prefabs.values() {
                insert(prefab);
                insert(map.overrides.object(prefab));
            }
            for path in map.chunks.values() {
                insert(path);
            }
        }
        if let Some(material) = &object.material {
            insert(&material.asset);
            insert(&material.shader);
            insert(&material.normal_map);
        }
        for component in &object.components {
            match component {
                C::SpriteSkin(skin) => insert(&skin.asset),
                C::LegacyAnimation(animation)=>insert(&animation.asset),
                C::VideoPlayer(video) => insert(&video.clip),
                C::UIDocument(document) => insert(&document.layout),
                C::TMP_Dropdown(menu) => menu.images.values().for_each(|image| insert(&image.path)),
                C::Image(image) | C::RawImage(image) => insert(&image.path),
                C::StudioBankLoader(bank) => bank.0.iter().for_each(|event| insert(&event.clip)),
                _ => {}
            }
        }
    }
    paths
}
