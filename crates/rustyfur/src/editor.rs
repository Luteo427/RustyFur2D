//! Authoring state is separate from the running world: only scene objects are saved.
use crate::{
    assets::Assets,
    components::{Collider2D, Sprite, Transform},
    scene::{Scene, SceneObject},
};
use anyhow::Result;
use glam::{Quat, Vec2, Vec3};
use std::path::{Path, PathBuf};

const HISTORY_LIMIT: usize = 100;
mod workspace;
pub use workspace::apply_theme;
pub use workspace::ui_tools::{CanvasControlValue, CanvasSelectionEvent2D, GameUiEvent, GameUiValue, UiPointer2D};
pub use workspace::{EditorView, Workspace};

/// Transient marker used by the renderer; never serialized into the scene.
pub struct EditorSelection;

pub struct SceneDocument {
    scene: Scene,
    saved: Scene,
    undo: Vec<Scene>,
    redo: Vec<Scene>,
    path: PathBuf,
}
impl SceneDocument {
    pub fn new(scene: Scene, path: impl Into<PathBuf>) -> Self {
        Self {
            saved: scene.clone(),
            scene,
            undo: vec![],
            redo: vec![],
            path: path.into(),
        }
    }
    pub fn scene(&self) -> &Scene {
        &self.scene
    }
    pub fn dirty(&self) -> bool {
        self.scene != self.saved
    }
    pub fn path(&self) -> &Path {
        &self.path
    }
    pub fn edit(&mut self, next: Scene) -> Result<bool> {
        next.validate()?;
        if next == self.scene {
            return Ok(false);
        }
        if self.undo.len() == HISTORY_LIMIT {
            self.undo.remove(0);
        }
        self.undo.push(std::mem::replace(&mut self.scene, next));
        self.redo.clear();
        Ok(true)
    }
    pub fn undo(&mut self) -> bool {
        if let Some(previous) = self.undo.pop() {
            self.redo.push(std::mem::replace(&mut self.scene, previous));
            true
        } else {
            false
        }
    }
    pub fn redo(&mut self) -> bool {
        if let Some(next) = self.redo.pop() {
            self.undo.push(std::mem::replace(&mut self.scene, next));
            true
        } else {
            false
        }
    }
    pub fn save(&mut self) -> Result<()> {
        self.scene.save(&self.path)?;
        self.saved = self.scene.clone();
        Ok(())
    }
    /// A failed reload leaves the current document and history intact.
    pub fn reload(&mut self) -> Result<()> {
        let scene = Scene::load(&self.path)?;
        self.saved = scene.clone();
        self.scene = scene;
        self.undo.clear();
        self.redo.clear();
        Ok(())
    }
}

pub struct Editor {
    pub document: SceneDocument,
    inactive_scenes: Vec<SceneDocument>,
    pending_scene: Option<(PathBuf, crate::scene::SceneLoad)>,
    pub open: bool,
    pub paused: bool,
    selected: Option<usize>,
    runtime_selected: Option<hecs::Entity>,
    runtime_inspectors: Vec<RuntimeInspector>,
    secondary_selection: std::collections::BTreeSet<usize>,
    preview_entities: Vec<hecs::Entity>,
    animation_preview_requested: bool,
    preview_vertices: std::collections::HashMap<hecs::Entity, Vec<glam::Vec3>>,
    localized_scene: Option<Scene>,
    camera_director: crate::camera_rig::CameraDirector2D,
    last_game_camera: Option<crate::camera::Camera>,
    texture_assets: Assets,
    tile_instances: crate::tiles::prefab_instances::TilePrefabInstances2D,
    scene_errors: std::collections::BTreeSet<String>,
    status: String,
    failed: bool,
    close_prompt: bool,
    exit_requested: bool,
    previous_pause: bool,
    pub workspace: Workspace,
}

type DrawRuntimeComponent = dyn Fn(&mut egui::Ui, &hecs::World, hecs::Entity) + Send + Sync;

struct RuntimeInspector {
    component: std::any::TypeId,
    draw: Box<DrawRuntimeComponent>,
}

impl Editor {
    pub fn new(scene: Scene, path: impl Into<PathBuf>) -> Self {
        Self {
            document: SceneDocument::new(scene, path),
            inactive_scenes: Vec::new(),
            pending_scene: None,
            open: true,
            paused: true,
            selected: Some(0),
            runtime_selected: None,
            runtime_inspectors: Vec::new(),
            secondary_selection: Default::default(),
            preview_entities: vec![],
            animation_preview_requested: false,
            preview_vertices: Default::default(),
            localized_scene: None,
            camera_director: Default::default(),
            last_game_camera: None,
            texture_assets: Default::default(),
            tile_instances: Default::default(),
            scene_errors: Default::default(),
            status: "Ready".into(),
            failed: false,
            close_prompt: false,
            exit_requested: false,
            previous_pause: false,
            workspace: Workspace::new(),
        }
    }

    /// Show project-defined ECS components in the live Inspector during Play Mode.
    pub fn register_runtime_inspector<T: hecs::Component>(
        &mut self,
        title: impl Into<String>,
        fields: impl Fn(&mut egui::Ui, &mut T) + Send + Sync + 'static,
    ) {
        let component = std::any::TypeId::of::<T>();
        let title = title.into();
        let draw = Box::new(move |ui: &mut egui::Ui, world: &hecs::World, entity| {
            if let Ok(mut value) = world.get::<&mut T>(entity) {
                egui::CollapsingHeader::new(&title)
                    .id_salt((component, entity.to_bits()))
                    .default_open(true)
                    .show(ui, |ui| fields(ui, &mut value));
            }
        });
        let inspector = RuntimeInspector { component, draw };
        if let Some(existing) = self
            .runtime_inspectors
            .iter_mut()
            .find(|entry| entry.component == component)
        {
            *existing = inspector;
        } else {
            self.runtime_inspectors.push(inspector);
        }
    }
    pub fn with_texture_assets(mut self, assets: Assets) -> Self {
        self.texture_assets = assets;
        self
    }

    pub fn project_asset_root(&self) -> &Path {
        self.workspace.asset_root(self.document.path())
    }

    pub fn runtime_scene(&self) -> &Scene {
        self.localized_scene
            .as_ref()
            .unwrap_or(&self.document.scene)
    }

    pub fn active_game_camera(
        &mut self,
        world: &hecs::World,
        elapsed: f32,
        dt: f32,
    ) -> Option<crate::camera::Camera> {
        let viewport = self
            .workspace
            .preview_size
            .unwrap_or_else(|| self.workspace.viewport.size());
        let aspect = viewport.x.max(1.0) / viewport.y.max(1.0);
        let scene = self
            .localized_scene
            .as_ref()
            .unwrap_or(&self.document.scene);
        self.camera_director.timeline_camera = self.timeline_camera();
        self.last_game_camera =
            self.camera_director
                .sample(scene, &self.preview_entities, world, elapsed, dt, aspect);
        self.last_game_camera.clone()
    }

    pub fn rebuild(&mut self, world: &mut hecs::World) {
        self.preview_vertices.clear();
        self.tile_instances.clear(world);
        self.camera_director = Default::default();
        for entity in self.preview_entities.drain(..) {
            let _ = world.despawn(entity);
        }
        let root = self.workspace.asset_root(self.document.path());
        let translation_error = match crate::localized_scene::translate(&self.document.scene, root)
        {
            Ok(scene) => {
                self.localized_scene = scene;
                None
            }
            Err(error) => {
                self.localized_scene = None;
                Some(format!("Localization: {error:#}"))
            }
        };
        let scene = self
            .localized_scene
            .as_ref()
            .unwrap_or(&self.document.scene);
        let (entities, mut errors) =
            scene.spawn_with_textures(world, root, &mut self.texture_assets);
        errors.extend(translation_error);
        self.preview_entities = entities;
        errors.extend(self.tile_instances.sync_mode(world,root,&mut self.texture_assets,self.workspace.playing));
        for error in errors.difference(&self.scene_errors) {
            self.workspace.log(true, error.clone());
        }
        self.scene_errors = errors;
    }
    pub fn sync_tile_instances(&mut self, world:&mut hecs::World)->std::collections::BTreeSet<String>{
        let root=self.workspace.asset_root(self.document.path());
        self.tile_instances.sync_mode(world,root,&mut self.texture_assets,self.workspace.playing)
    }
    pub fn edit_tilemap<'w>(&'w mut self, world: &'w mut hecs::World, owner: hecs::Entity)
        -> anyhow::Result<crate::tiles::prefab_instances::LiveTilemap2D<'w>> {
        let root = self.workspace.asset_root(self.document.path());
        self.tile_instances.edit_map(world, owner, root, &mut self.texture_assets, self.workspace.playing)
    }
    pub fn edit_tilemap_layers<'w>(
        &'w mut self,
        world: &'w mut hecs::World,
        owners: &'w std::collections::BTreeMap<i32, hecs::Entity>,
    ) -> anyhow::Result<crate::tiles::prefab_instances::LiveTilemapLayers2D<'w>> {
        let root = self.workspace.asset_root(self.document.path());
        self.tile_instances.edit_layers(world, owners, root, &mut self.texture_assets, self.workspace.playing)
    }
    pub fn instantiated_tile_object(&self,world:&hecs::World,map:hecs::Entity,cell:[i32;2])->Option<hecs::Entity>{
        self.tile_instances.instantiated_object(world,map,cell)
    }
    /// Include diagnostics discovered by the background project loader.
    pub fn report_scene_errors(&mut self, errors: impl IntoIterator<Item = String>) {
        for error in errors {
            if self.scene_errors.insert(error.clone()) {
                self.workspace.log(true, error);
            }
        }
    }

    pub fn scene_errors(&self) -> impl Iterator<Item = &str> {
        self.scene_errors.iter().map(String::as_str)
    }
    pub fn request_close(&mut self) -> bool {
        if !self.has_unsaved_scenes() && !self.has_unsaved_scripts() {
            return true;
        }
        if !self.close_prompt {
            self.previous_pause = self.paused;
        }
        self.close_prompt = true;
        self.paused = true;
        false
    }
    pub fn exit_requested(&self) -> bool {
        self.exit_requested
    }

    fn has_unsaved_scenes(&self) -> bool {
        self.document.dirty() || self.inactive_scenes.iter().any(SceneDocument::dirty)
    }

    fn save_open_scenes(&mut self) -> Result<()> {
        for document in std::iter::once(&mut self.document).chain(&mut self.inactive_scenes) {
            if document.dirty() {
                document.save()?;
            }
        }
        Ok(())
    }
    fn show_close_prompt(&mut self, ctx: &egui::Context) {
        if !self.close_prompt {
            return;
        }
        egui::Modal::new(egui::Id::new("unsaved_scene")).show(ctx, |ui| {
            ui.heading("Save changes before exiting?");
            if self.has_unsaved_scenes() {
                ui.label("Open scenes have unsaved edits.");
            }
            if self.has_unsaved_scripts() {
                ui.label("Open text files have unsaved edits.");
            }
            if self.failed {
                ui.colored_label(egui::Color32::LIGHT_RED, &self.status);
            }
            ui.horizontal(|ui| {
                if ui.button("Save & exit").clicked() {
                    let result = self
                        .save_open_scripts()
                        .and_then(|_| self.save_open_scenes());
                    if result.is_ok() {
                        self.exit_requested = true;
                    }
                    self.report(result, "Changes saved");
                }
                if ui.button("Discard & exit").clicked() {
                    self.exit_requested = true;
                }
                if ui.button("Cancel").clicked() {
                    self.close_prompt = false;
                    self.paused = self.previous_pause;
                }
            });
        });
    }
    fn highlight_selection(&self, world: &mut hecs::World) {
        for &entity in &self.preview_entities {
            let _ = world.remove_one::<EditorSelection>(entity);
        }
        if self.open && self.workspace.view == EditorView::Scene && self.workspace.gizmos {
            for index in self.selection() {
                if let Some(&entity) = self.preview_entities.get(index) {
                    let _ = world.insert_one(entity, EditorSelection);
                }
            }
        }
    }
    fn report(&mut self, result: Result<()>, success: &str) {
        match result {
            Ok(()) => {
                self.status = success.into();
                self.failed = false;
            }
            Err(e) => {
                self.status = format!("{e:#}");
                self.failed = true;
            }
        }
        self.workspace.log(self.failed, self.status.clone());
    }
    pub fn show(
        &mut self,
        ctx: &egui::Context,
        world: &mut hecs::World,
        camera: &mut crate::camera::Camera,
    ) {
        self.workspace_ui(ctx, world, camera);
    }
}
fn vector2(ui: &mut egui::Ui, v: &mut Vec2, range: std::ops::RangeInclusive<f32>) {
    ui.horizontal(|ui| {
        ui.add(
            egui::DragValue::new(&mut v.x)
                .speed(0.05)
                .range(range.clone())
                .clamp_existing_to_range(false)
                .prefix("X "),
        );
        ui.add(
            egui::DragValue::new(&mut v.y)
                .speed(0.05)
                .range(range)
                .clamp_existing_to_range(false)
                .prefix("Y "),
        );
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn selection_handlers_observe_the_current_target_and_share_mutable_event_data() {
        let mut scene = scene();
        let other = scene.objects[0].clone();
        let mut inactive = other.clone();
        inactive.active = false;
        scene.objects.extend([other, inactive]);
        let mut editor = Editor::new(scene,"select.ron");
        type Trace = Vec<(usize,bool,Option<usize>,usize)>;
        editor.set_canvas_selection_handler(|event,current,data| {
            let trace = data.downcast_mut::<Trace>().unwrap();
            trace.push((event.object,event.selected,current,trace.len()));
        });
        let mut trace = Trace::new();
        for object in [Some(0),Some(1),Some(1),None,Some(2),None] {
            assert!(editor.set_selected_game_ui_object_with_data(object,None,&mut trace));
            assert_eq!(editor.selected_game_ui_object(),object);
        }
        assert_eq!(trace,[(0,true,Some(0),0),(0,false,Some(0),1),(1,true,Some(1),2),(1,false,Some(1),3)]);
        assert_eq!(editor.take_canvas_selection_events().count(),4);
    }
    fn scene() -> Scene {
        Scene {
            objects: vec![SceneObject {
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
                kind: Default::default(),
                active: true,
                name: "Wall".into(),
                transform: Transform::default(),
                sprite: Sprite::solid(Vec2::ONE, [1.0; 4]),
                collider: Some(Collider2D {
                    half_extents: Vec2::splat(0.5),
                }),
            }],
        }
    }
    #[test]
    fn clearing_selected_toggle_emits_one_optional_event() {
        use crate::object_components::ObjectComponent;
        let temp = tempfile::tempdir().unwrap();
        let mut scene = scene();
        let mut toggle = scene.objects[0].clone();
        toggle.name = "Music".into();
        toggle.parent = Some(0);
        toggle.components = vec![ObjectComponent::Toggle(Default::default())];
        scene.objects[0].components = vec![ObjectComponent::ToggleGroup(crate::canvas::UiVisibility {enabled:true})];
        scene.objects.push(toggle);
        let mut editor = Editor::new(scene,temp.path().join("scene.ron"));
        let pointer=Some(UiPointer2D::Touch(7));
        assert!(editor.set_selected_game_ui_object(Some(0),None));
        assert!(editor.set_selected_game_ui_object(Some(1),pointer));
        assert!(editor.set_selected_game_ui_object(Some(1),pointer));
        assert!(!editor.set_selected_game_ui_object(Some(9),pointer));
        assert_eq!(editor.selected_game_ui_object(),Some(1));
        assert!(editor.set_selected_game_ui_object(None,None));
        assert_eq!(editor.take_canvas_selection_events().map(|e|(e.object,e.selected,e.pointer)).collect::<Vec<_>>(),
            [(0,true,None),(0,false,pointer),(1,true,pointer),(1,false,None)]);
        assert!(editor.set_canvas_value_without_notify(1,CanvasControlValue::Toggle(true)));
        assert!(editor.clear_canvas_toggle_group(0,false));
        assert_eq!(editor.take_game_ui_events().count(),0);
        editor.set_canvas_value_without_notify(1,CanvasControlValue::Toggle(true));
        editor.clear_canvas_toggle_group(0,true);
        editor.clear_canvas_toggle_group(0,true);
        let events:Vec<_> = editor.take_game_ui_events().collect();
        assert_eq!(events.len(),1);
        assert_eq!(events[0].value,GameUiValue::Toggle(false));
    }
    #[test]
    fn canvas_silent_setters_validate_the_control_and_leave_the_event_queue_empty() {
        use crate::object_components::ObjectComponent;
        let temp = tempfile::tempdir().unwrap();
        let mut scene = scene();
        scene.objects[0].components = vec![
            ObjectComponent::Slider(Default::default()),
            ObjectComponent::TMP_InputField(Default::default()),
            ObjectComponent::TMP_Dropdown(Default::default()),
        ];
        let mut editor = Editor::new(scene, temp.path().join("scene.ron"));
        assert!(editor.set_canvas_value_without_notify(0, CanvasControlValue::Slider(10.)));
        assert!(editor.set_canvas_value_without_notify(0, CanvasControlValue::Text("ready".into())));
        assert!(editor.set_canvas_value_without_notify(0, CanvasControlValue::Dropdown(usize::MAX)));
        assert!(!editor.set_canvas_value_without_notify(0, CanvasControlValue::Toggle(true)));
        assert!(!editor.set_canvas_value_without_notify(1, CanvasControlValue::Dropdown(0)));
        assert_eq!(editor.take_game_ui_events().count(), 0);
    }
    #[test]
    fn editing_history_save_reload_and_failed_reload_preserve_data() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("scene.ron");
        let mut doc = SceneDocument::new(scene(), &path);
        doc.save().unwrap();
        let mut next = doc.scene.clone();
        next.objects[0].transform.position.x = 4.0;
        doc.edit(next.clone()).unwrap();
        assert!(doc.dirty());
        assert!(doc.undo());
        assert!(!doc.dirty());
        assert!(doc.redo());
        assert_eq!(doc.scene, next);
        doc.save().unwrap();
        assert!(!doc.dirty());
        let mut invalid = next.clone();
        invalid.objects[0].sprite.size.x = -1.0;
        assert!(doc.edit(invalid).is_err());
        assert_eq!(doc.scene, next);
        std::fs::write(&path, "invalid scene").unwrap();
        assert!(doc.reload().is_err());
        assert_eq!(doc.scene, next);
        doc.save().unwrap();
        doc.reload().unwrap();
        assert_eq!(doc.scene, next);
        let mut branch = doc.scene.clone();
        branch.objects.clear();
        doc.edit(branch).unwrap();
        doc.undo();
        let mut branch = doc.scene.clone();
        branch.objects[0].name = "New branch".into();
        doc.edit(branch).unwrap();
        assert!(!doc.redo());
    }
    #[test]
    fn rebuilding_preview_preserves_runtime_entities_and_applies_colliders() {
        let mut world = hecs::World::new();
        let player = world.spawn((Transform::default(),));
        let mut editor = Editor::new(scene(), "unused.ron");
        editor.rebuild(&mut world);
        let mut next = editor.document.scene.clone();
        next.objects[0].transform.position.x = 3.0;
        editor.document.edit(next).unwrap();
        editor.rebuild(&mut world);
        assert!(world.contains(player));
        assert_eq!(world.len(), 2);
        let obstacles: Vec<_> = world
            .query::<(&Transform, &Collider2D)>()
            .iter()
            .map(|(_, (t, c))| (t.position.truncate(), *c))
            .collect();
        let end = crate::physics::move_and_slide(
            Vec2::ZERO,
            Collider2D {
                half_extents: Vec2::splat(0.5),
            },
            Vec2::new(10.0, 0.0),
            &obstacles,
        );
        assert_eq!(end.x, 2.0);
    }
    #[test]
    fn failed_save_keeps_dirty_state_and_closing_requests_a_prompt() {
        let dir = tempfile::tempdir().unwrap();
        let mut editor = Editor::new(scene(), dir.path().join("missing").join("scene.ron"));
        assert!(editor.request_close());
        let mut next = editor.document.scene.clone();
        next.objects[0].name = "Changed".into();
        editor.document.edit(next.clone()).unwrap();
        assert!(editor.document.save().is_err());
        assert!(editor.document.dirty());
        assert_eq!(editor.document.scene, next);
        assert!(!editor.request_close());
        assert!(editor.paused);
        assert!(editor.close_prompt);
        assert!(!editor.exit_requested());
    }
    #[test]
    fn idle_inspector_does_not_dirty_scene_or_pollute_undo() {
        let mut original = scene();
        original.objects[0].sprite.tint = [0.35, 0.6, 0.7, 0.65];
        original.objects[0].transform.position.x = 1200.0;
        original.objects[0].transform.scale.x = -1.0;
        let mut editor = Editor::new(original.clone(), "unused.ron");
        editor.open = true;
        editor.paused = true;
        let mut world = hecs::World::new();
        editor.rebuild(&mut world);
        let context = egui::Context::default();
        let mut camera = crate::camera::Camera::default();
        for _ in 0..100 {
            let input = egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(1280.0, 800.0),
                )),
                ..Default::default()
            };
            let _ = context.run(input, |ctx| editor.show(ctx, &mut world, &mut camera));
        }
        assert_eq!(editor.document.scene, original);
        assert!(!editor.document.dirty());
        assert!(!editor.document.undo());
    }
}
