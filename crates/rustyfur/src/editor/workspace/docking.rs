use super::*;
use egui_dock::{DockArea, DockState, NodeIndex, TabViewer};

#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub(super) struct NativeGroup {
    tabs: Vec<Panel>,
    active: Panel,
}
impl Workspace {
    pub(super) fn native_panel_visible(&self, panel: Panel) -> bool {
        self.native_panels.iter().any(|group| group.active == panel)
    }
}

impl From<Panel> for NativeGroup {
    fn from(panel: Panel) -> Self {
        Self {
            tabs: vec![panel],
            active: panel,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub(super) enum Panel {
    Scene,
    Game,
    Project,
    Hierarchy,
    Inspector,
    Console,
    Scripts,
    SpriteEditor,
    TilePalette,
    AtlasAnalyzer,
    Animator,
    AnimatorParameter,
    AudioMixer,
    Animation,
    Profiler,
    Physics2D,
    Lighting2D,
    SpriteLibrary,
    DeviceSimulator,
    Components,
    WindowReference,
    FrameDebugger,
    RenderingDebugger,
    RenderGraphViewer,
    LightBatchingDebugger,
    InputDebugger,
    TestRunner,
    InputActions,
    LocalizationTables,
    AddressablesGroups,
    PackageManager,
    UiBuilder,
    UiToolkitDebugger,
    AccessibilityHierarchyViewer,
    FontAssetCreator,
    TmpFontAssetCreator,
    SkinningEditor,
    AnimationAssetUpgrader,
    Timeline,
    ShaderGraph,
}

impl Panel {
    pub(super) const ALL: [Self; 40] = [
        Self::Scene,
        Self::Game,
        Self::Project,
        Self::Hierarchy,
        Self::Inspector,
        Self::Console,
        Self::Scripts,
        Self::SpriteEditor,
        Self::TilePalette,
        Self::AtlasAnalyzer,
        Self::Animator,
        Self::AnimatorParameter,
        Self::AudioMixer,
        Self::Animation,
        Self::Profiler,
        Self::Physics2D,
        Self::Lighting2D,
        Self::SpriteLibrary,
        Self::DeviceSimulator,
        Self::Components,
        Self::WindowReference,
        Self::FrameDebugger,
        Self::RenderingDebugger,
        Self::RenderGraphViewer,
        Self::LightBatchingDebugger,
        Self::InputDebugger,
        Self::TestRunner,
        Self::InputActions,
        Self::LocalizationTables,
        Self::AddressablesGroups,
        Self::PackageManager,
        Self::UiBuilder,
        Self::UiToolkitDebugger,
        Self::AccessibilityHierarchyViewer,
        Self::FontAssetCreator,
        Self::TmpFontAssetCreator,
        Self::SkinningEditor,
        Self::AnimationAssetUpgrader,
        Self::Timeline,
        Self::ShaderGraph,
    ];

    pub(super) fn title(self) -> &'static str {
        match self {
            Self::Scene => "Scene",
            Self::Game => "Game",
            Self::Project => "Project",
            Self::Hierarchy => "Hierarchy",
            Self::Inspector => "Inspector",
            Self::Console => "Console",
            Self::Scripts => "Script Editor",
            Self::SpriteEditor => "Sprite Editor",
            Self::TilePalette => "Tile Palette",
            Self::AtlasAnalyzer => "Sprite Atlas Analyzer",
            Self::Animator => "Animator",
            Self::AnimatorParameter => "Animator Parameter",
            Self::AudioMixer => "Audio Mixer",
            Self::Animation => "Animation",
            Self::Profiler => "Profiler",
            Self::Physics2D => "Physics 2D",
            Self::Lighting2D => "Lighting 2D",
            Self::SpriteLibrary => "Sprite Library Editor",
            Self::Components => "Components",
            Self::WindowReference => "2D Window Reference",
            Self::DeviceSimulator => "Device Simulator",
            Self::FrameDebugger => "Frame Debugger",
            Self::RenderingDebugger => "Rendering Debugger",
            Self::RenderGraphViewer => "Render Graph Viewer",
            Self::LightBatchingDebugger => "Light Batching Debugger",
            Self::InputDebugger => "Input Debugger",
            Self::TestRunner => "Test Runner",
            Self::InputActions => "Input Actions",
            Self::LocalizationTables => "Localization Tables",
            Self::AddressablesGroups => "Addressables Groups",
            Self::PackageManager => "Package Manager",
            Self::UiBuilder => "UI Builder",
            Self::UiToolkitDebugger => "UI Toolkit Debugger",
            Self::AccessibilityHierarchyViewer => "Accessibility Hierarchy Viewer",
            Self::FontAssetCreator => "Font Asset Creator",
            Self::TmpFontAssetCreator => "TMP Font Asset Creator",
            Self::SkinningEditor => "Skinning Editor",
            Self::AnimationAssetUpgrader => "2D Animation Asset Upgrader",
            Self::Timeline => "Timeline",
            Self::ShaderGraph => "Shader Graph",
        }
    }
}

pub(super) fn default_layout() -> DockState<Panel> {
    use Panel::*;
    let mut dock = DockState::new(vec![Scene]);
    let tree = dock.main_surface_mut();
    let [wide, _] = tree.split_left(NodeIndex::root(), 0.14, vec![Project]);
    let [wide, _] = tree.split_left(wide, 0.165, vec![Hierarchy]);
    let [center, right] = tree.split_right(wide, 0.60, vec![Inspector, Components]);
    tree.split_below(right, 0.67, vec![Console]);
    tree.split_below(
        center,
        0.56,
        vec![Game, Animator, Animation, AnimatorParameter],
    );
    dock
}

struct Panels<'a> {
    editor: &'a mut Editor,
    changed: &'a mut bool,
    world: &'a hecs::World,
}

impl TabViewer for Panels<'_> {
    type Tab = Panel;

    fn title(&mut self, panel: &mut Panel) -> egui::WidgetText {
        panel.title().into()
    }

    fn ui(&mut self, ui: &mut egui::Ui, panel: &mut Panel) {
        match panel {
            Panel::Scene => self.editor.viewport_panel(ui, self.changed),
            Panel::Game => self.editor.game_panel(ui, self.world),
            Panel::Project => self.editor.project_panel(ui, self.changed),
            Panel::Hierarchy => self.editor.hierarchy_panel(ui, self.changed, self.world),
            Panel::Inspector => self.editor.inspector_panel(ui, self.changed, self.world),
            Panel::Console => self.editor.console_contents(ui),
            Panel::Scripts => self.editor.script_panel(ui),
            Panel::SpriteEditor => self.editor.sprite_editor(ui, self.changed),
            Panel::TilePalette => self.editor.tile_palette(ui, self.changed),
            Panel::AtlasAnalyzer => self.editor.atlas_analyzer(ui),
            Panel::Animator => self.editor.clip_panel(ui, self.changed, self.world, false),
            Panel::AnimatorParameter => {
                self.editor
                    .animator_parameter_panel(ui, self.changed, self.world)
            }
            Panel::Animation => self.editor.clip_panel(ui, self.changed, self.world, true),
            Panel::AudioMixer => self.editor.audio_mixer_panel(ui),
            Panel::Profiler => self.editor.profiler_panel(ui, self.world),
            Panel::Physics2D => self.editor.physics_panel(ui, self.world),
            Panel::Lighting2D => self.editor.lighting_panel(ui, self.changed),
            Panel::SpriteLibrary => self.editor.sprite_library_panel(ui, self.changed),
            Panel::DeviceSimulator => self.editor.device_simulator_panel(ui),
            Panel::Components => self.editor.components_panel(ui, self.changed),
            Panel::WindowReference => self.editor.window_reference_panel(ui),
            Panel::FrameDebugger
            | Panel::RenderingDebugger
            | Panel::RenderGraphViewer
            | Panel::LightBatchingDebugger => self.editor.render_debugger(ui, *panel),
            Panel::InputDebugger => self.editor.input_debugger(ui),
            Panel::TestRunner => self.editor.test_runner(ui),
            Panel::InputActions => self.editor.input_actions_panel(ui),
            Panel::LocalizationTables => self.editor.localization_panel(ui),
            Panel::AddressablesGroups => self.editor.addressables_panel(ui),
            Panel::PackageManager => self.editor.package_manager_panel(ui),
            Panel::UiBuilder => self.editor.ui_builder(ui),
            Panel::UiToolkitDebugger => self.editor.ui_debugger(ui, false),
            Panel::AccessibilityHierarchyViewer => self.editor.ui_debugger(ui, true),
            Panel::FontAssetCreator => self.editor.font_asset_creator(ui, false),
            Panel::TmpFontAssetCreator => self.editor.font_asset_creator(ui, true),
            Panel::SkinningEditor => self.editor.skinning_panel(ui),
            Panel::AnimationAssetUpgrader => self.editor.animation_asset_upgrader(ui, self.changed),
            Panel::Timeline => self.editor.timeline_panel(ui),
            Panel::ShaderGraph => self.editor.shader_graph_panel(ui),
        }
    }

    fn scroll_bars(&self, panel: &Panel) -> [bool; 2] {
        [
            false,
            matches!(panel, Panel::Animator | Panel::AnimatorParameter),
        ]
    }

    fn on_tab_button(&mut self, panel: &mut Panel, response: &egui::Response) {
        self.editor.record_header(*panel, response);
    }

    fn context_menu(
        &mut self,
        ui: &mut egui::Ui,
        panel: &mut Panel,
        surface: egui_dock::SurfaceIndex,
        _: NodeIndex,
    ) {
        if ui.button("Move to OS window").clicked() {
            self.editor.workspace.detach_panel = Some(*panel);
            ui.close_menu();
        }
        let action = if surface.is_main() {
            "Float panel"
        } else {
            "Dock in main window"
        };
        if ui.button(action).clicked() {
            self.editor.workspace.float_panel = Some(*panel);
            ui.close_menu();
        }
    }
}

impl Editor {
    pub fn native_panel_geometry(&self, title: &str) -> Option<crate::app::PanelGeometry> {
        self.workspace.native_geometry.get(title).copied()
    }
    pub fn remember_native_panel_geometry(
        &mut self,
        title: &str,
        geometry: crate::app::PanelGeometry,
    ) {
        if let Some(old) = self.workspace.native_geometry.get_mut(title) {
            *old = geometry;
        } else {
            self.workspace
                .native_geometry
                .insert(title.to_owned(), geometry);
        }
    }
    pub fn native_panel_titles(&self) -> Vec<&'static str> {
        if self.open {
            self.workspace
                .native_panels
                .iter()
                .map(|group| group.tabs[0].title())
                .collect()
        } else {
            vec![]
        }
    }
    pub fn dock_native_panel(&mut self, title: &str) {
        if let Some(group) = self
            .workspace
            .native_panels
            .iter()
            .find(|g| g.tabs[0].title() == title)
        {
            for panel in group.tabs.clone() {
                self.transfer_tab(panel.title(), Some(""), [0., 0.]);
            }
        }
    }

    fn record_header(&mut self, panel: Panel, response: &egui::Response) {
        let scale = response.ctx.pixels_per_point();
        let rect = response.rect.intersect(response.interact_rect);
        self.workspace.tab_headers.retain(|(p, _)| *p != panel);
        self.workspace.tab_headers.push((
            panel,
            egui::Rect::from_min_max(rect.min * scale, rect.max * scale),
        ));
    }

    pub fn tab_at(&self, host: &str, position: [f32; 2]) -> Option<&'static str> {
        self.workspace
            .tab_headers
            .iter()
            .rev()
            .find(|(p, rect)| {
                let group = self
                    .workspace
                    .native_panels
                    .iter()
                    .find(|g| g.tabs.contains(p));
                group.map_or("", |g| g.tabs[0].title()) == host && rect.contains(position.into())
            })
            .map(|(p, _)| p.title())
    }

    pub fn active_native_tab(&self, host: &str) -> Option<&'static str> {
        self.workspace
            .native_panels
            .iter()
            .find(|g| g.tabs[0].title() == host)
            .map(|g| g.active.title())
    }

    /// The empty host is the main dock. No host creates a desktop window.
    pub fn transfer_tab(&mut self, title: &str, host: Option<&str>, position: [f32; 2]) {
        let Some(panel) = Panel::ALL.into_iter().find(|p| p.title() == title) else {
            return;
        };
        let Some(dock) = self.workspace.dock.as_mut() else {
            return;
        };
        let groups = &mut self.workspace.native_panels;
        if let Some(target) = host.filter(|t| !t.is_empty()) {
            if !groups
                .iter()
                .any(|g| g.tabs[0].title() == target && !g.tabs.contains(&panel))
            {
                return;
            }
        }
        if let Some(i) = groups.iter().position(|g| g.tabs.contains(&panel)) {
            let group = &mut groups[i];
            let old = group.tabs[0];
            group.tabs.retain(|p| *p != panel);
            if group.tabs.is_empty() {
                groups.remove(i);
            } else {
                if group.active == panel {
                    group.active = group.tabs[0];
                }
                if old == panel {
                    if let Some(geometry) = self.workspace.native_geometry.get(old.title()).copied()
                    {
                        self.workspace
                            .native_geometry
                            .insert(group.tabs[0].title().into(), geometry);
                    }
                }
            }
        } else if let Some(location) = dock.find_tab(&panel) {
            dock.remove_tab(location);
        } else {
            return;
        }
        self.workspace.tab_headers.retain(|(p, _)| *p != panel);
        match host {
            None => {
                groups.push(panel.into());
                self.workspace.native_geometry.insert(
                    title.into(),
                    crate::app::PanelGeometry {
                        position: position.map(|n| n as i32),
                        size: [720, 480],
                    },
                );
            }
            Some("") => {
                let tree = dock.main_surface_mut();
                let target = tree.iter().position(|node| {
                    node.is_leaf() && node.rect().is_some_and(|r| r.contains(position.into()))
                });
                if let Some(index) = target {
                    tree[NodeIndex(index)].append_tab(panel);
                } else {
                    tree.push_to_focused_leaf(panel);
                }
            }
            Some(host) => {
                let group = groups
                    .iter_mut()
                    .find(|g| g.tabs[0].title() == host)
                    .unwrap();
                group.tabs.push(panel);
                group.active = panel;
            }
        }
    }

    pub fn native_panel_ui(&mut self, title: &str, ctx: &egui::Context, world: &mut hecs::World) {
        let Some(group) = self
            .workspace
            .native_panels
            .iter()
            .find(|g| g.tabs[0].title() == title)
        else {
            return;
        };
        let mut panel = group.active;
        let tabs = group.tabs.clone();
        let mut changed = self.workspace_shortcuts(ctx);
        if panel == Panel::Game {
            self.workspace.preview_size = None;
        }
        if panel == Panel::Scene && !ctx.input(|i| i.pointer.primary_down()) {
            self.finish_tile_stroke();
            if self.workspace.spline_drag.is_some() {
                self.finish_drag();
            }
        }

        egui::TopBottomPanel::top("native_panel_toolbar").show(ctx, |ui| {
            ui.horizontal_wrapped(|ui| {
                if ui.button("Dock in main window").clicked() {
                    self.transfer_tab(panel.title(), Some(""), [0., 0.]);
                    return;
                }
                for tab in tabs {
                    let response = ui.selectable_label(tab == panel, tab.title());
                    self.record_header(tab, &response);
                    if response.clicked() {
                        panel = tab;
                        if let Some(group) = self
                            .workspace
                            .native_panels
                            .iter_mut()
                            .find(|g| g.tabs.contains(&tab))
                        {
                            group.active = tab;
                        }
                    }
                }
            });
        });
        egui::CentralPanel::default().show(ctx, |ui| {
            let mut viewer = Panels {
                editor: self,
                changed: &mut changed,
                world,
            };
            if viewer.scroll_bars(&panel)[1] {
                egui::ScrollArea::vertical().show(ui, |ui| viewer.ui(ui, &mut panel));
            } else {
                viewer.ui(ui, &mut panel);
            }
        });
        if panel == Panel::Game && ctx.input(|i| i.pointer.any_pressed()) {
            self.workspace.game_focused = self.workspace.pointer_in_game_view;
        }
        if changed {
            self.rebuild(world);
        }
    }
    pub(super) fn show_panel(&mut self, panel: Panel) {
        self.workspace.pending_panels.push(panel);
    }

    fn window_reference_panel(&mut self, ui: &mut egui::Ui) {
        let reference = include_str!("window_reference.tsv");
        ui.heading("Unity 6.5 — 2D editor windows");
        ui.small(format!(
            "{} entries from the 2D reference",
            reference.lines().count()
        ));
        egui::ScrollArea::vertical().show(ui, |ui| {
            let mut last_category = "";
            for line in reference.lines() {
                let Some((category, entry)) = line.split_once('\t') else {
                    continue;
                };
                let Some((name, description)) = entry.split_once('\t') else {
                    continue;
                };
                if last_category != category {
                    ui.separator();
                    ui.strong(category);
                    last_category = category;
                }
                ui.horizontal_wrapped(|ui| {
                    ui.label(name).on_hover_text(description);
                    if let Some(panel) = Panel::ALL.into_iter().find(|panel| panel.title() == name)
                    {
                        if ui.small_button("Open engine panel").clicked() {
                            self.show_panel(panel);
                        }
                    } else if name == "Build Profiles" {
                        if ui.small_button("Open engine dialog").clicked() {
                            self.dialog(commands::Operation::Build);
                        }
                    } else {
                        ui.weak("Unavailable in RustyFur2D");
                    }
                });
            }
        });
    }

    pub(super) fn reset_layout(&mut self) {
        self.workspace.native_panels.clear();
        self.workspace.native_geometry.clear();
        self.workspace.dock = Some(default_layout());
    }

    fn layout_path(&self) -> PathBuf {
        self.workspace
            .commands
            .asset_root()
            .parent()
            .unwrap_or(Path::new("."))
            .join("rustyfur.layout")
    }

    pub(super) fn save_layout(&self) -> Result<()> {
        use std::io::Write;
        let path = self.layout_path();
        let mut file = tempfile::NamedTempFile::new_in(path.parent().unwrap_or(Path::new(".")))?;
        write!(
            file,
            "{}",
            ron::ser::to_string_pretty(
                &(
                    self.workspace
                        .dock
                        .as_ref()
                        .expect("Dock is available outside rendering"),
                    &self.workspace.native_panels,
                    &self.workspace.native_geometry
                ),
                Default::default()
            )?
        )?;
        file.persist(path)?;
        Ok(())
    }

    pub(super) fn load_layout(&mut self) -> Result<()> {
        let path = self.layout_path();
        if path.is_file() {
            let data = std::fs::read_to_string(path)?;
            type Layout = (
                DockState<Panel>,
                Vec<NativeGroup>,
                std::collections::BTreeMap<String, crate::app::PanelGeometry>,
            );
            let (dock, native, geometry): Layout = ron::from_str(&data)
                .or_else(|_| {
                    ron::from_str(&data).map(|(dock, native, geo): (_, Vec<Panel>, _)| {
                        (
                            dock,
                            native.into_iter().map(NativeGroup::from).collect(),
                            geo,
                        )
                    })
                })
                .or_else(|_| {
                    ron::from_str(&data).map(|(dock, native): (_, Vec<Panel>)| {
                        (
                            dock,
                            native.into_iter().map(NativeGroup::from).collect(),
                            Default::default(),
                        )
                    })
                })
                .or_else(|_| ron::from_str(&data).map(|dock| (dock, vec![], Default::default())))?;
            let mut seen = Vec::new();
            for (_, panel) in dock.iter_all_tabs() {
                anyhow::ensure!(
                    !seen.contains(panel),
                    "A panel occurs more than once in this layout"
                );
                seen.push(*panel);
            }
            for group in &native {
                anyhow::ensure!(group.tabs.contains(&group.active), "Invalid active tab");
            }
            for panel in native.iter().flat_map(|g| &g.tabs) {
                anyhow::ensure!(!seen.contains(panel), "Duplicate detached panel");
                seen.push(*panel);
            }
            self.workspace.native_panels = native;
            self.workspace.native_geometry = geometry;
            self.workspace.dock = Some(dock);
        }
        Ok(())
    }

    pub(super) fn dock_ui(&mut self, ctx: &egui::Context, changed: &mut bool, world: &hecs::World) {
        self.workspace.tab_headers.clear();
        let mut dock = self.workspace.dock.take().unwrap_or_else(default_layout);
        for panel in self.workspace.pending_panels.drain(..) {
            if let Some(group) = self
                .workspace
                .native_panels
                .iter_mut()
                .find(|g| g.tabs.contains(&panel))
            {
                group.active = panel;
                continue;
            }
            if let Some(location) = dock.find_tab(&panel) {
                dock.set_active_tab(location);
                dock.set_focused_node_and_surface((location.0, location.1));
            } else if matches!(
                panel,
                Panel::Scripts
                    | Panel::SpriteEditor
                    | Panel::TilePalette
                    | Panel::AtlasAnalyzer
                    | Panel::Profiler
                    | Panel::Physics2D
                    | Panel::Lighting2D
                    | Panel::SpriteLibrary
                    | Panel::DeviceSimulator
                    | Panel::AudioMixer
                    | Panel::WindowReference
                    | Panel::FrameDebugger
                    | Panel::RenderingDebugger
                    | Panel::RenderGraphViewer
                    | Panel::LightBatchingDebugger
                    | Panel::InputDebugger
                    | Panel::TestRunner
                    | Panel::InputActions
                    | Panel::LocalizationTables
                    | Panel::AddressablesGroups
                    | Panel::PackageManager
                    | Panel::UiBuilder
                    | Panel::UiToolkitDebugger
                    | Panel::AccessibilityHierarchyViewer
                    | Panel::FontAssetCreator
                    | Panel::TmpFontAssetCreator
                    | Panel::SkinningEditor
                    | Panel::AnimationAssetUpgrader
                    | Panel::Timeline
                    | Panel::ShaderGraph
            ) {
                let window = dock.add_window(vec![panel]);
                if let Some(state) = dock.get_window_state_mut(window) {
                    state.set_size(egui::vec2(760., 480.).min(ctx.screen_rect().size() * 0.85));
                }
            } else {
                dock.main_surface_mut().push_to_focused_leaf(panel);
            }
        }
        egui::CentralPanel::default()
            .frame(egui::Frame::NONE)
            .show(ctx, |ui| {
                let mut style = egui_dock::Style::from_egui(ui.style());
                style.overlay.overlay_type = egui_dock::OverlayType::HighlightedAreas;
                style.separator.extra = 95.0;
                style.separator.extra_interact_width = 8.0;
                DockArea::new(&mut dock)
                    .style(style)
                    .show_leaf_close_all_buttons(false)
                    .show_inside(
                        ui,
                        &mut Panels {
                            editor: self,
                            changed,
                            world,
                        },
                    );
            });
        if let Some(panel) = self.workspace.float_panel.take() {
            if let Some(location) = dock.find_tab(&panel) {
                dock.remove_tab(location);
                if location.0.is_main() {
                    dock.add_window(vec![panel]);
                } else {
                    dock.main_surface_mut().push_to_focused_leaf(panel);
                }
            }
        }
        if let Some(panel) = self.workspace.detach_panel.take() {
            if let Some(at) = dock.find_tab(&panel) {
                dock.remove_tab(at);
                self.workspace.native_panels.push(panel.into());
            }
        }
        self.workspace.dock = Some(dock);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn native_tab_transfers_preserve_groups_and_migrate_saved_layouts() -> Result<()> {
        let dir = tempfile::tempdir()?;
        let assets = dir.path().join("assets");
        std::fs::create_dir(&assets)?;
        let mut editor = Editor::new(Scene { objects: vec![] }, assets.join("main.ron"));
        editor.prepare_workspace();
        let dock = editor.workspace.dock.as_mut().unwrap();
        dock.remove_tab(dock.find_tab(&Panel::Console).unwrap());
        let legacy = ron::to_string(&(dock, vec![Panel::Console]))?;
        std::fs::write(editor.layout_path(), legacy)?;
        editor.load_layout()?;
        editor.transfer_tab("Game", None, [160., 120.]);
        editor.transfer_tab("Game", Some("Console"), [0., 0.]);
        editor.transfer_tab("Hierarchy", Some("Console"), [0., 0.]);
        editor.save_layout()?;
        editor.reset_layout();
        editor.load_layout()?;
        assert_eq!(editor.active_native_tab("Console"), Some("Hierarchy"));
        assert_eq!(editor.native_panel_titles(), ["Console"]);
        editor.transfer_tab("Console", Some(""), [0., 0.]);
        assert_eq!(editor.active_native_tab("Game"), Some("Hierarchy"));
        editor.dock_native_panel("Game");
        assert!(editor.native_panel_titles().is_empty());
        for p in [Panel::Console, Panel::Game, Panel::Hierarchy] {
            assert!(editor
                .workspace
                .dock
                .as_ref()
                .unwrap()
                .find_tab(&p)
                .is_some());
        }
        Ok(())
    }

    #[test]
    fn detached_panel_layout_roundtrips_and_redocks() -> Result<()> {
        let dir = tempfile::tempdir()?;
        let assets = dir.path().join("assets");
        std::fs::create_dir(&assets)?;
        let mut editor = Editor::new(Scene { objects: vec![] }, assets.join("main.ron"));
        editor.prepare_workspace();
        let dock = editor.workspace.dock.as_mut().unwrap();
        dock.remove_tab(dock.find_tab(&Panel::Console).unwrap());
        editor.workspace.native_panels.push(Panel::Console.into());
        editor.remember_native_panel_geometry(
            "Console",
            crate::app::PanelGeometry {
                position: [100, 200],
                size: [400, 320],
            },
        );
        editor.save_layout()?;
        editor.reset_layout();
        editor.load_layout()?;
        assert_eq!(editor.native_panel_titles(), ["Console"]);
        assert_eq!(
            editor.native_panel_geometry("Console").unwrap().size,
            [400, 320]
        );
        editor.dock_native_panel("Console");
        assert!(editor.native_panel_titles().is_empty());
        assert!(editor
            .workspace
            .dock
            .as_ref()
            .unwrap()
            .find_tab(&Panel::Console)
            .unwrap()
            .0
            .is_main());
        Ok(())
    }

    #[test]
    fn reference_entries_open_real_panels_and_all_panels_render() -> Result<()> {
        let folder = tempfile::tempdir()?;
        image::RgbaImage::new(8, 8).save(folder.path().join("atlas.png"))?;
        let mut editor = Editor::new(
            Scene { objects: vec![] },
            folder.path().join("playground.ron"),
        );
        editor.prepare_workspace();
        editor.selected = None;
        editor.begin_ui_frame();
        editor.begin_timeline_frame();
        let world = hecs::World::new();
        let ctx = egui::Context::default();
        let reference = include_str!("window_reference.tsv");
        for line in reference.lines() {
            let window = line.split('\t').nth(1).unwrap();
            if window == "Build Profiles" {
                continue;
            }
            let mut panel = Panel::ALL
                .into_iter()
                .find(|panel| panel.title() == window)
                .unwrap_or_else(|| panic!("Missing panel {window}"));
            let _ = ctx.run(
                egui::RawInput {
                    screen_rect: Some(Rect::from_min_size(Pos2::ZERO, egui::vec2(840.0, 600.0))),
                    ..Default::default()
                },
                |ctx| {
                    egui::CentralPanel::default().show(ctx, |ui| {
                        Panels {
                            editor: &mut editor,
                            changed: &mut false,
                            world: &world,
                        }
                        .ui(ui, &mut panel);
                    });
                },
            );
        }
        Ok(())
    }

    #[test]
    fn dragging_tab_header_moves_it_to_another_panel() {
        let project = tempfile::tempdir().unwrap();
        let mut editor = Editor::new(Scene { objects: vec![] }, project.path().join("unused.ron"));
        editor.selected = None;
        editor.prepare_workspace();
        let ctx = egui::Context::default();
        let mut changed = false;
        let world = hecs::World::new();
        let mut frame = |editor: &mut Editor, events: Vec<egui::Event>| {
            let input = egui::RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, egui::vec2(1280., 800.))),
                events,
                ..Default::default()
            };
            let _ = ctx.run(input, |ctx| editor.dock_ui(ctx, &mut changed, &world));
        };
        frame(&mut editor, vec![]);
        frame(&mut editor, vec![]);
        let dock = editor.workspace.dock.as_ref().unwrap();
        let (_, inspector, _) = dock.find_tab(&Panel::Inspector).unwrap();
        let rect = dock.main_surface()[inspector].rect().unwrap();
        let (_, project, _) = dock.find_tab(&Panel::Project).unwrap();
        let source = dock.main_surface()[project].rect().unwrap().left_top() + egui::vec2(40., 10.);
        let destination = rect.left_top() + egui::vec2(125., 10.);
        let button = |pos, pressed| egui::Event::PointerButton {
            pos,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        };
        frame(&mut editor, vec![egui::Event::PointerMoved(source)]);
        frame(&mut editor, vec![button(source, true)]);
        frame(
            &mut editor,
            vec![egui::Event::PointerMoved(source + egui::vec2(55., 0.))],
        );
        frame(&mut editor, vec![egui::Event::PointerMoved(destination)]);
        for _ in 0..5 {
            frame(&mut editor, vec![]);
        }
        frame(&mut editor, vec![button(destination, false)]);
        frame(&mut editor, vec![]);
        let dock = editor.workspace.dock.as_ref().unwrap();
        let inspector = dock.find_tab(&Panel::Inspector).unwrap();
        let project = dock.find_tab(&Panel::Project).unwrap();
        assert_eq!((inspector.0, inspector.1), (project.0, project.1));
    }

    #[test]
    fn layout_round_trips_docked_and_floating_panels() -> Result<()> {
        let mut dock = default_layout();
        dock.add_window(vec![Panel::Scripts]);
        let saved = ron::to_string(&dock)?;
        let loaded: DockState<Panel> = ron::from_str(&saved)?;
        for panel in Panel::ALL {
            assert_eq!(loaded.find_tab(&panel), dock.find_tab(&panel));
        }
        Ok(())
    }
}
