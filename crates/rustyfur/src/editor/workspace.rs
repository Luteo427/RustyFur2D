mod animation_editor;
mod animation_parameters;
mod asset_dependencies;
mod audio_editor;
mod build_profiles;
mod canvas_runtime;
mod commands;
mod component_editor;
mod curve_editor;
mod diagnostics;
mod docking;
mod font_tools;
mod hierarchy;
mod inspector;
mod logic_fields;
mod object_component_fields;
mod package_registry;
mod prefabs;
mod project;
mod project_tools;
mod scripts;
mod selection_groups;
mod shader_graph;
mod shortcuts;
mod skinning;
mod sprite_assets;
mod timeline;
mod toolbar;
mod tools2d;
pub(super) mod ui_tools;
mod viewport;

use super::*;
use crate::camera::Camera;
use docking::Panel;
use egui::{Color32, Pos2, Rect, Sense, Stroke};
use shortcuts::Action as Shortcut;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum EditorView {
    Scene,
    Game,
}
#[derive(Clone, Copy, PartialEq, Eq)]
enum Tool {
    Hand,
    Move,
    Rotate,
    Scale,
}
#[derive(Clone)]
struct AssetEntry {
    path: PathBuf,
    name: String,
    directory: bool,
    bytes: u64,
}
struct DragEdit {
    before: Scene,
    index: usize,
    start: Pos2,
    axis: Option<usize>,
    pivot: Vec3,
    tool: Tool,
}

struct SplineDrag {
    before: Scene,
    object: usize,
    knot: usize,
}

pub struct Workspace {
    pub view: EditorView,
    pub camera: Camera,
    gameplay_camera: Camera,
    pub playing: bool,
    pub gizmos: bool,
    pub viewport: Rect,
    pub texture: Option<egui::TextureId>,
    pub preview_texture: Option<egui::TextureId>,
    pub preview_size: Option<egui::Vec2>,
    game_aspect: usize,
    game_stats: bool,
    pointer_in_game_view: bool,
    device_simulator: tools2d::DeviceSimulator,
    pub game_focused: bool,
    pub step: bool,
    tool: Tool,
    center_pivot: bool,
    grid: bool,
    snap: bool,
    search: String,
    live_hierarchy: bool,
    asset_search: String,
    console_search: String,
    console_collapse: bool,
    console_levels: [bool; 3],
    components: component_editor::ComponentPicker,
    animation_selection: Option<(usize, String)>,
    show_animation_events: bool,
    animation_events: std::collections::VecDeque<String>,
    mixer: audio_editor::MixerEditor,
    logs: Vec<crate::console::ConsoleEntry>,
    trigger_events: std::collections::VecDeque<String>,
    asset_dir: Option<PathBuf>,
    tree: std::collections::BTreeMap<PathBuf, Vec<AssetEntry>>,
    selected_asset: Option<AssetEntry>,
    material_editor: Option<(PathBuf, crate::render_components::SpriteMaterial2D)>,
    physics_material_editor: Option<(PathBuf, crate::physics::PhysicsMaterial2D)>,
    reveal_asset: Option<PathBuf>,
    thumbnail: Option<egui::TextureHandle>,
    prefab_preview: Option<prefabs::PrefabPreview>,
    prefab_update: Option<prefabs::PrefabUpdate>,
    reload_sprite_images: bool,
    drag: Option<DragEdit>,
    marquee: Option<(Pos2, bool)>,
    spline_drag: Option<SplineDrag>,
    edit_spline: bool,
    about: bool,
    commands: commands::Commands,
    shortcuts: shortcuts::Shortcuts,
    shortcut_capture: Option<Shortcut>,
    selection_groups: selection_groups::SelectionGroupsEditor,
    dock: Option<egui_dock::DockState<Panel>>,
    pending_panels: Vec<Panel>,
    float_panel: Option<Panel>,
    native_panels: Vec<docking::NativeGroup>,
    tab_headers: Vec<(Panel, egui::Rect)>,
    native_geometry: std::collections::BTreeMap<String, crate::app::PanelGeometry>,
    detach_panel: Option<Panel>,
    scripts: scripts::ScriptEditor,
    tools_2d: tools2d::Tools2D,
    diagnostics: diagnostics::Diagnostics,
    project_tools: project_tools::ProjectTools,
    ui_tools: ui_tools::UiTools,
    font_tools: font_tools::FontTools,
    timeline: timeline::TimelineEditor,
    shader_graph: shader_graph::ShaderGraph,
    skinning: skinning::SkinningEditor,
}
impl Workspace {
    pub(super) fn new() -> Self {
        Self {
            view: EditorView::Scene,
            camera: Camera {
                height: 28.0,
                ..Default::default()
            },
            playing: false,
            gameplay_camera: Default::default(),
            gizmos: true,
            viewport: Rect::NOTHING,
            texture: None,
            preview_texture: None,
            preview_size: None,
            game_aspect: 0,
            game_stats: false,
            pointer_in_game_view: false,
            device_simulator: Default::default(),
            game_focused: false,
            step: false,
            tool: Tool::Move,
            center_pivot: false,
            grid: true,
            snap: false,
            search: String::new(),
            live_hierarchy: false,
            asset_search: String::new(),
            console_search: String::new(),
            console_collapse: false,
            console_levels: [true; 3],
            components: Default::default(),
            animation_selection: None,
            show_animation_events: false,
            animation_events: Default::default(),
            mixer: Default::default(),
            trigger_events: Default::default(),
            logs: Vec::new(),
            asset_dir: None,
            tree: Default::default(),
            selected_asset: None,
            material_editor: None,
            physics_material_editor: None,
            reveal_asset: None,
            thumbnail: None,
            prefab_preview: None,
            prefab_update: None,
            reload_sprite_images: false,
            drag: None,
            marquee: None,
            spline_drag: None,
            edit_spline: false,
            about: false,
            commands: Default::default(),
            shortcuts: Default::default(),
            shortcut_capture: None,
            selection_groups: Default::default(),
            dock: Some(docking::default_layout()),
            pending_panels: Vec::new(),
            float_panel: None,
            native_panels: vec![],
            tab_headers: vec![],
            native_geometry: Default::default(),
            detach_panel: None,
            scripts: Default::default(),
            tools_2d: Default::default(),
            diagnostics: Default::default(),
            project_tools: Default::default(),
            ui_tools: Default::default(),
            font_tools: Default::default(),
            timeline: Default::default(),
            shader_graph: Default::default(),
            skinning: Default::default(),
        }
    }
    pub(super) fn asset_root<'a>(&'a self, scene_path: &'a Path) -> &'a Path {
        let project = self.commands.asset_root();
        if project.as_os_str().is_empty() {
            scene_path
                .parent()
                .filter(|p| !p.as_os_str().is_empty())
                .unwrap_or(Path::new("."))
        } else {
            project
        }
    }

    pub(super) fn log(&mut self, error: bool, message: String) {
        self.push_log(crate::console::ConsoleEntry {
            level: if error {
                log::Level::Error
            } else {
                log::Level::Info
            },
            message,
            source: None,
            trace: None,
        });
    }

    fn push_log(&mut self, entry: crate::console::ConsoleEntry) {
        if self.logs.len() >= 500 {
            self.logs.remove(0);
        }
        self.logs.push(entry);
    }
    fn refresh_assets(&mut self, directory: &Path) -> Result<()> {
        let mut entries = vec![];
        let root = self.commands.asset_root();
        let mut folders = vec![root.to_owned()];
        let mut tree = std::collections::BTreeMap::new();
        while let Some(folder) = folders.pop() {
            for entry in std::fs::read_dir(&folder)? {
                let entry = entry?;
                let kind = entry.file_type()?;
                if kind.is_symlink()
                    || entry.file_name() == project_tools::PACKAGE_MARKER
                    || (!kind.is_dir() && crate::assets::is_sprite_sidecar(&entry.path()))
                {
                    continue;
                }
                if kind.is_dir() {
                    folders.push(entry.path());
                }
                entries.push(AssetEntry {
                    path: entry.path(),
                    name: entry.file_name().to_string_lossy().into(),
                    directory: kind.is_dir(),
                    bytes: entry.metadata()?.len(),
                });
            }
            entries.sort_by_cached_key(|e| (!e.directory, e.name.to_lowercase()));
            tree.insert(folder, std::mem::take(&mut entries));
        }
        self.tree = tree;
        self.asset_dir = Some(directory.to_path_buf());
        Ok(())
    }
}

impl Editor {
    fn select_only(&mut self, selection: Option<usize>) {
        self.runtime_selected = None;
        self.selected = selection;
        self.secondary_selection.clear();
    }

    fn select_object(&mut self, index: usize, toggle: bool) {
        self.runtime_selected = None;
        if toggle {
            if self.selected == Some(index) {
                self.selected = self.secondary_selection.pop_last();
            } else if !self.secondary_selection.remove(&index) {
                self.secondary_selection
                    .extend(self.selected.replace(index));
            }
        } else {
            self.select_only(Some(index));
        }
        self.workspace.selected_asset = None;
    }

    pub(super) fn selection(&self) -> impl Iterator<Item = usize> + '_ {
        self.selected
            .into_iter()
            .chain(self.secondary_selection.iter().copied())
            .filter(|&index| index < self.document.scene.objects.len())
    }

    fn selection_roots(&self) -> Vec<usize> {
        self.selection()
            .filter(|&index| {
                !self
                    .selection()
                    .any(|other| self.document.scene.descends_from(index, other))
            })
            .collect()
    }

    fn is_selected(&self, index: usize) -> bool {
        self.selected == Some(index) || self.secondary_selection.contains(&index)
    }

    pub fn prepare_workspace(&mut self) {
        self.init_project_root();
        if let Err(error) = self.load_layout() {
            self.report(Err(error), "");
        }
        let root = self.workspace.commands.asset_root().to_owned();
        if let Err(error) = self.workspace.refresh_assets(&root) {
            self.report(Err(error), "");
        }
    }
    pub fn render_camera<'a>(&'a self, game_camera: &'a Camera) -> &'a Camera {
        if self.open && self.workspace.view == EditorView::Scene {
            &self.workspace.camera
        } else {
            game_camera
        }
    }
    pub fn accepts_game_input(&self) -> bool {
        self.workspace.playing && (!self.open || self.workspace.game_focused)
    }
    fn apply_edit(&mut self, next: Scene) -> bool {
        match self.document.edit(next) {
            Ok(changed) => changed,
            Err(error) => {
                self.report(Err(error), "");
                false
            }
        }
    }
    fn add_rectangle(&mut self) -> bool {
        self.add_object(crate::scene::ObjectKind::Sprite, "Sprite")
    }
    fn add_object(&mut self, kind: crate::scene::ObjectKind, label: &str) -> bool {
        let mut next = self.document.scene.clone();
        next.objects.push(self.new_scene_object(kind, label));
        self.select_only(Some(next.objects.len() - 1));
        self.workspace.selected_asset = None;
        self.apply_edit(next)
    }
    fn new_scene_object(&self, kind: crate::scene::ObjectKind, label: &str) -> SceneObject {
        SceneObject {
            camera: None,
            pixel_perfect: None,
            circle_collider: None,
            capsule_collider: None,
            polygon_collider: None,
            edge_collider: None,
            platform_effector: None,
            trigger_zone: false,
            tag: String::new(),
            prefab_origin: None,
            prefab_source: None,
            sprite_image: None,
            audio_source: None,
            audio_listener: None,
            sprite_library: None,
            sprite_resolver: None,
            material: None,
            rust_scripts: vec![],
            collision_settings: None,
            physics_material: String::new(),
            components: vec![],
            light: None,
            embedded_assets: Default::default(),
            light_targets:None,
            body: None,
            force: None,
            grid: None,
            tilemap: None,
            parent: None,
            animation: None,
            animator: None,
            kind,
            active: true,
            name: format!("{label} {}", self.document.scene.objects.len() + 1),
            transform: Transform::at(self.workspace.camera.target.extend(0.0)),
            sprite: Sprite::solid(Vec2::splat(1.5), [0.35, 0.6, 0.7, 1.0]),
            collider: None,
        }
    }

    fn duplicate(&mut self) -> bool {
        let roots = self.selection_roots();
        if roots.is_empty() {
            return false;
        }
        let mut next = self.document.scene.clone();
        let mut copies = Vec::new();
        for index in roots {
            let mut branch = self.document.scene.branch(index);
            branch.objects[0].name.push_str(" copy");
            for object in &mut branch.objects {
                object.transform.position.x += 1.;
            }
            let new = next.append_scene(branch);
            next.objects[new].parent = next.objects[index].parent;
            copies.push(new);
        }
        if !self.apply_edit(next) {
            return false;
        }
        self.select_only(copies.pop());
        self.secondary_selection.extend(copies);
        true
    }
    fn delete(&mut self) -> bool {
        let roots = self.selection_roots();
        if roots.is_empty() {
            return false;
        }
        let scene = &self.document.scene;
        let keep = (0..scene.objects.len())
            .filter(|&i| {
                !roots
                    .iter()
                    .any(|&index| i == index || scene.descends_from(i, index))
            })
            .collect::<Vec<_>>();
        let next = scene.subset(&keep);
        self.select_only(None);
        self.apply_edit(next)
    }
    fn save_document(&mut self) {
        let result = self.document.save();
        self.report(result, "Scene saved");
    }
    fn focus_selection(&mut self) {
        if let Some(object) = self
            .selected
            .and_then(|i| self.document.scene.objects.get(i))
        {
            self.workspace.camera.target = object.transform.position.truncate();
            self.workspace.camera.height = (object.sprite.size
                * object.transform.scale.truncate().abs())
            .max_element()
            .mul_add(2.5, 2.0)
            .clamp(5.0, 100.0);
        }
    }
    fn toggle_play(&mut self) {
        self.finish_drag();
        self.finish_tile_stroke();
        self.workspace.playing = !self.workspace.playing;
        self.runtime_selected = None;
        self.paused = !self.workspace.playing;
        self.workspace.view = if self.open {
            EditorView::Scene
        } else {
            EditorView::Game
        };
        if self.open && self.workspace.playing {
            self.show_panel(Panel::Game);
        }
        self.workspace.game_focused = false;
        self.workspace.log(
            false,
            if self.workspace.playing {
                "Entered Play Mode"
            } else {
                "Stopped Play Mode; runtime state restored"
            }
            .into(),
        );
    }
    fn finish_drag(&mut self) {
        if let Some(drag) = self.workspace.spline_drag.take() {
            let next = std::mem::replace(&mut self.document.scene, drag.before);
            self.apply_edit(next);
        }
        if let Some(drag) = self.workspace.drag.take() {
            let next = self.document.scene.clone();
            self.document.scene = drag.before;
            self.apply_edit(next);
        }
    }
    fn game_panel(&mut self, ui: &mut egui::Ui, world: &hecs::World) {
        let entity_count = world.len();
        let ctx = ui.ctx().clone();
        ui.horizontal(|ui| {
            ui.label("Display 1");
            if let Some(profile) = self.workspace.device_simulator.active_profile() {
                ui.label(format!("{} × {}", profile.width, profile.height));
            } else {
                let options = ["Free Aspect", "16:9", "16:10", "4:3", "9:16"];
                egui::ComboBox::from_id_salt("game_aspect")
                    .selected_text(options[self.workspace.game_aspect])
                    .show_ui(ui, |ui| {
                        for (i, label) in options.into_iter().enumerate() {
                            ui.selectable_value(&mut self.workspace.game_aspect, i, label);
                        }
                    });
            }
            ui.toggle_value(&mut self.workspace.game_stats, "Stats");
        });
        let (area, response) =
            ui.allocate_exact_size(ui.available_size().max(egui::vec2(1., 1.)), Sense::click());
        let ratio = [
            area.width() / area.height(),
            16. / 9.,
            16. / 10.,
            4. / 3.,
            9. / 16.,
        ][self.workspace.game_aspect];
        let ratio = self
            .workspace
            .device_simulator
            .active_profile()
            .map_or(ratio, |p| p.aspect());
        let rect = self.paint_game_preview(ui, area, &response, ratio);
        self.show_runtime_ui(ui, rect, world);
        self.ui_world_raycast(ui, world, rect);
        if self.workspace.game_stats {
            let fps = 1. / ctx.input(|i| i.stable_dt.max(0.0001));
            ui.painter().text(
                rect.right_top() - egui::vec2(5., -5.),
                egui::Align2::RIGHT_TOP,
                format!("{fps:.0} FPS  |  {} entities", entity_count),
                egui::FontId::monospace(12.),
                Color32::WHITE,
            );
        }
    }

    fn paint_game_preview(
        &mut self,
        ui: &egui::Ui,
        area: Rect,
        response: &egui::Response,
        ratio: f32,
    ) -> Rect {
        let width = area.width().min(area.height() * ratio);
        let rect = Rect::from_center_size(area.center(), egui::vec2(width, width / ratio));
        ui.painter().rect_filled(area, 0., Color32::BLACK);
        let old = self.workspace.preview_size;
        if old.is_none_or(|size| size.x * size.y < rect.width() * rect.height()) {
            self.workspace.preview_size = Some(rect.size());
        }
        if let Some(texture) = self.workspace.preview_texture {
            ui.painter().image(
                texture,
                rect,
                Rect::from_min_max(Pos2::ZERO, egui::pos2(1., 1.)),
                Color32::WHITE,
            );
        }
        self.workspace.pointer_in_game_view |=
            response.hovered() && response.hover_pos().is_some_and(|pos| rect.contains(pos));
        rect
    }

    fn workspace_shortcuts(&mut self, ctx: &egui::Context) -> bool {
        let mut changed = false;
        if !self.modal_open() && !ctx.wants_keyboard_input() {
            if self.shortcut_pressed(ctx, Shortcut::Gizmos) {
                self.workspace.gizmos = !self.workspace.gizmos;
            }
            if self.shortcut_pressed(ctx, Shortcut::Workspace) {
                self.open = !self.open;
                if !self.open {
                    self.workspace.view = EditorView::Game;
                }
            }
            if self.shortcut_pressed(ctx, Shortcut::Save) {
                self.save_document();
            }
            if self.shortcut_pressed(ctx, Shortcut::Play) {
                self.toggle_play();
            }
            if !self.workspace.playing && self.open {
                if self.shortcut_pressed(ctx, Shortcut::Undo) {
                    changed |= self.document.undo();
                }
                if self.shortcut_pressed(ctx, Shortcut::Redo) {
                    changed |= self.document.redo();
                }
                if self.shortcut_pressed(ctx, Shortcut::Duplicate) {
                    changed |= self.duplicate();
                }
                if self.shortcut_pressed(ctx, Shortcut::Delete) {
                    changed |= self.delete();
                }
            }
        } else if !self.modal_open()
            && !self.script_has_focus(ctx)
            && self.shortcut_pressed(ctx, Shortcut::Save)
        {
            self.save_document();
        }
        changed
    }

    pub(super) fn workspace_ui(
        &mut self,
        ctx: &egui::Context,
        world: &mut hecs::World,
        game_camera: &mut Camera,
    ) {
        self.workspace.diagnostics.begin_frame();
        self.workspace.gameplay_camera = game_camera.clone();
        self.begin_ui_frame();
        self.begin_timeline_frame();
        self.workspace.project_tools.binding_visible = false;
        if !self.workspace.native_panel_visible(Panel::Scene)
            && self.workspace.spline_drag.is_some()
            && !ctx.input(|input| input.pointer.primary_down())
        {
            self.finish_drag();
        }
        let mut changed = false;
        self.sample_frame_interval(ctx);
        if !self.workspace.native_panel_visible(Panel::Scene)
            && !ctx.input(|i| i.pointer.primary_down())
        {
            self.finish_tile_stroke();
        }
        for entry in crate::console::drain() {
            self.workspace.push_log(entry);
        }
        changed |= self.workspace_shortcuts(ctx);
        if self.open {
            self.menu_bar(ctx, &mut changed);
            self.transport_bar(ctx);
            egui::TopBottomPanel::bottom("workspace_status")
                .exact_height(23.0)
                .show(ctx, |ui| {
                    ui.horizontal(|ui| {
                        ui.colored_label(
                            if self.failed {
                                Color32::LIGHT_RED
                            } else {
                                Color32::GRAY
                            },
                            &self.status,
                        );
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            ui.label(format!(
                                "{} entities  |  {}",
                                world.len(),
                                if self.workspace.playing {
                                    "PLAY"
                                } else {
                                    "EDIT"
                                }
                            ));
                            if self.document.dirty() {
                                ui.colored_label(Color32::from_rgb(225, 175, 70), "Unsaved scene");
                            }
                        });
                    });
                });
        }
        self.selected = self
            .selected
            .filter(|i| *i < self.document.scene.objects.len());
        if !self.workspace.native_panel_visible(Panel::Game) {
            self.workspace.preview_size = None;
        }
        changed |= self.poll_scene_tab();
        self.workspace.pointer_in_game_view = false;
        if self.open {
            self.workspace.view = EditorView::Scene;
            if !self.workspace.native_panel_visible(Panel::Scene) {
                self.workspace.viewport = Rect::from_min_size(Pos2::ZERO, egui::vec2(1., 1.));
            }
            self.dock_ui(ctx, &mut changed, world);
            if !self.workspace.native_panel_visible(Panel::Game)
                && (self.workspace.preview_size.is_none() || ctx.input(|i| i.pointer.any_pressed()))
            {
                self.workspace.game_focused = self.workspace.pointer_in_game_view;
            }
        } else {
            egui::CentralPanel::default()
                .frame(egui::Frame::NONE)
                .show(ctx, |ui| {
                    self.viewport_panel(ui, &mut changed);
                    self.show_runtime_ui(ui, self.workspace.viewport, world);
                    self.ui_world_raycast(ui, world, self.workspace.viewport);
                });
        }
        if !self.workspace.native_panel_visible(Panel::Scene)
            && !ctx.input(|i| i.pointer.primary_down())
        {
            self.finish_tile_stroke();
        }
        self.command_windows(ctx, &mut changed);
        self.prefab_update_dialog(ctx);
        if !self.close_prompt {
            self.script_close_prompt(ctx);
        }
        self.show_close_prompt(ctx);
        if self.workspace.about {
            egui::Window::new("About RustyFur2D")
                .open(&mut self.workspace.about)
                .show(ctx, |ui| {
                    ui.heading("RustyFur2D");
                    ui.label("Independent Rust engine · 2D / 2.5D");
                    ui.label("Unity-style workspace, not a Unity project/runtime implementation.");
                    ui.label("Feature status: docs/UNITY_2D_PARITY.md");
                });
        }
        let reload =
            !self.workspace.playing && std::mem::take(&mut self.workspace.reload_sprite_images);
        if reload {
            self.texture_assets = Default::default();
            self.clear_sprite_image_preview();
        }
        if changed || reload {
            self.rebuild(world);
        }
        if std::mem::take(&mut self.animation_preview_requested) {
            self.on_preview_update(world);
        } else {
            self.preview_vertices.clear();
        }
        self.highlight_selection(world);
    }
}

pub fn apply_theme(ctx: &egui::Context) {
    let mut style = (*ctx.style()).clone();
    style.visuals = egui::Visuals::dark();
    style.visuals.panel_fill = Color32::from_rgb(54, 54, 54);
    style.visuals.window_fill = Color32::from_rgb(48, 48, 48);
    style.visuals.extreme_bg_color = Color32::from_rgb(31, 31, 31);
    style.visuals.selection.bg_fill = Color32::from_rgb(48, 91, 143);
    style.visuals.selection.stroke = Stroke::new(1.0_f32, Color32::WHITE);
    style.visuals.widgets.noninteractive.fg_stroke.color = Color32::from_rgb(195, 195, 195);
    style.spacing.item_spacing = egui::vec2(6.0, 5.0);
    style.spacing.button_padding = egui::vec2(7.0, 3.0);
    ctx.set_style(style);
}
