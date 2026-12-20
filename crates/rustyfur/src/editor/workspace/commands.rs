use super::*;
use anyhow::{ensure, Context};
use std::{fs, process::Command, thread};

#[derive(Clone, Copy, PartialEq)]
pub(super) enum Operation {
    NewScene,
    Open,
    OpenTab,
    Additive,
    SaveAs,
    Template,
    NewProject,
    OpenProject,
    Import,
    Folder,
    RustScript,
    MaterialAsset,
    AnimatorAsset,
    PhysicsMaterialAsset,
    TilePaletteAsset,
    ShaderAsset,
    SceneAsset,
    CreatePrefab,
    CreatePrefabVariant,
    Build,
    Run,
    Rename,
    RenameAsset,
    Export,
    ImportPackage,
    ExportPackage,
    DeleteAsset,
}
use Operation::*;

impl Operation {
    fn creates_asset(self) -> bool {
        matches!(
            self,
            Folder
                | RustScript
                | AnimatorAsset
                | MaterialAsset
                | PhysicsMaterialAsset
                | TilePaletteAsset
                | ShaderAsset
                | SceneAsset
                | CreatePrefab
                | CreatePrefabVariant
        )
    }
    fn label(self) -> &'static str {
        match self {
            NewScene => "New Scene",
            Open => "Open Scene",
            OpenTab => "Open Scene in New Tab…",
            Additive => "Open Scene Additive",
            SaveAs => "Save As...",
            Template => "Save As Scene Template...",
            NewProject => "New Project...",
            OpenProject => "Open Project...",
            Import => "Import New Asset...",
            Folder => "Folder",
            RustScript => "Rust Script",
            AnimatorAsset => "Animator Controller",
            MaterialAsset => "Sprite Material",
            PhysicsMaterialAsset => "Physics Material 2D",
            TilePaletteAsset => "Tile Palette",
            ShaderAsset => "Sprite Shader (WGSL)",
            SceneAsset => "Scene",
            CreatePrefab => "Prefab from Selection...",
            CreatePrefabVariant => "Prefab Variant from Selection…",
            Build => "Build Profiles",
            Run => "Build And Run",
            Rename => "Rename",
            RenameAsset => "Rename Asset",
            Export => "Export Asset",
            ImportPackage => "Custom Package...",
            ExportPackage => "Create Asset Package...",
            DeleteAsset => "Delete",
        }
    }
}
#[derive(serde::Serialize, serde::Deserialize)]
struct ProjectSettings {
    grid: bool,
    snap: bool,
    gizmos: bool,
    game_aspect: usize,
    #[serde(default)]
    center_pivot: bool,
}
struct Dialog {
    op: Operation,
    value: String,
    prefab: Option<(crate::prefab::PrefabAsset, PathBuf)>,
}
#[derive(Default)]
pub(super) struct Commands {
    root: PathBuf,
    atlas: PathBuf,
    recent: Vec<PathBuf>,
    dialog: Option<Dialog>,
    clipboard: Option<Scene>,
    window: Option<&'static str>,
    pub(super) validation: Option<thread::JoinHandle<Result<String>>>,
    pub(super) test_report: Option<(bool, String)>,
    pub(super) dependencies: super::asset_dependencies::DependencyView,
    pub(super) profiles: super::build_profiles::ProfilesEditor,
}
impl Commands {
    pub(super) fn asset_root(&self) -> &Path {
        &self.root
    }
}
fn item(ui: &mut egui::Ui, label: &str, enabled: bool) -> bool {
    ui.set_min_width(210.0);
    let clicked = ui
        .add_enabled(enabled, egui::Button::new(label).frame(false))
        .clicked();
    if clicked {
        ui.close_menu();
    }
    clicked
}
fn new_file(path: &Path) -> Result<fs::File> {
    Ok(fs::OpenOptions::new()
        .create_new(true)
        .write(true)
        .open(path)?)
}
fn copy_new(from: &Path, to: &Path) -> Result<()> {
    let mut src = fs::File::open(from)?;
    let mut dest =
        tempfile::NamedTempFile::new_in(to.parent().context("Missing destination folder")?)?;
    std::io::copy(&mut src, dest.as_file_mut())?;
    dest.persist_noclobber(to)?;
    Ok(())
}
pub(super) fn files(dir: &Path) -> Result<Vec<PathBuf>> {
    let mut stack = vec![dir.to_owned()];
    let mut result = Vec::new();
    while let Some(dir) = stack.pop() {
        for entry in fs::read_dir(dir)? {
            let entry = entry?;
            let kind = entry.file_type()?;
            if kind.is_dir() {
                stack.push(entry.path());
            } else if kind.is_file() {
                result.push(entry.path());
            }
        }
    }
    result.sort();
    Ok(result)
}
pub(super) fn shell_open(path: &std::ffi::OsStr) -> Result<()> {
    #[cfg(windows)]
    let mut cmd = Command::new("explorer.exe");
    #[cfg(target_os = "macos")]
    let mut cmd = Command::new("open");
    #[cfg(all(unix, not(target_os = "macos")))]
    let mut cmd = Command::new("xdg-open");
    cmd.arg(path).spawn()?;
    Ok(())
}
impl Editor {
    fn capture_prefab(&self, op: Operation, index: usize) -> Result<crate::prefab::PrefabAsset> {
        if op == CreatePrefabVariant {
            let object = self
                .document
                .scene
                .objects
                .get(index)
                .context("Select a prefab instance")?;
            let id = object
                .prefab_source
                .context("Select the root of a prefab instance")?;
            let base = self.resolve_prefab(&self.read_prefab(id)?)?;
            crate::prefab::PrefabAsset::capture_variant(&self.document.scene, index, &base)
        } else {
            crate::prefab::PrefabAsset::capture(&self.document.scene, index)
        }
    }

    fn settings_path(&self) -> PathBuf {
        self.workspace
            .commands
            .root
            .parent()
            .unwrap_or(&self.workspace.commands.root)
            .join("rustyfur.settings")
    }
    fn save_settings(&self) -> Result<()> {
        use std::io::Write;
        let path = self.settings_path();
        let mut tmp = tempfile::NamedTempFile::new_in(path.parent().unwrap_or(Path::new(".")))?;
        let settings = ProjectSettings {
            grid: self.workspace.grid,
            snap: self.workspace.snap,
            gizmos: self.workspace.gizmos,
            game_aspect: self.workspace.game_aspect,
            center_pivot: self.workspace.center_pivot,
        };
        write!(
            tmp,
            "{}",
            ron::ser::to_string_pretty(&settings, Default::default())?
        )?;
        tmp.persist(path)?;
        Ok(())
    }
    fn read_settings(&mut self) {
        self.load_shortcuts();
        self.load_selection_groups();
        let path = self.settings_path();
        if !path.is_file() {
            return;
        }
        let result = (|| -> Result<()> {
            let settings: ProjectSettings = ron::from_str(&fs::read_to_string(path)?)?;
            self.workspace.grid = settings.grid;
            self.workspace.snap = settings.snap;
            self.workspace.gizmos = settings.gizmos;
            self.workspace.game_aspect = settings.game_aspect.min(4);
            self.workspace.center_pivot = settings.center_pivot;
            Ok(())
        })();
        if result.is_err() {
            self.report(result, "");
        }
    }
    fn replace_scene(&mut self, path: PathBuf, scene: Scene) {
        self.document = SceneDocument::new(scene, path.clone());
        self.workspace.commands.recent.retain(|p| p != &path);
        self.workspace.commands.recent.insert(0, path);
        self.workspace.commands.recent.truncate(12);
        self.select_only(None);
        self.workspace.selected_asset = None;
        self.workspace.thumbnail = None;
    }
    pub(super) fn dialog(&mut self, op: Operation) {
        let root = &self.workspace.commands.root;
        let value = match op {
            NewScene => root.join("Untitled.ron"),
            SaveAs => root.join("Copy.ron"),
            Template => root.join("Template.ron"),
            Build | Run => root.parent().unwrap_or(root).join("Build"),
            NewProject => root.parent().unwrap_or(root).join("New Project"),
            OpenProject => root.parent().unwrap_or(root).to_owned(),
            Open | OpenTab | Additive => self.document.path.clone(),
            Folder => PathBuf::from("New Folder"),
            RustScript => PathBuf::from("new_script.rs"),
            AnimatorAsset => PathBuf::from("New Controller.rfanim"),
            MaterialAsset => PathBuf::from("New Material.rfmaterial"),
            PhysicsMaterialAsset => PathBuf::from("New Physics Material.rfphysics"),
            TilePaletteAsset => PathBuf::from("New Palette.rfpalette"),
            ShaderAsset => PathBuf::from("New Shader.wgsl"),
            SceneAsset => PathBuf::from("New Scene.ron"),
            CreatePrefab => PathBuf::from("New Prefab.prefab"),
            CreatePrefabVariant => PathBuf::from("New Variant.prefab"),
            Import | Export | ImportPackage => PathBuf::new(),
            ExportPackage => root.parent().unwrap_or(root).join("Assets.tar"),
            DeleteAsset => self
                .workspace
                .selected_asset
                .as_ref()
                .map(|a| a.path.clone())
                .unwrap_or_default(),
            Rename => PathBuf::from(
                self.selected
                    .and_then(|i| self.document.scene.objects.get(i))
                    .map(|o| o.name.as_str())
                    .unwrap_or(""),
            ),
            RenameAsset => self
                .workspace
                .selected_asset
                .as_ref()
                .map(|a| PathBuf::from(&a.name))
                .unwrap_or_default(),
        };
        let prefab = if matches!(op, CreatePrefab | CreatePrefabVariant) {
            let Some(index) = self.selected.filter(|_| !self.workspace.playing) else {
                return;
            };
            match self.capture_prefab(op, index) {
                Ok(prefab) => Some((
                    prefab,
                    self.workspace
                        .asset_dir
                        .clone()
                        .unwrap_or_else(|| root.clone()),
                )),
                Err(error) => {
                    self.report(Err(error), "");
                    return;
                }
            }
        } else {
            None
        };
        self.workspace.commands.dialog = Some(Dialog {
            op,
            value: value.to_string_lossy().into_owned(),
            prefab,
        });
    }
    fn execute_path(&mut self, op: Operation, path: &Path) -> Result<bool> {
        ensure!(!path.as_os_str().is_empty(), "Enter a name or path");
        let root = self.workspace.commands.root.clone();
        let dir = self
            .workspace
            .asset_dir
            .clone()
            .unwrap_or_else(|| root.clone());
        let mut changed = false;
        match op {
            OpenTab => {
                let path = path.canonicalize()?;
                ensure!(
                    path.starts_with(root.canonicalize()?),
                    "Scene tabs must point to a scene inside this project's Assets"
                );
                if self.document.path.canonicalize().ok().as_ref() == Some(&path) {
                    return Ok(false);
                }
                if let Some(index) = self
                    .inactive_scenes
                    .iter()
                    .position(|scene| scene.path.canonicalize().ok().as_ref() == Some(&path))
                {
                    self.activate_scene_tab(index);
                    return Ok(true);
                }
                ensure!(self.pending_scene.is_none(), "A scene is already loading");
                self.pending_scene = Some((path.clone(), crate::scene::SceneLoad::start(path)?));
            }
            Open | NewScene | NewProject | OpenProject => {
                if matches!(op, NewProject | OpenProject) {
                    ensure!(
                        !self.inactive_scenes.iter().any(SceneDocument::dirty),
                        "Save edited scene tabs before switching projects"
                    );
                }
                let (scene, destination, project) = match op {
                    Open => (Scene::load(path)?, path.to_owned(), None),
                    NewScene => {
                        ensure!(!path.exists(), "File already exists");
                        let scene = Scene { objects: vec![] };
                        scene.save(path)?;
                        (scene, path.to_owned(), None)
                    }
                    NewProject => {
                        ensure!(!path.exists(), "Choose a new project directory");
                        let stage = tempfile::tempdir_in(path.parent().context("Missing parent")?)?;
                        let assets = stage.path().join("assets");
                        fs::create_dir(&assets)?;
                        copy_new(&self.workspace.commands.atlas, &assets.join("atlas.png"))?;
                        let scene = Scene { objects: vec![] };
                        scene.save(assets.join("playground.ron"))?;
                        fs::rename(stage.path(), path)?;
                        (
                            scene,
                            path.join("assets/playground.ron"),
                            Some(path.join("assets")),
                        )
                    }
                    OpenProject => {
                        let assets = path.join("assets");
                        if fs::read(assets.join("atlas.png"))?
                            != fs::read(&self.workspace.commands.atlas)?
                        {
                            ensure!(
                                !self.has_unsaved_scripts(),
                                "Save or close the edited text files before switching projects"
                            );
                            Scene::load(assets.join("playground.ron"))?;
                            image::open(assets.join("atlas.png"))?;
                            Command::new(std::env::current_exe()?)
                                .arg("--project")
                                .arg(path)
                                .spawn()?;
                            self.exit_requested = true;
                            return Ok(false);
                        }
                        let destination = assets.join("playground.ron");
                        (Scene::load(&destination)?, destination, Some(assets))
                    }
                    _ => unreachable!(),
                };
                if project.is_none() {
                    if let Some(index) = self
                        .inactive_scenes
                        .iter()
                        .position(|scene| scene.path == destination)
                    {
                        self.activate_scene_tab(index);
                        return Ok(true);
                    }
                }
                self.replace_scene(destination, scene);
                if let Some(root) = project {
                    self.inactive_scenes.clear();
                    self.pending_scene = None;
                    self.workspace.commands.dependencies = Default::default();
                    self.workspace.tools_2d = Default::default();
                    self.workspace.commands.atlas = root.join("atlas.png");
                    self.workspace.commands.root = root;
                    self.read_settings();
                    self.reset_layout();
                    if let Err(error) = self.load_layout() {
                        self.report(Err(error), "");
                    }
                    self.workspace.asset_dir = None;
                    self.workspace.commands.recent = vec![self.document.path.clone()];
                }
                changed = true;
            }
            Additive => {
                let mut scene = self.document.scene.clone();
                scene.append_scene(Scene::load(path)?);
                changed = self.apply_edit(scene);
            }
            SaveAs | Template => {
                ensure!(
                    op != SaveAs
                        || !self.inactive_scenes.iter().any(|scene| scene.path() == path
                            || path.canonicalize().ok().is_some_and(|target| scene
                                .path()
                                .canonicalize()
                                .ok()
                                == Some(target))),
                    "A scene tab already has this path"
                );
                self.document.scene.save(path)?;
                if op == SaveAs {
                    self.document.path = path.to_owned();
                    self.document.saved = self.document.scene.clone();
                }
            }
            DeleteAsset => {
                let asset = self
                    .workspace
                    .selected_asset
                    .as_ref()
                    .context("Select an asset")?;
                ensure!(
                    path == asset.path
                        && !self.workspace.commands.atlas.starts_with(path)
                        && !self.document.path.starts_with(path),
                    "This asset is in use"
                );
                let trash = root
                    .parent()
                    .context("Missing project directory")?
                    .join(".rustyfur-trash");
                fs::create_dir_all(&trash)?;
                let slot = tempfile::tempdir_in(trash)?.keep();
                let destination = slot.join(path.file_name().context("Missing filename")?);
                let moved = if !asset.directory && super::sprite_assets::is_png(path) {
                    crate::assets::move_sprite_file(path, &destination, None)
                } else {
                    fs::rename(path, &destination).map_err(Into::into)
                };
                if let Err(error) = moved {
                    let _ = fs::remove_dir(slot);
                    return Err(error);
                }
                self.workspace.reload_sprite_images = true;
                self.workspace.selected_asset = None;
                self.workspace.asset_dir = Some(root.clone());
                self.workspace.thumbnail = None;
            }
            ExportPackage => {
                let mut tmp = tempfile::NamedTempFile::new_in(
                    path.parent().context("Missing output folder")?,
                )?;
                let temp_path = tmp.path().to_owned();
                let mut archive = tar::Builder::new(tmp.as_file_mut());
                for source in files(&root)? {
                    if source != temp_path && source != path {
                        archive.append_path_with_name(&source, source.strip_prefix(&root)?)?;
                    }
                }
                archive.finish()?;
                drop(archive);
                tmp.persist_noclobber(path)?;
            }
            ImportPackage => {
                let target = dir.join(path.file_stem().context("Choose a .tar package")?);
                ensure!(!target.exists(), "A folder with this package name exists");
                let stage = tempfile::tempdir_in(&dir)?;
                for entry in tar::Archive::new(fs::File::open(path)?).entries()? {
                    let mut entry = entry?;
                    let name = entry.path()?.into_owned();
                    ensure!(
                        name.components()
                            .all(|c| matches!(c, std::path::Component::Normal(_))),
                        "Invalid package path"
                    );
                    let dest = stage.path().join(name);
                    if entry.header().entry_type().is_dir() {
                        fs::create_dir_all(dest)?;
                        continue;
                    }
                    ensure!(
                        entry.header().entry_type().is_file(),
                        "Unsupported package entry"
                    );
                    fs::create_dir_all(dest.parent().context("Missing package folder")?)?;
                    std::io::copy(&mut entry, &mut new_file(&dest)?)?;
                }
                crate::assets::validate_sprite_import(&root, stage.path())?;
                fs::write(
                    stage.path().join(super::project_tools::PACKAGE_MARKER),
                    b"RustyFur2D TAR package\n",
                )?;
                fs::rename(stage.path(), target)?;
                self.workspace.reload_sprite_images = true;
                self.workspace.project_tools.packages = None;
            }
            Import => {
                self.import_project_file(path, &dir)?;
                return Ok(false);
            }
            Folder | RustScript | AnimatorAsset | MaterialAsset | PhysicsMaterialAsset
            | TilePaletteAsset | ShaderAsset | SceneAsset | CreatePrefab | CreatePrefabVariant => {
                self.create_project_asset(op, &dir, path, None)?;
                return Ok(false);
            }
            Rename => {
                let index = self.selected.context("Select an object")?;
                let mut scene = self.document.scene.clone();
                scene.objects[index].name = path.to_string_lossy().into_owned();
                changed = self.apply_edit(scene);
            }
            RenameAsset => {
                let asset = self
                    .workspace
                    .selected_asset
                    .as_ref()
                    .context("Select an asset")?;
                ensure!(
                    path.file_name() == Some(path.as_os_str()),
                    "Enter a filename"
                );
                let target = asset.path.with_file_name(path);
                ensure!(!target.exists(), "Destination exists");
                ensure!(
                    asset.path != self.workspace.commands.atlas
                        && !self.document.path.starts_with(&asset.path),
                    "Asset is in use"
                );
                if !asset.directory && super::sprite_assets::is_png(&asset.path) {
                    let source = asset.path.clone();
                    self.move_project_sprite(&source, &target)?;
                } else {
                    fs::rename(&asset.path, &target)?;
                    self.workspace.reload_sprite_images = true;
                }
                self.workspace.selected_asset = None;
            }
            Export => copy_new(
                &self
                    .workspace
                    .selected_asset
                    .as_ref()
                    .context("Select an asset")?
                    .path,
                path,
            )?,
            Build | Run => {
                ensure!(!path.exists(), "Choose a new output directory");
                let output_parent = path.parent().context("Missing output parent")?;
                ensure!(
                    !output_parent
                        .canonicalize()?
                        .starts_with(root.canonicalize()?),
                    "Choose an output folder outside Assets"
                );
                let stage = tempfile::tempdir_in(output_parent)?;
                let assets = stage.path().join("assets");
                fs::create_dir(&assets)?;
                let mut profile = self.active_build_profile()?;
                if !profile.assets.is_empty() {
                    let dependencies = super::asset_dependencies::build_dependencies(
                        &root,
                        &self.document,
                        &profile.assets,
                    )?;
                    profile.assets.extend(dependencies);
                }
                let (player, suffix) = super::build_profiles::executable(&profile, op == Run)?;
                let executable = format!("Player{suffix}");
                fs::copy(player, stage.path().join(&executable))?;
                let mut extra_scenes = Vec::new();
                for source in files(&root)? {
                    let relative = source.strip_prefix(&root)?;
                    if !super::build_profiles::includes(&profile, relative) {
                        continue;
                    }
                    let destination = assets.join(relative);
                    fs::create_dir_all(destination.parent().context("Missing asset directory")?)?;
                    fs::copy(&source, destination)?;
                    if relative
                        .extension()
                        .is_some_and(|extension| extension.eq_ignore_ascii_case("ron"))
                        && relative != Path::new("playground.ron")
                    {
                        if let Ok(scene) = Scene::load(&source) {
                            extra_scenes.push(scene);
                        }
                    }
                }
                crate::scripting::package_scripts(
                    &root,
                    stage.path(),
                    std::iter::once(self.document.scene()).chain(&extra_scenes),
                    &profile.target,
                    profile.release,
                )?;
                self.document.scene.save(assets.join("playground.ron"))?;
                self.copy_built_timeline(&root, &assets)?;
                crate::project_data::save(&assets, &profile.player)?;
                fs::rename(stage.path(), path)?;
                if op == Run {
                    Command::new(path.join(executable)).arg("--game").spawn()?;
                }
            }
        }
        if let Some(dir) = self.workspace.asset_dir.clone() {
            self.workspace.refresh_assets(&dir)?;
        }
        Ok(changed)
    }
    fn create_project_asset(
        &mut self,
        op: Operation,
        directory: &Path,
        name: &Path,
        prefab: Option<&crate::prefab::PrefabAsset>,
    ) -> Result<()> {
        use std::io::Write;
        ensure!(
            name.file_name() == Some(name.as_os_str())
                && !name.as_os_str().is_empty()
                && !name.to_string_lossy().contains(['/', '\\', ':']),
            "Enter a filename without a path"
        );
        ensure!(
            directory
                .canonicalize()?
                .starts_with(self.workspace.commands.root.canonicalize()?),
            "Select a folder inside Assets"
        );
        let mut path = directory.join(name);
        let extension = match op {
            RustScript => Some("rs"),
            AnimatorAsset => Some(crate::animation::Animator2D::EXTENSION),
            MaterialAsset => Some("rfmaterial"),
            PhysicsMaterialAsset => Some(crate::physics::PhysicsMaterial2D::EXTENSION),
            TilePaletteAsset => Some("rfpalette"),
            ShaderAsset => Some("wgsl"),
            SceneAsset => Some("ron"),
            CreatePrefab | CreatePrefabVariant => Some("prefab"),
            Folder => None,
            _ => unreachable!(),
        };
        if let Some(ext) = extension {
            if let Some(existing) = path.extension() {
                ensure!(existing.eq_ignore_ascii_case(ext), "Expected a .{ext} file");
            } else {
                path.set_extension(ext);
            }
            if matches!(op, CreatePrefab | CreatePrefabVariant) {
                ensure!(!self.workspace.playing, "Stop Play Mode to create a prefab");
                let draft;
                let prefab = if let Some(prefab) = prefab {
                    prefab
                } else {
                    let index = self.selected.context("Select an object in Hierarchy")?;
                    draft = self.capture_prefab(op, index)?;
                    &draft
                };
                prefab.save_new(&path)?;
                self.workspace.prefab_preview =
                    Some(super::prefabs::PrefabPreview::new(&path, prefab));
            } else {
                let mut file = tempfile::NamedTempFile::new_in(directory)?;
                if op == RustScript {
                    file.write_all(include_bytes!("script.rs.template"))?;
                } else if matches!(op, MaterialAsset | PhysicsMaterialAsset) {
                    file.write_all(b"()\n")?;
                } else if op == AnimatorAsset {
                    let sprite = self
                        .selected
                        .and_then(|i| self.document.scene.objects.get(i))
                        .filter(|o| o.kind == crate::scene::ObjectKind::Sprite);
                    let animator = sprite
                        .and_then(super::animation_editor::controller)
                        .unwrap_or_else(|| {
                            let uv = sprite.map_or([0.0, 0.0, 1.0, 1.0], |o| o.sprite.uv);
                            crate::animation::Animator2D::from_clip(
                                crate::components::Animation::new(vec![uv], 0.12)
                                    .expect("Valid frame interval"),
                            )
                        });
                    animator.validate()?;
                    file.write_all(
                        ron::ser::to_string_pretty(&animator, Default::default())?.as_bytes(),
                    )?;
                } else if op == TilePaletteAsset {
                    file.write_all(
                        ron::to_string(&crate::tiles::TilePalette2D::default())?.as_bytes(),
                    )?;
                } else if op == ShaderAsset {
                    file.write_all(
                        b"fn sprite_graph(texel: vec4<f32>) -> vec4<f32> {\n    return texel;\n}\n",
                    )?;
                } else {
                    file.write_all(
                        ron::ser::to_string_pretty(&Scene { objects: vec![] }, Default::default())?
                            .as_bytes(),
                    )?;
                }
                file.persist_noclobber(&path)
                    .with_context(|| format!("Creating {}", path.display()))?;
            }
        } else {
            fs::create_dir(&path)?;
        }
        self.workspace
            .refresh_assets(if op == Folder { &path } else { directory })?;
        self.workspace.selected_asset = self
            .workspace
            .tree
            .get(directory)
            .and_then(|entries| entries.iter().find(|a| a.path == path))
            .cloned();
        self.workspace.reveal_asset = Some(path);
        self.workspace.asset_search.clear();
        self.workspace.thumbnail = None;
        self.select_only(None);
        Ok(())
    }

    pub(super) fn create_asset_menu(&mut self, ui: &mut egui::Ui) {
        self.menu_op(ui, Folder, true);
        self.menu_op(ui, RustScript, true);
        self.menu_op(ui, AnimatorAsset, !self.workspace.playing);
        self.menu_op(ui, MaterialAsset, !self.workspace.playing);
        self.menu_op(ui, PhysicsMaterialAsset, !self.workspace.playing);
        self.menu_op(ui, TilePaletteAsset, !self.workspace.playing);
        self.menu_op(ui, ShaderAsset, !self.workspace.playing);
        self.menu_op(ui, SceneAsset, true);
        self.menu_op(
            ui,
            CreatePrefab,
            !self.workspace.playing && self.selected.is_some(),
        );
        self.menu_op(
            ui,
            CreatePrefabVariant,
            !self.workspace.playing
                && self
                    .selected
                    .and_then(|index| self.document.scene.objects.get(index))
                    .is_some_and(|object| object.prefab_source.is_some()),
        );
    }
    pub(super) fn validate_project(&mut self) {
        if self.workspace.commands.validation.is_some() {
            return;
        }
        let root = self.workspace.commands.root.clone();
        let scene = self.document.scene.clone();
        self.workspace.commands.test_report = None;
        self.workspace.commands.validation = Some(thread::spawn(move || {
            scene.validate()?;
            crate::project_data::validate_project_data(&root)?;
            crate::audio::AudioMixer2D::load(&root)?;
            let mut assets = crate::assets::Assets::default();
            let mut check_assets = |source: &Path, scene: &Scene| -> Result<()> {
                let mut problems = scene.prepare_assets(&root, &mut assets);
                problems.extend(scene.check_tile_chunks(&root));
                let (_, binding_errors) =
                    scene.spawn_with_textures(&mut hecs::World::new(), &root, &mut assets);
                problems.extend(binding_errors);
                ensure!(
                    problems.is_empty(),
                    "{}: {}",
                    source.display(),
                    problems.into_iter().collect::<Vec<_>>().join("; ")
                );
                Ok(())
            };
            check_assets(Path::new("Active scene"), &scene)?;
            let (mut count, mut prefabs) = (0, 0);
            for path in files(&root)? {
                if path
                    .extension()
                    .is_some_and(|x| x.eq_ignore_ascii_case("ron"))
                {
                    let scene = Scene::load(&path).with_context(|| path.display().to_string())?;
                    check_assets(&path, &scene)?;
                    count += 1;
                } else if path.extension().is_some_and(|ext| {
                    ext.eq_ignore_ascii_case(crate::animation::Animator2D::EXTENSION)
                }) {
                    crate::animation::Animator2D::load_asset(&path)?;
                } else if super::prefabs::is_prefab(&path) {
                    let prefab = crate::prefab::PrefabAsset::load(&path)?;
                    check_assets(&path, prefab.source_scene())?;
                    prefabs += 1;
                }
            }
            Ok(format!(
                "Validated the active scene, {count} scene files and {prefabs} prefabs"
            ))
        }));
    }
    pub(super) fn open_project_scene(&mut self, path: &Path) -> Result<bool> {
        if self.document.path() == path {
            return Ok(false);
        }
        ensure!(
            !self.workspace.playing,
            "Stop Play Mode to open another scene"
        );
        if self.document.dirty() {
            self.workspace.commands.dialog = Some(Dialog {
                op: Open,
                value: path.display().to_string(),
                prefab: None,
            });
            return Ok(false);
        }
        let scene = Scene::load(path)?;
        let asset = self.workspace.selected_asset.take();
        self.replace_scene(path.to_owned(), scene);
        self.workspace.selected_asset = asset;
        Ok(true)
    }
    pub(super) fn command_windows(&mut self, ctx: &egui::Context, changed: &mut bool) {
        if self
            .workspace
            .commands
            .validation
            .as_ref()
            .is_some_and(|j| j.is_finished())
        {
            let res = self
                .workspace
                .commands
                .validation
                .take()
                .unwrap()
                .join()
                .unwrap_or_else(|_| anyhow::bail!("Validation worker stopped"));
            match res {
                Ok(msg) => {
                    self.workspace.commands.test_report = Some((true, msg));
                    self.report(
                        Ok(()),
                        "Project checks passed. See Test Runner for the report.",
                    );
                }
                Err(e) => {
                    self.workspace.commands.test_report = Some((false, format!("{e:#}")));
                    self.report(
                        Err(anyhow::anyhow!(
                            "Project checks failed. See Test Runner for the report."
                        )),
                        "",
                    );
                }
            }
        }
        if let Some(mut dialog) = self.workspace.commands.dialog.take() {
            let mut keep = true;
            egui::Modal::new("command_dialog".into()).show(ctx, |ui| {
                ui.heading(dialog.op.label());
                ui.label(
                    if dialog.op.creates_asset() || matches!(dialog.op, Rename | RenameAsset) {
                        "Name"
                    } else {
                        "Path"
                    },
                );
                if dialog.op.creates_asset() {
                    let directory = dialog
                        .prefab
                        .as_ref()
                        .map(|(_, dir)| dir)
                        .or(self.workspace.asset_dir.as_ref())
                        .unwrap_or(&self.workspace.commands.root);
                    ui.label(directory.display().to_string());
                }
                if dialog.op == DeleteAsset {
                    ui.label(&dialog.value);
                    ui.label("Move the selected asset to the project trash?");
                } else {
                    ui.add(egui::TextEdit::singleline(&mut dialog.value).desired_width(440.0));
                }
                if matches!(dialog.op, Build | Run) {
                    self.build_profiles_panel(ui);
                }
                #[cfg(windows)]
                if !dialog.op.creates_asset()
                    && !matches!(dialog.op, Rename | RenameAsset | DeleteAsset)
                    && ui.button("Browse...").clicked()
                {
                    let path = Path::new(&dialog.value);
                    let parent = if path.is_dir() {
                        Some(path)
                    } else {
                        path.parent()
                    };
                    let mut browser = rfd::FileDialog::new()
                        .set_title(dialog.op.label())
                        .set_directory(
                            parent
                                .filter(|p| p.is_dir())
                                .unwrap_or(&self.workspace.commands.root),
                        );
                    if matches!(
                        dialog.op,
                        Open | OpenTab | Additive | NewScene | Template | SaveAs
                    ) {
                        browser = browser.add_filter("RustyFur Scene", &["ron"]);
                    }
                    let result = match dialog.op {
                        Open | OpenTab | Additive | Import | ImportPackage => browser.pick_file(),
                        OpenProject => browser.pick_folder(),
                        _ => browser
                            .set_file_name(path.file_name().unwrap_or_default().to_string_lossy())
                            .save_file(),
                    };
                    if let Some(p) = result {
                        dialog.value = p.display().to_string();
                    }
                }
                if matches!(dialog.op, SaveAs | Template) && Path::new(&dialog.value).exists() {
                    ui.colored_label(Color32::YELLOW, "Apply replaces this file.");
                }
                let replace = matches!(dialog.op, NewProject | OpenProject | NewScene | Open)
                    && self.document.dirty();
                if replace {
                    ui.colored_label(Color32::YELLOW, "The current scene has unsaved edits.");
                }
                let save_and_open = replace && ui.button("Save edits and continue").clicked();
                let saved = if save_and_open {
                    let result = self.document.save();
                    let ok = result.is_ok();
                    if !ok {
                        self.report(result, "");
                    }
                    ok
                } else {
                    false
                };
                let apply = ui
                    .button(if replace {
                        "Discard edits and continue"
                    } else {
                        "Apply"
                    })
                    .clicked();
                if ui.button("Cancel").clicked() {
                    keep = false;
                }
                if apply || saved {
                    let path = Path::new(dialog.value.trim());
                    let result = if let Some((prefab, directory)) = &dialog.prefab {
                        self.create_project_asset(dialog.op, directory, path, Some(prefab))
                            .map(|()| false)
                    } else {
                        self.execute_path(dialog.op, path)
                    };
                    match result {
                        Ok(c) => {
                            *changed |= c;
                            keep = false;
                            self.report(Ok(()), dialog.op.label());
                        }
                        Err(e) => self.report(Err(e), ""),
                    }
                }
                if self.failed {
                    ui.colored_label(Color32::LIGHT_RED, &self.status);
                }
            });
            if keep {
                self.workspace.commands.dialog = Some(dialog);
            }
        }
        if let Some(title) = self.workspace.commands.window {
            let mut open = true;
            egui::Window::new(title)
                .open(&mut open)
                .show(ctx, |ui| match title {
                    "Asset Dependencies" => self.asset_dependencies_window(ui),
                    "Preferences" | "Project Settings" => {
                        if ui.button("Save settings").clicked() {
                            let result = self.save_settings();
                            self.report(result, "Project settings saved");
                        }
                        ui.label(self.workspace.commands.root.display().to_string());
                        ui.checkbox(&mut self.workspace.grid, "Scene grid");
                        ui.checkbox(&mut self.workspace.snap, "Snap transforms");
                        ui.checkbox(&mut self.workspace.gizmos, "Show gizmos");
                        ui.add(
                            egui::Slider::new(&mut self.workspace.camera.height, 1.0..=150.0)
                                .text("Scene camera height"),
                        );
                    }
                    "Shortcuts" => self.shortcuts_window(ui),
                    "Selection Groups" => self.selection_groups_window(ui),
                    _ => {
                        ui.label(self.workspace.commands.root.display().to_string());
                        ui.label(format!(
                            "{} scene objects",
                            self.document.scene.objects.len()
                        ));
                        if ui.button("Validate project").clicked() {
                            self.validate_project();
                        }
                        ui.label(&self.status);
                    }
                });
            if !open {
                self.workspace.commands.window = None;
                self.workspace.shortcut_capture = None;
            }
        }
    }

    pub(super) fn modal_open(&self) -> bool {
        self.workspace.commands.dialog.is_some()
            || self.workspace.shortcut_capture.is_some()
            || self.workspace.prefab_update.is_some()
            || self.close_prompt
            || self.script_prompt_open()
    }
    fn menu_op(&mut self, ui: &mut egui::Ui, op: Operation, enabled: bool) {
        if item(ui, op.label(), enabled) {
            self.dialog(op);
        }
    }
    fn refresh(&mut self) {
        self.workspace.reload_sprite_images = true;
        let dir = self
            .workspace
            .asset_dir
            .as_ref()
            .unwrap_or(&self.workspace.commands.root)
            .clone();
        let result = self.workspace.refresh_assets(&dir);
        self.report(result, "Assets refreshed");
    }
    pub fn import_dropped_asset(&mut self, path: &Path) {
        if self.workspace.playing || self.modal_open() {
            return;
        }
        let dir = self
            .workspace
            .asset_dir
            .clone()
            .unwrap_or_else(|| self.project_asset_root().to_owned());
        let result = self.import_project_file(path, &dir);
        if result.is_ok() {
            self.show_panel(Panel::Project);
        }
        self.report(result, "Imported asset");
    }

    fn import_project_file(&mut self, source: &Path, dir: &Path) -> Result<()> {
        let root = self.project_asset_root().canonicalize()?;
        ensure!(
            dir.canonicalize()?.starts_with(root),
            "Choose a destination inside Assets"
        );
        ensure!(source.is_file(), "Choose a file to import");
        let target = dir.join(source.file_name().context("Select a file")?);
        copy_new(source, &target)
            .with_context(|| format!("Import {} to {}", source.display(), target.display()))?;
        self.workspace.reload_sprite_images = true;
        self.workspace.refresh_assets(dir)?;
        self.workspace.reveal_asset = Some(target);
        Ok(())
    }

    fn reimport_asset(&mut self, path: &Path) -> Result<()> {
        let root = self.project_asset_root().canonicalize()?;
        let path = path.canonicalize()?;
        ensure!(
            path.starts_with(&root) && path.is_file(),
            "Choose a file inside Assets"
        );
        ensure!(
            path != self
                .workspace
                .commands
                .atlas
                .canonicalize()
                .unwrap_or_default(),
            "Restart the editor to reload the project atlas"
        );
        let extension = path
            .extension()
            .and_then(|value| value.to_str())
            .unwrap_or_default()
            .to_ascii_lowercase();
        match extension.as_str() {
            "png" => {
                crate::assets::TextureAsset::load(&path)?;
            }
            "prefab" => {
                crate::prefab::PrefabAsset::load(&path)?;
            }
            "ron" => {
                Scene::load(&path)?;
            }
            "wav" | "mp3" | "ogg" => {
                crate::audio::AudioClip2D::from_asset_path(&root, &path)?.check(&root)?;
            }
            crate::animation::Animator2D::EXTENSION => {
                crate::animation::Animator2D::load_asset(&path)?;
            }
            "rfpalette" => {
                let _: crate::tiles::TilePalette2D = crate::project_data::load_at(&path)?;
            }
            crate::physics::PhysicsMaterial2D::EXTENSION => {
                let asset = crate::assets::relative_asset_path(&root, &path)?;
                crate::physics::PhysicsMaterial2D::load(&root, &asset)?;
                self.workspace.physics_material_editor = None;
            }
            "rfmaterial" => {
                let asset = crate::assets::relative_asset_path(&root, &path)?;
                crate::render_components::SpriteMaterial2D::load_asset(&root, &asset)?;
                self.workspace.material_editor = None;
            }
            "rs" | "txt" | "md" | "wgsl" => {
                fs::read_to_string(&path)?;
            }
            _ => anyhow::bail!("This asset type has no reimport handler"),
        }
        let dir = self.workspace.asset_dir.clone().unwrap_or(root);
        self.workspace.refresh_assets(&dir)?;
        self.workspace.thumbnail = None;
        self.workspace.reload_sprite_images = true;
        Ok(())
    }
    fn show_link(&mut self, ui: &mut egui::Ui, label: &str, url: &str) {
        if item(ui, label, true) {
            self.report(shell_open(url.as_ref()), "Opened in browser");
        }
    }
    pub(super) fn init_project_root(&mut self) {
        if self.workspace.commands.root.as_os_str().is_empty() {
            let root = self
                .document
                .path
                .parent()
                .unwrap_or(Path::new("."))
                .to_owned();
            self.workspace.commands.atlas = root.join("atlas.png");
            self.workspace.commands.root = root;
            self.read_settings();
            self.workspace
                .commands
                .recent
                .push(self.document.path.clone());
        }
    }
    pub(super) fn menu_bar(&mut self, ctx: &egui::Context, changed: &mut bool) {
        self.init_project_root();
        let edit = !self.workspace.playing;
        let selected = edit
            && self
                .selected
                .is_some_and(|i| i < self.document.scene.objects.len());
        if edit && !ctx.wants_keyboard_input() && !self.modal_open() {
            if self.shortcut_pressed(ctx, Shortcut::Build) {
                self.dialog(Build);
            }
            if self.shortcut_pressed(ctx, Shortcut::BuildRun) {
                self.dialog(Run);
            }
            if self.shortcut_pressed(ctx, Shortcut::NewObject) {
                *changed |= self.add_object(crate::scene::ObjectKind::Empty, "GameObject");
            }
            let events = ctx.input(|i| i.events.clone());
            for event in events {
                match event {
                    egui::Event::Cut => *changed |= self.copy_selection(ctx, true),
                    egui::Event::Copy => *changed |= self.copy_selection(ctx, false),
                    egui::Event::Paste(text) => {
                        if let Some(data) = text.strip_prefix("RustyFur2D Scene\n") {
                            if let Ok(branch) = ron::from_str::<Scene>(data) {
                                if !branch.objects.is_empty() && branch.validate().is_ok() {
                                    self.workspace.commands.clipboard = Some(branch);
                                    *changed |= self.paste_selection();
                                }
                            }
                        }
                    }
                    _ => {}
                }
            }
            if self.shortcut_pressed(ctx, Shortcut::Refresh) {
                self.refresh();
            }
            for (key, op) in [(Shortcut::NewScene, NewScene), (Shortcut::OpenScene, Open)] {
                if self.shortcut_pressed(ctx, key) {
                    self.dialog(op);
                }
            }
            if self.shortcut_pressed(ctx, Shortcut::SaveAs) {
                self.dialog(SaveAs);
            }
        }
        let editor_style = ctx.style();
        let mut menu_style = (*editor_style).clone();
        menu_style.visuals = egui::Visuals::light();
        menu_style.visuals.window_fill = Color32::from_gray(248);
        menu_style.visuals.override_text_color = Some(Color32::from_gray(25));
        ctx.set_style(menu_style);
        egui::TopBottomPanel::top("main_menu")
            .exact_height(24.0)
            .frame(
                egui::Frame::NONE
                    .fill(Color32::from_gray(248))
                    .inner_margin(egui::Margin::symmetric(5, 1)),
            )
            .show(ctx, |ui| {
                egui::menu::bar(ui, |ui| {
                    ui.menu_button("File", |ui| self.file_menu(ui, edit));
                    ui.menu_button("Edit", |ui| {
                        self.edit_menu(ui, ctx, changed, edit, selected)
                    });
                    ui.menu_button("Assets", |ui| self.assets_menu(ui, edit, changed));
                    ui.menu_button("GameObject", |ui| {
                        self.gameobject_menu(ui, changed, edit, selected)
                    });
                    ui.menu_button("Component", |ui| self.component_menu(ui, changed, selected));
                    ui.menu_button("Services", |ui| self.services_menu(ui));
                    ui.menu_button("Jobs", |ui| self.jobs_menu(ui));
                    ui.menu_button("Window", |ui| self.window_menu(ui, ctx));
                    ui.menu_button("Help", |ui| self.help_menu(ui));
                });
            });
        ctx.set_style(editor_style);
    }
    fn file_menu(&mut self, ui: &mut egui::Ui, edit: bool) {
        if item(ui, &self.shortcut_label(ui.ctx(), Shortcut::NewScene), edit) {
            self.dialog(NewScene);
        }
        if item(
            ui,
            &self.shortcut_label(ui.ctx(), Shortcut::OpenScene),
            edit,
        ) {
            self.dialog(Open);
        }
        self.menu_op(ui, OpenTab, edit && self.pending_scene.is_none());
        ui.menu_button("Open Recent Scene", |ui| {
            for path in self.workspace.commands.recent.clone() {
                if item(ui, &path.display().to_string(), edit) {
                    self.workspace.commands.dialog = Some(Dialog {
                        op: Open,
                        value: path.display().to_string(),
                        prefab: None,
                    });
                }
            }
        });
        ui.separator();
        if item(ui, &self.shortcut_label(ui.ctx(), Shortcut::Save), true) {
            self.save_document();
        }
        if item(ui, &self.shortcut_label(ui.ctx(), Shortcut::SaveAs), edit) {
            self.dialog(SaveAs);
        }
        self.menu_op(ui, Template, true);
        ui.separator();
        self.menu_op(ui, NewProject, edit);
        self.menu_op(ui, OpenProject, edit);
        if item(ui, "Save Project", true) {
            let result = self.save_open_scenes().and_then(|_| self.save_settings());
            self.report(result, "Project saved");
        }
        ui.separator();
        if item(ui, &self.shortcut_label(ui.ctx(), Shortcut::Build), true) {
            self.dialog(Build);
        }
        if item(ui, &self.shortcut_label(ui.ctx(), Shortcut::BuildRun), true) {
            self.dialog(Run);
        }
        ui.separator();
        if item(ui, "Exit", true) && self.request_close() {
            self.exit_requested = true;
        }
    }
    fn copy_selection(&mut self, ctx: &egui::Context, cut: bool) -> bool {
        let roots = self.selection_roots();
        if roots.is_empty() {
            return false;
        }
        let scene = &self.document.scene;
        let indices: Vec<_> = (0..scene.objects.len())
            .filter(|&index| {
                roots
                    .iter()
                    .any(|&root| root == index || scene.descends_from(index, root))
            })
            .collect();
        self.workspace.commands.clipboard = Some(scene.subset(&indices));
        if let Ok(text) = ron::to_string(self.workspace.commands.clipboard.as_ref().unwrap()) {
            ctx.copy_text(format!("RustyFur2D Scene\n{text}"));
        }
        cut && self.delete()
    }
    fn paste_selection(&mut self) -> bool {
        let Some(branch) = self.workspace.commands.clipboard.clone() else {
            return false;
        };
        let mut next = self.document.scene.clone();
        let inserted = next.objects.len();
        let roots: Vec<_> = branch
            .objects
            .iter()
            .enumerate()
            .filter(|(_, object)| object.parent.is_none())
            .map(|(index, _)| index + inserted)
            .collect();
        next.append_scene(branch);
        if !self.apply_edit(next) {
            return false;
        }
        self.select_only(roots.first().copied());
        self.secondary_selection.extend(roots.into_iter().skip(1));
        self.workspace.selected_asset = None;
        true
    }
    fn edit_menu(
        &mut self,
        ui: &mut egui::Ui,
        ctx: &egui::Context,
        changed: &mut bool,
        edit: bool,
        selected: bool,
    ) {
        if item(
            ui,
            &self.shortcut_label(ui.ctx(), Shortcut::Undo),
            edit && !self.document.undo.is_empty(),
        ) {
            *changed |= self.document.undo();
        }
        if item(
            ui,
            &self.shortcut_label(ui.ctx(), Shortcut::Redo),
            edit && !self.document.redo.is_empty(),
        ) {
            *changed |= self.document.redo();
        }
        ui.separator();
        for label in ["Cut", "Copy"] {
            if item(ui, label, selected) {
                *changed |= self.copy_selection(ctx, label == "Cut");
            }
        }
        if item(
            ui,
            "Paste",
            edit && self.workspace.commands.clipboard.is_some(),
        ) {
            *changed |= self.paste_selection();
        }
        ui.menu_button("Paste Special", |ui| {
            if item(
                ui,
                "Paste Transform",
                selected && self.workspace.commands.clipboard.is_some(),
            ) {
                let mut next = self.document.scene.clone();
                let index = self.selected.unwrap();
                let before = next.objects[index].transform;
                next.objects[index].transform =
                    self.workspace.commands.clipboard.as_ref().unwrap().objects[0].transform;
                next.move_children(index, before);
                *changed |= self.apply_edit(next);
            }
        });
        if item(
            ui,
            &self.shortcut_label(ui.ctx(), Shortcut::Duplicate),
            selected,
        ) {
            *changed |= self.duplicate();
        }
        self.menu_op(ui, Rename, selected);
        if item(
            ui,
            &self.shortcut_label(ui.ctx(), Shortcut::Delete),
            selected,
        ) {
            *changed |= self.delete();
        }
        ui.separator();
        if item(ui, "Frame Selected in Scene", selected) {
            self.focus_selection();
        }
        if item(ui, "Deselect All", true) {
            self.select_only(None);
            self.workspace.selected_asset = None;
        }
        if item(ui, "Select All", !self.document.scene.objects.is_empty()) {
            self.select_object(0, false);
            self.secondary_selection
                .extend(1..self.document.scene.objects.len());
        }
        if item(
            ui,
            "Invert Selection",
            !self.document.scene.objects.is_empty(),
        ) {
            let mut opposite = (0..self.document.scene.objects.len())
                .filter(|&index| !self.is_selected(index))
                .collect::<Vec<_>>();
            self.select_only(opposite.pop());
            self.secondary_selection.extend(opposite);
            self.workspace.selected_asset = None;
        }
        ui.menu_button("Search", |ui| {
            if item(ui, "Project", true) {
                self.show_panel(Panel::Project);
                ctx.memory_mut(|m| m.request_focus("project_search".into()));
            }
        });
        ui.menu_button("Play Mode", |ui| {
            if item(ui, "Play / Stop", true) {
                self.toggle_play();
            }
            if item(ui, "Pause", self.workspace.playing) {
                self.paused = !self.paused;
            }
            if item(ui, "Step", self.workspace.playing && self.paused) {
                self.workspace.step = true;
            }
        });
        ui.separator();
        for title in [
            "Selection Groups",
            "Project Settings",
            "Preferences",
            "Shortcuts",
        ] {
            if item(ui, title, true) {
                self.workspace.commands.window = Some(title);
            }
        }
    }
    fn assets_menu(&mut self, ui: &mut egui::Ui, edit: bool, changed: &mut bool) {
        ui.menu_button("Create", |ui| self.create_asset_menu(ui));
        let asset = self.workspace.selected_asset.clone();
        if item(ui, "Show in Explorer", true) {
            let path = asset
                .as_ref()
                .map(|a| {
                    if a.directory {
                        a.path.as_path()
                    } else {
                        a.path.parent().unwrap()
                    }
                })
                .unwrap_or(&self.workspace.commands.root);
            let result = shell_open(path.as_os_str());
            self.report(result, "Opened asset folder");
        }
        if item(ui, "Open", asset.is_some()) {
            let entry = asset.clone().unwrap();
            if entry.directory {
                self.workspace.reveal_asset = Some(entry.path.clone());
            }
            match self.open_project_asset(ui.ctx(), entry) {
                Ok(rebuild) => *changed |= rebuild,
                Err(e) => self.report(Err(e), ""),
            }
        }
        self.menu_op(ui, Additive, edit);
        let unlocked = asset.as_ref().is_some_and(|a| {
            !self.workspace.commands.atlas.starts_with(&a.path)
                && !self.document.path.starts_with(&a.path)
        });
        self.menu_op(ui, DeleteAsset, unlocked);
        self.menu_op(ui, RenameAsset, unlocked);
        if item(ui, "Copy Path", asset.is_some()) {
            ui.ctx()
                .copy_text(asset.as_ref().unwrap().path.display().to_string());
        }
        ui.menu_button("Import Package", |ui| self.menu_op(ui, ImportPackage, true));
        ui.menu_button("Export", |ui| self.menu_op(ui, ExportPackage, true));
        self.menu_op(ui, Export, asset.as_ref().is_some_and(|a| !a.directory));
        self.menu_op(ui, Import, true);
        ui.separator();
        if item(ui, "Refresh", true) {
            self.refresh();
        }
        if item(
            ui,
            "Find References and Dependencies",
            asset.as_ref().is_some_and(|entry| !entry.directory),
        ) {
            if let Some(asset) = &asset {
                self.scan_asset_dependencies(&asset.path);
                self.workspace.commands.window = Some("Asset Dependencies");
            }
        }
        if item(
            ui,
            "Reimport Selected",
            asset.as_ref().is_some_and(|entry| !entry.directory),
        ) {
            if let Some(asset) = &asset {
                let result = self.reimport_asset(&asset.path);
                self.report(result, "Asset reimported");
            }
        }
        if item(ui, "Properties...", asset.is_some()) {
            self.show_panel(Panel::Inspector);
        }
    }
    fn gameobject_menu(
        &mut self,
        ui: &mut egui::Ui,
        changed: &mut bool,
        edit: bool,
        selected: bool,
    ) {
        if item(ui, "Camera", edit) {
            *changed |= self.add_object(crate::scene::ObjectKind::Camera { height: 18. }, "Camera");
        }
        if item(ui, "Create Empty", edit) {
            *changed |= self.add_object(crate::scene::ObjectKind::Empty, "GameObject");
        }
        if item(ui, "Create Empty Child", selected) {
            let parent = self.selected.unwrap();
            let mut next = self.document.scene.clone();
            let mut child = next.objects[parent].clone();
            child.name = "GameObject".into();
            child.kind = crate::scene::ObjectKind::Empty;
            child.animation = None;
            child.animator = None;
            child.set_camera_height(None);
            child.collider = None;
            child.circle_collider = None;
            child.capsule_collider = None;
            child.polygon_collider = None;
            child.edge_collider = None;
            child.platform_effector = None;
            child.trigger_zone = false;
            child.rust_scripts.clear();
            child.material = None;
            child.collision_settings = None;
            child.physics_material.clear();
            child.prefab_source = None;
            child.prefab_origin = None;
            child.sprite_image = None;
            child.audio_source = None;
            child.audio_listener = None;
            child.body = None;
            child.force = None;
            child.light = None;
            child.sprite_library = None;
            child.sprite_resolver = None;
            child.grid = None;
            child.tilemap = None;
            child.transform = Transform::at(next.objects[parent].transform.position);
            child.active = true;
            child.parent = Some(parent);
            next.objects.push(child);
            self.select_only(Some(next.objects.len() - 1));
            *changed |= self.apply_edit(next);
        }
        if item(ui, "Create Empty Parent", selected) {
            let index = self.selected.unwrap();
            let mut next = self.document.scene.clone();
            let mut parent = next.objects[index].clone();
            parent.name = "Parent".into();
            parent.kind = crate::scene::ObjectKind::Empty;
            parent.animation = None;
            parent.animator = None;
            parent.set_camera_height(None);
            parent.collider = None;
            parent.circle_collider = None;
            parent.capsule_collider = None;
            parent.polygon_collider = None;
            parent.edge_collider = None;
            parent.platform_effector = None;
            parent.trigger_zone = false;
            parent.prefab_source = None;
            parent.prefab_origin = None;
            parent.sprite_image = None;
            parent.audio_source = None;
            parent.audio_listener = None;
            parent.body = None;
            parent.force = None;
            parent.light = None;
            parent.sprite_library = None;
            parent.sprite_resolver = None;
            parent.grid = None;
            parent.tilemap = None;
            parent.active = true;
            let id = next.objects.len();
            next.objects.push(parent);
            next.objects[index].parent = Some(id);
            self.select_only(Some(id));
            *changed |= self.apply_edit(next);
        }
        ui.menu_button("Make Parent", |ui| {
            if let Some(index) = self.selected.filter(|_| selected) {
                let mut parent = None;
                for (i, o) in self.document.scene.objects.iter().enumerate() {
                    if i != index
                        && !self.document.scene.descends_from(i, index)
                        && item(ui, &format!("{} ({})", o.name, i + 1), true)
                    {
                        parent = Some(i);
                    }
                }
                if let Some(parent) = parent {
                    let mut next = self.document.scene.clone();
                    next.objects[index].parent = Some(parent);
                    *changed |= self.apply_edit(next);
                }
            }
        });
        if item(
            ui,
            "Clear Parent",
            selected
                && self
                    .selected
                    .and_then(|i| self.document.scene.objects.get(i))
                    .is_some_and(|o| o.parent.is_some()),
        ) {
            let mut next = self.document.scene.clone();
            next.objects[self.selected.unwrap()].parent = None;
            *changed |= self.apply_edit(next);
        }
        if item(ui, "Toggle Active State", selected) {
            let mut next = self.document.scene.clone();
            let obj = &mut next.objects[self.selected.unwrap()];
            obj.active = !obj.active;
            *changed |= self.apply_edit(next);
        }
        ui.menu_button("2D Object", |ui| {
            if item(ui, "Point Light 2D", edit) {
                *changed |= self.add_light(false);
            }
            if item(ui, "Global Light 2D", edit) {
                *changed |= self.add_light(true);
            }

            if item(ui, "Tilemap", edit) {
                *changed |= self.add_tilemap();
            }

            ui.menu_button("Sprites", |ui| {
                if item(ui, "Square", edit) {
                    *changed |= self.add_rectangle();
                }
            });
        });
        if item(ui, "Move To View", selected) {
            let mut next = self.document.scene.clone();
            let index = self.selected.unwrap();
            let before = next.objects[index].transform;
            let pos = &mut next.objects[index].transform.position;
            pos.x = self.workspace.camera.target.x;
            pos.y = self.workspace.camera.target.y;
            next.move_children(index, before);
            *changed |= self.apply_edit(next);
        }
        if item(ui, "Align View to Selected", selected) {
            self.focus_selection();
        }
        for (label, first) in [
            ("Set as first sibling", true),
            ("Set as last sibling", false),
        ] {
            if item(ui, label, selected) {
                let mut next = self.document.scene.clone();
                let index = self.selected.unwrap();
                let mut order = (0..next.objects.len())
                    .filter(|&i| i != index)
                    .collect::<Vec<_>>();
                let dest = if first { 0 } else { order.len() };
                order.insert(dest, index);
                next = next.subset(&order);
                self.select_only(Some(dest));
                *changed |= self.apply_edit(next);
            }
        }
    }
    fn component_menu(&mut self, ui: &mut egui::Ui, changed: &mut bool, selected: bool) {
        if item(ui, "Add Component...", true) {
            self.open_components(false);
        }
        if item(ui, "Unity 2D Reference", true) {
            self.open_components(true);
        }
        ui.separator();
        self.component_shortcuts(ui, changed, selected);
    }
    fn services_menu(&mut self, ui: &mut egui::Ui) {
        if item(ui, "Explore Project", true) {
            self.workspace.commands.window = Some("Project Services");
        }
        if item(ui, "General Settings", true) {
            self.workspace.commands.window = Some("Project Settings");
        }
    }
    fn jobs_menu(&mut self, ui: &mut egui::Ui) {
        ui.menu_button("Burst", |ui| {
            if item(
                ui,
                "Run background validation",
                self.workspace.commands.validation.is_none(),
            ) {
                self.validate_project();
            }
            if item(ui, "Show job output", true) {
                self.show_panel(Panel::Inspector);
                self.show_panel(Panel::Console);
            }
        });
    }
    fn window_menu(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        ui.menu_button("Layouts", |ui| {
            if item(ui, "Default", true) {
                self.reset_layout();
            }
            if item(ui, "Save Layout", true) {
                let result = self.save_layout();
                self.report(result, "Layout saved");
            }
            if item(ui, "Load Saved Layout", true) {
                let result = self.load_layout();
                self.report(result, "Layout loaded");
            }
            if item(ui, "Maximize Scene", true) {
                self.workspace.dock = Some(egui_dock::DockState::new(vec![Panel::Scene]));
                self.workspace.view = EditorView::Scene;
            }
        });
        ui.menu_button("General", |ui| {
            for panel in [
                Panel::Scene,
                Panel::Game,
                Panel::Hierarchy,
                Panel::Inspector,
                Panel::Components,
                Panel::Project,
                Panel::Console,
                Panel::Scripts,
            ] {
                if item(ui, panel.title(), true) {
                    self.show_panel(panel);
                }
            }
        });
        ui.menu_button("2D", |ui| {
            if item(ui, "2D Window Reference", true) {
                self.show_panel(Panel::WindowReference);
            }
            ui.separator();
            for panel in [
                Panel::SpriteEditor,
                Panel::TilePalette,
                Panel::AtlasAnalyzer,
                Panel::Lighting2D,
                Panel::LightBatchingDebugger,
                Panel::SkinningEditor,
                Panel::AnimationAssetUpgrader,
                Panel::SpriteLibrary,
            ] {
                if item(ui, panel.title(), true) {
                    self.show_panel(panel);
                }
            }
        });
        ui.menu_button("Animation", |ui| {
            for panel in [
                Panel::Animation,
                Panel::Animator,
                Panel::AnimatorParameter,
                Panel::Timeline,
            ] {
                if item(ui, panel.title(), true) {
                    self.show_panel(panel);
                }
            }
        });
        ui.menu_button("Analysis", |ui| {
            for panel in [
                Panel::FrameDebugger,
                Panel::RenderingDebugger,
                Panel::RenderGraphViewer,
                Panel::InputDebugger,
                Panel::DeviceSimulator,
                Panel::TestRunner,
            ] {
                if item(ui, panel.title(), true) {
                    self.show_panel(panel);
                }
            }
            if item(ui, "Profiler", true) {
                self.show_panel(Panel::Profiler);
            }
            if item(ui, "Physics 2D", true) {
                self.show_panel(Panel::Physics2D);
            }
            if item(ui, "Frame Statistics", true) {
                self.show_panel(Panel::Game);
                self.workspace.view = EditorView::Scene;
                self.workspace.game_stats = true;
            }
        });
        ui.menu_button("Search", |ui| {
            if item(ui, "Project", true) {
                self.show_panel(Panel::Project);
                ctx.memory_mut(|m| m.request_focus("project_search".into()));
            }
        });
        ui.menu_button("Asset Management", |ui| {
            for panel in [
                Panel::PackageManager,
                Panel::AddressablesGroups,
                Panel::LocalizationTables,
                Panel::InputActions,
            ] {
                if item(ui, panel.title(), true) {
                    self.show_panel(panel);
                }
            }
            self.menu_op(ui, ImportPackage, true);
            self.menu_op(ui, ExportPackage, true);
        });
        ui.menu_button("Audio", |ui| {
            if item(ui, "Audio Mixer", true) {
                self.show_panel(Panel::AudioMixer);
            }
        });
        ui.menu_button("UI", |ui| {
            for panel in [
                Panel::UiBuilder,
                Panel::UiToolkitDebugger,
                Panel::AccessibilityHierarchyViewer,
                Panel::FontAssetCreator,
                Panel::TmpFontAssetCreator,
            ] {
                if item(ui, panel.title(), true) {
                    self.show_panel(panel);
                }
            }
        });
        ui.menu_button("Rendering", |ui| {
            if item(ui, "Shader Graph", true) {
                self.show_panel(Panel::ShaderGraph);
            }
        });
    }
    fn help_menu(&mut self, ui: &mut egui::Ui) {
        if item(ui, "About RustyFur2D", true) {
            self.workspace.about = true;
        }
        if item(ui, "Documentation", true) {
            let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../README.md");
            self.report(shell_open(path.as_os_str()), "Opened engine documentation");
        }
        for (label, url) in [
            (
                "Unity Editor Manual",
                "https://docs.unity3d.com/6000.5/Documentation/Manual/UnityManual.html",
            ),
            ("Tutorials", "https://learn.unity.com/"),
            ("Support", "https://support.unity.com/"),
            ("Discussions", "https://discussions.unity.com/"),
            (
                "Release Notes",
                "https://unity.com/releases/editor/whats-new/6000.5.11f1",
            ),
            ("Roadmap", "https://unity.com/roadmap"),
            ("Download Beta...", "https://unity.com/releases/editor/beta"),
        ] {
            self.show_link(ui, label, url);
        }
        if item(ui, "Licenses", true) {
            let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../LICENSE");
            self.report(shell_open(path.as_os_str()), "Opened license");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn animator_asset_captures_selection_and_reimports_validated_controller() -> Result<()> {
        use crate::animation::Animator2D;
        let project = tempfile::tempdir()?;
        let root = project.path();
        let mut editor = Editor::new(Scene { objects: vec![] }, root.join("main.ron"));
        editor.prepare_workspace();
        editor.add_rectangle();
        let i = editor.selected.unwrap();
        let mut controller = Animator2D::from_clip(crate::components::Animation::new(
            vec![[0.0, 0.0, 0.5, 1.0]],
            0.25,
        )?);
        controller.rename_clip(0, "Walking")?;
        editor.edit_animator(i, Some(controller.clone()));
        editor.create_project_asset(AnimatorAsset, root, Path::new("Walk"), None)?;
        let path = root.join("Walk.rfanim");
        assert_eq!(Animator2D::load_asset(&path)?, controller);
        editor.reimport_asset(&path)?;
        fs::write(&path, "(clips:[],start_clip:\"Missing\")")?;
        assert!(editor.reimport_asset(&path).is_err());
        Ok(())
    }

    #[test]
    fn filtered_build_includes_resources_and_their_external_dependencies()->Result<()>{
        let project=tempfile::tempdir()?;
        let root=project.path().join("assets");let resources=root.join("UI/Resources");
        fs::create_dir_all(&resources)?;
        let mut editor=Editor::new(Scene{objects:vec![]},root.join("main.ron"));
        editor.prepare_workspace();
        fs::write(resources.join("message.txt"),"Hello")?;
        fs::write(root.join("Tint.wgsl"),"// shader")?;
        let mut material=crate::render_components::SpriteMaterial2D::default();
        material.shader="Tint.wgsl".into();
        fs::write(resources.join("Tint.rfmaterial"),ron::to_string(&material)?)?;
        let paths=super::super::asset_dependencies::build_dependencies(&root,&editor.document,&[])?;
        assert_eq!(paths,["Tint.wgsl","UI/Resources/Tint.rfmaterial","UI/Resources/message.txt"]);
        Ok(())
    }

    #[test]
    fn physics_material_asset_affects_static_contact_and_is_included_in_build() -> Result<()> {
        use crate::components::{Rigidbody2D, Velocity};
        let project = tempfile::tempdir()?;
        let root = project.path().join("assets");
        fs::create_dir(&root)?;
        let mut editor = Editor::new(Scene { objects: vec![] }, root.join("main.ron"));
        editor.prepare_workspace();
        editor.create_project_asset(PhysicsMaterialAsset, &root, Path::new("Bounce"), None)?;
        fs::write(
            root.join("Bounce.rfphysics"),
            "(friction:0.6,restitution:0.75)",
        )?;

        let mut wall = editor.new_scene_object(crate::scene::ObjectKind::Empty, "Wall");
        wall.transform.position = Vec3::ZERO;
        wall.physics_material = "Bounce.rfphysics".into();
        wall.collider = Some(crate::components::Collider2D {
            half_extents: Vec2::splat(0.5),
        });
        let mut ball = wall.clone();
        ball.name = "Ball".into();
        ball.physics_material.clear();
        ball.transform.position.x = -2.0;
        ball.body = Some(Rigidbody2D {
            initial_velocity: Vec2::new(8.0, 0.0),
            gravity_scale: 0.0,
            ..Default::default()
        });
        editor.document.scene.objects.extend([wall, ball]);
        let mut world = hecs::World::new();
        editor.rebuild(&mut world);
        crate::physics::step_bodies(&mut world, 0.25);
        let ball = editor.preview_entities[1];
        assert_eq!(world.get::<&Velocity>(ball)?.0.x, -6.0);
        let dependencies =
            super::super::asset_dependencies::build_dependencies(&root, &editor.document, &[])?;
        assert_eq!(dependencies, ["Bounce.rfphysics"]);
        Ok(())
    }

    #[test]
    fn shared_material_is_created_resolved_and_included_in_build_dependencies() -> Result<()> {
        use crate::render_components::SpriteMaterial2D;
        let project = tempfile::tempdir()?;
        let root = project.path().join("assets");
        fs::create_dir(&root)?;
        let mut editor = Editor::new(Scene { objects: vec![] }, root.join("main.ron"));
        editor.prepare_workspace();
        editor.create_project_asset(MaterialAsset, &root, Path::new("Shared"), None)?;
        assert_eq!(
            SpriteMaterial2D::load_asset(&root, "Shared.rfmaterial")?,
            SpriteMaterial2D::default()
        );
        fs::write(
            root.join("Shared.rfmaterial"),
            r#"(shader:"tint.wgsl", unlit:true)"#,
        )?;
        editor.create_project_asset(ShaderAsset, &root, Path::new("tint"), None)?;
        wgpu::naga::front::wgsl::parse_str(&fs::read_to_string(root.join("tint.wgsl"))?)?;
        let mut sprite = editor.new_scene_object(crate::scene::ObjectKind::Sprite, "Sprite");
        sprite.material = Some(SpriteMaterial2D {
            asset: "Shared.rfmaterial".to_owned(),
            ..Default::default()
        });
        editor.document.scene.objects.push(sprite);
        let mut world = hecs::World::new();
        editor.rebuild(&mut world);
        let entity = editor.preview_entities[0];
        assert!(world.get::<&SpriteMaterial2D>(entity)?.unlit);
        assert!(world
            .get::<&crate::render_components::SpriteShader>(entity)
            .is_ok());
        let dependencies =
            super::super::asset_dependencies::build_dependencies(&root, &editor.document, &[])?;
        assert_eq!(dependencies, ["Shared.rfmaterial", "tint.wgsl"]);
        editor.document.scene.save(root.join("secondary.ron"))?;
        editor.document.scene.objects.clear();
        let filter = ["secondary.ron".to_owned()];
        let dependencies =
            super::super::asset_dependencies::build_dependencies(&root, &editor.document, &filter)?;
        assert_eq!(dependencies, ["Shared.rfmaterial", "tint.wgsl"]);
        Ok(())
    }

    #[test]
    fn dropped_file_targets_the_open_project_folder_without_overwriting() -> Result<()> {
        let project = tempfile::tempdir()?;
        let root = project.path().join("assets");
        let directory = root.join("Scripts");
        fs::create_dir_all(&directory)?;
        let source = project.path().join("movement.rs");
        fs::write(&source, "pub fn movement() {}")?;
        let mut editor = Editor::new(Scene { objects: vec![] }, root.join("main.ron"));
        editor.prepare_workspace();
        editor.workspace.refresh_assets(&directory)?;
        editor.import_dropped_asset(&source);
        let target = directory.join("movement.rs");
        assert_eq!(
            editor.workspace.reveal_asset.as_deref(),
            Some(target.as_path())
        );
        assert_eq!(fs::read_to_string(&target)?, "pub fn movement() {}");
        fs::write(&source, "changed")?;
        editor.import_dropped_asset(&source);
        assert_eq!(fs::read_to_string(&target)?, "pub fn movement() {}");
        Ok(())
    }

    #[test]
    fn package_import_keeps_sprite_ids_and_rejects_duplicates_before_installing() -> Result<()> {
        use crate::assets::Assets;
        let project = tempfile::tempdir()?;
        let root = project.path().join("assets");
        fs::create_dir(&root)?;
        let image = root.join("Character.png");
        image::RgbaImage::from_pixel(2, 2, image::Rgba([5, 10, 20, 255])).save(&image)?;
        let mut source_editor = Editor::new(Scene { objects: vec![] }, root.join("main.ron"));
        source_editor.prepare_workspace();
        assert!(source_editor.place_sprite_image(&image, Vec2::ZERO)?);
        let id = source_editor.document.scene.objects[0]
            .sprite_image
            .clone()
            .unwrap();
        source_editor.document.save()?;
        let package = project.path().join("Art.tar");
        source_editor.execute_path(ExportPackage, &package)?;
        assert!(source_editor.execute_path(ImportPackage, &package).is_err());
        assert!(!root.join("Art").exists());

        let new_root = project.path().join("Destination/assets");
        fs::create_dir_all(&new_root)?;
        let mut target_editor = Editor::new(Scene { objects: vec![] }, new_root.join("main.ron"));
        target_editor.prepare_workspace();
        assert!(!target_editor.execute_path(ImportPackage, &package)?);
        let loaded = Scene::load(new_root.join("Art/main.ron"))?;
        assert_eq!(loaded.objects[0].sprite_image.as_ref(), Some(&id));
        let path = Assets::default().resolve_sprite_path(&new_root, &id)?;
        assert_eq!(path, new_root.join("Art/Character.png").canonicalize()?);
        Ok(())
    }

    #[test]
    fn png_rename_move_and_trash_keep_the_scene_and_sidecar_consistent() -> Result<()> {
        use crate::assets::{Assets, SpriteImage};
        let project = tempfile::tempdir()?;
        let root = project.path().join("assets");
        let moved_folder = root.join("Art");
        fs::create_dir_all(&moved_folder)?;
        let old = root.join("Hero.png");
        let renamed = root.join("Hero renamed.png");
        let moved = moved_folder.join("Hero renamed.png");
        image::RgbaImage::from_pixel(2, 2, image::Rgba([240, 4, 30, 255])).save(&old)?;
        let scene_path = root.join("main.ron");
        let mut editor = Editor::new(Scene { objects: vec![] }, &scene_path);
        editor.prepare_workspace();
        assert!(editor.place_sprite_image(&old, Vec2::ZERO)?);
        editor.document.save()?;
        let source = editor.document.scene.objects[0]
            .sprite_image
            .clone()
            .unwrap();
        assert!(matches!(source, SpriteImage::Tracked { .. }));
        assert!(!editor
            .workspace
            .tree
            .values()
            .flatten()
            .any(|entry| crate::assets::is_sprite_sidecar(&entry.path)));

        editor.workspace.selected_asset = Some(AssetEntry {
            path: old.clone(),
            name: "Hero.png".into(),
            directory: false,
            bytes: 0,
        });
        assert!(!editor.execute_path(RenameAsset, Path::new("Hero renamed.png"))?);
        assert!(!editor.move_sprite_to_folder(&renamed, &moved_folder)?);
        assert!(moved.is_file());
        assert!(!old.exists() && !renamed.exists());
        let disk_scene = Scene::load(&scene_path)?;
        assert_eq!(disk_scene.objects[0].sprite_image.as_ref(), Some(&source));
        assert!(!editor.document.dirty());
        let mut textures = Assets::default();
        assert_eq!(
            textures.resolve_sprite_path(&root, &source)?,
            moved.canonicalize()?
        );
        for legacy in ["Hero.png", "Hero renamed.png"] {
            let reference = SpriteImage::Legacy(legacy.to_owned());
            assert_eq!(
                textures.resolve_sprite_path(&root, &reference)?,
                moved.canonicalize()?
            );
        }
        image::RgbaImage::from_pixel(2, 2, image::Rgba([0, 255, 0, 255])).save(&old)?;
        assert_eq!(
            &textures.sprite_texture(&root, &source)?.rgba[..4],
            &[240, 4, 30, 255]
        );

        editor.workspace.selected_asset = Some(AssetEntry {
            path: moved.clone(),
            name: "Hero renamed.png".into(),
            directory: false,
            bytes: 0,
        });
        assert!(!editor.execute_path(DeleteAsset, &moved)?);
        let trash = project.path().join(".rustyfur-trash");
        let slot = fs::read_dir(trash)?.next().unwrap()?.path();
        assert!(slot.join("Hero renamed.png").is_file());
        assert!(slot.join("Hero renamed.png.rfmeta").is_file());
        assert!(!moved.exists());
        assert!(Assets::default()
            .resolve_sprite_path(&root, &source)
            .is_err());
        Ok(())
    }

    #[test]
    fn project_captures_prefab_branch_and_opens_it_as_an_asset() -> Result<()> {
        let temp = tempfile::tempdir()?;
        let root = temp.path().to_owned();
        let folder = root.join("Props");
        fs::create_dir(&folder)?;
        let path = root.join("main.ron");
        let mut editor = Editor::new(Scene { objects: vec![] }, path.clone());
        editor.workspace.commands.root = root;
        editor.workspace.asset_dir = Some(folder.clone());
        editor.add_rectangle();
        editor.add_rectangle();
        editor.add_rectangle();
        let objects = &mut editor.document.scene.objects;
        objects[1].parent = Some(0);
        objects[1].trigger_zone = true;
        objects[1].transform.position += Vec3::new(2.0, 0.0, 1.0);
        objects[0].transform.position.z = 3.0;
        editor.selected = Some(0);
        let original = editor.document.scene.clone();

        editor.execute_path(CreatePrefab, Path::new("Obstacle"))?;
        let asset = editor.workspace.selected_asset.clone().unwrap();
        assert_eq!(asset.path, folder.join("Obstacle.prefab"));
        assert_eq!(editor.document.scene, original);
        let prefab = crate::prefab::PrefabAsset::load(&asset.path)?;
        assert_eq!(prefab.object_count(), 2);
        let instance = prefab.instantiate_at(Vec2::new(4.0, -3.0));
        assert_eq!(
            instance.objects[0].transform.position,
            Vec3::new(4.0, -3.0, 3.0)
        );
        assert_eq!(
            instance.objects[1].transform.position,
            Vec3::new(6.0, -3.0, 1.0)
        );
        assert!(instance.objects[1].trigger_zone);
        assert!(prefab.save_new(&asset.path).is_err());

        assert!(!editor.open_project_asset(&egui::Context::default(), asset.clone())?);
        assert_eq!(editor.document.path(), path);
        assert_eq!(editor.document.scene, original);
        assert!(editor.instantiate_prefab(&asset.path)?);
        assert_eq!(editor.document.scene.objects.len(), 5);
        assert_eq!(
            editor.document.scene.objects[3].prefab_source,
            Some(prefab.id())
        );
        assert_eq!(editor.document.scene.objects[4].parent, Some(3));
        editor.document.save()?;
        assert_eq!(Scene::load(path)?, editor.document.scene);
        assert!(editor.document.undo());
        assert_eq!(editor.document.scene, original);
        Ok(())
    }

    #[test]
    fn project_click_opens_scene_and_protects_unsaved_edits() -> Result<()> {
        let temp = tempfile::tempdir()?;
        let root = temp.path();
        let start = root.join("first.ron");
        let next = root.join("Second Level.RON");
        let mut editor = Editor::new(Scene { objects: vec![] }, &start);
        editor.workspace.commands.root = root.to_owned();
        editor.document.save()?;
        editor.add_rectangle();
        editor.document.scene.save(&next)?;
        let ctx = egui::Context::default();
        let entry = AssetEntry {
            path: next.clone(),
            name: "Second Level.RON".into(),
            directory: false,
            bytes: 0,
        };
        assert!(!editor.open_project_asset(&ctx, entry.clone())?);
        assert!(editor.document.dirty());
        assert_eq!(editor.document.path(), start);
        assert_eq!(
            editor.workspace.commands.dialog.take().unwrap().op.label(),
            "Open Scene"
        );
        editor.document.undo();
        assert!(editor.open_project_asset(&ctx, entry.clone())?);
        assert_eq!(editor.document.path(), next);
        assert_eq!(editor.document.scene.objects.len(), 1);
        editor.add_rectangle();
        assert!(!editor.open_project_asset(&ctx, entry)?);
        assert_eq!(editor.document.scene.objects.len(), 2);
        Ok(())
    }
    #[test]
    fn project_create_uses_selected_folder_and_preserves_scene_and_existing_assets() -> Result<()> {
        let temp = tempfile::tempdir()?;
        let root = temp.path().to_owned();
        let mut editor = Editor::new(Scene { objects: vec![] }, root.join("main.ron"));
        editor.workspace.commands.root = root.clone();
        editor.add_rectangle();
        let original = editor.document.scene.clone();
        editor.execute_path(Folder, Path::new("Scripts"))?;
        let dir = root.join("Scripts");
        editor.execute_path(RustScript, Path::new("motion"))?;
        let source = dir.join("motion.rs");
        assert_eq!(
            editor.workspace.selected_asset.as_ref().unwrap().path,
            source
        );
        assert!(fs::read_to_string(&source)?.contains("impl Behaviour for Script"));
        fs::write(&source, "// authored")?;
        assert!(editor
            .execute_path(RustScript, Path::new("motion.rs"))
            .is_err());
        assert_eq!(fs::read_to_string(source)?, "// authored");
        assert!(editor
            .execute_path(RustScript, Path::new("../motion"))
            .is_err());
        editor.execute_path(SceneAsset, Path::new("Level"))?;
        assert!(Scene::load(dir.join("Level.ron"))?.objects.is_empty());
        assert_eq!(editor.document.scene, original);
        assert!(editor.document.dirty());
        Ok(())
    }
    #[test]
    fn native_project_scene_and_package_roundtrip() -> Result<()> {
        let temp = tempfile::tempdir()?;
        let root = temp.path().join("assets");
        fs::create_dir(&root)?;
        fs::write(root.join("atlas.png"), b"test atlas")?;
        let scene = Scene { objects: vec![] };
        let first = root.join("playground.ron");
        scene.save(&first)?;
        let mut editor = Editor::new(scene, first);
        editor.workspace.commands.root = root.clone();
        editor.workspace.commands.atlas = root.join("atlas.png");
        editor.add_rectangle();
        let copy = root.join("copy.ron");
        editor.execute_path(SaveAs, &copy)?;
        assert_eq!(editor.document.path(), copy);
        editor.execute_path(Additive, &copy)?;
        assert_eq!(editor.document.scene.objects.len(), 2);
        assert!(editor.document.undo());
        let pack = temp.path().join("pack.tar");
        editor.execute_path(ExportPackage, &pack)?;
        editor.execute_path(ImportPackage, &pack)?;
        assert_eq!(
            Scene::load(root.join("pack/copy.ron"))?,
            Scene::load(&copy)?
        );
        assert!(editor.execute_path(ImportPackage, &pack).is_err());
        let project = temp.path().join("another");
        editor.execute_path(NewProject, &project)?;
        assert!(editor.document.scene.objects.is_empty());
        editor.execute_path(OpenProject, temp.path())?;
        assert_eq!(editor.workspace.commands.asset_root(), root);
        assert!(editor
            .execute_path(Open, &root.join("missing.ron"))
            .is_err());
        assert_eq!(editor.document.path(), root.join("playground.ron"));
        Ok(())
    }

    #[test]
    fn hierarchy_edits_preserve_branches_and_undo() -> Result<()> {
        let mut editor = Editor::new(Scene { objects: vec![] }, "test.ron");
        editor.add_object(crate::scene::ObjectKind::Empty, "Root");
        editor.add_rectangle();
        editor.document.scene.objects[1].parent = Some(0);
        let before = editor.document.scene.objects[0].transform;
        editor.document.scene.objects[0].transform.position.x += 5.;
        editor.document.scene.move_children(0, before);
        assert_eq!(editor.document.scene.objects[1].transform.position.x, 5.);
        editor.selected = Some(0);
        editor.duplicate();
        assert_eq!(editor.document.scene.objects[3].parent, Some(2));
        editor.selected = Some(0);
        editor.delete();
        assert_eq!(editor.document.scene.objects.len(), 2);
        assert_eq!(editor.document.scene.objects[1].parent, Some(0));
        assert!(editor.document.undo());
        assert_eq!(editor.document.scene.objects.len(), 4);
        editor.document.scene.objects[2].active = false;
        assert!(!editor.document.scene.active_in_hierarchy(3));
        editor.document.scene.objects[0].parent = Some(1);
        assert!(editor.document.scene.validate().is_err());
        Ok(())
    }

    #[test]
    fn scene_tabs_load_in_background_and_preserve_independent_dirty_state() -> Result<()> {
        let root = tempfile::tempdir()?;
        let first = root.path().join("playground.ron");
        let second = root.path().join("other.ron");
        let empty = Scene { objects: vec![] };
        empty.save(&first)?;
        empty.save(&second)?;
        let mut editor = Editor::new(empty, &first);
        editor.init_project_root();
        assert!(editor.add_rectangle());
        assert!(!editor.execute_path(OpenTab, &second)?);
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(3);
        while std::time::Instant::now() < deadline && !editor.poll_scene_tab() {
            std::thread::sleep(std::time::Duration::from_millis(1));
        }
        assert_eq!(
            editor.document.path().canonicalize()?,
            second.canonicalize()?
        );
        assert!(editor.inactive_scenes[0].dirty());
        editor.activate_scene_tab(0);
        assert_eq!(editor.document.path(), first);
        assert!(editor.document.undo());
        assert!(editor.document.scene().objects.is_empty());
        Ok(())
    }
    #[test]
    fn legacy_scene_removes_3d_geometry_and_preserves_2d_children() -> Result<()> {
        use crate::scene::ObjectKind;
        let editor = Editor::new(Scene { objects: vec![] }, "unused.ron");
        let parent = editor.new_scene_object(ObjectKind::Sprite, "Parent");
        let mut child = editor.new_scene_object(ObjectKind::Sprite, "Child");
        child.parent = Some(0);
        let scene = Scene {
            objects: vec![parent, child],
        };
        let old = ron::to_string(&scene)?.replacen(
            "kind:Sprite",
            "kind:Cube,components:[RenderAs2D((enabled:true)),EventSystem((enabled:true))]",
            1,
        );
        let parent = &scene.objects[0];
        let old_transform = ron::to_string(&parent.transform)?;
        let mut tilted = parent.transform;
        tilted.rotation = Quat::from_rotation_x(0.5) * Quat::from_rotation_z(0.25);
        tilted.scale.z = 5.0;
        let old = old.replacen(&old_transform, &ron::to_string(&tilted)?, 1);
        let path = tempfile::tempdir()?;
        let file = path.path().join("legacy.ron");
        fs::write(&file, old)?;

        let migrated = Scene::load(&file)?;
        assert_eq!(migrated.objects[0].kind, crate::scene::ObjectKind::Empty);
        assert_eq!(
            migrated.objects[0].transform.position,
            parent.transform.position
        );
        assert_eq!(migrated.objects[0].transform.scale.z, 1.0);
        assert!(
            migrated.objects[0]
                .transform
                .rotation
                .dot(Quat::from_rotation_z(0.25))
                .abs()
                > 0.9999
        );
        assert!(matches!(
            migrated.objects[0].components.as_slice(),
            [crate::object_components::ObjectComponent::EventSystem(_)]
        ));
        let mut world = hecs::World::new();
        let entities = migrated.spawn(&mut world);
        assert!(world.get::<&Sprite>(entities[0]).is_err());
        assert!(world.get::<&Sprite>(entities[1]).is_ok());
        assert_eq!(
            world.get::<&crate::components::SceneParent>(entities[1])?.0,
            entities[0]
        );
        migrated.save(&file)?;
        let contents = fs::read_to_string(&file)?;
        assert!(!contents.contains("kind: Cube") && !contents.contains("RenderAs2D"));
        Ok(())
    }

    #[test]
    fn build_packages_active_document_and_project_assets() -> Result<()> {
        let temp = tempfile::tempdir()?;
        let root = temp.path().join("assets");
        fs::create_dir(&root)?;
        fs::write(root.join("atlas.png"), b"atlas")?;
        let mut editor = Editor::new(Scene { objects: vec![] }, root.join("playground.ron"));
        editor.workspace.commands.root = root.clone();
        editor.workspace.commands.atlas = root.join("atlas.png");
        editor.add_object(crate::scene::ObjectKind::Camera { height: 16. }, "Camera");
        editor.add_object(crate::scene::ObjectKind::Sprite, "Sprite");
        let output = temp.path().join("Build");
        editor.execute_path(Build, &output)?;
        assert_eq!(
            Scene::load(output.join("assets/playground.ron"))?,
            editor.document.scene
        );
        assert_eq!(fs::read(output.join("assets/atlas.png"))?, b"atlas");
        assert!(output
            .join(format!("Player{}", std::env::consts::EXE_SUFFIX))
            .is_file());
        assert!(editor.execute_path(Build, &output).is_err());
        Ok(())
    }
}
