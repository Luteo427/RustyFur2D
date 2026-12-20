use super::ui_tools::{GameUiEvent, GameUiValue};
use super::*;
use crate::project_data::{GameUiLayout, ProjectAsset};
use crate::{assets::valid_asset_path, object_components::ObjectComponent as C};
use std::collections::HashMap;

macro_rules! get {
    ($object:expr, $kind:ident) => {
        $object.components.iter().find_map(|entry| match entry {
            C::$kind(value) => Some(value),
            _ => None,
        })
    };
}

pub(super) type SelectionHandler = Box<dyn FnMut(super::ui_tools::CanvasSelectionEvent2D, Option<usize>, &mut dyn std::any::Any) + Send + Sync>;

#[derive(Default)]
pub(super) struct CanvasState {
    rebuild: rebuild::RebuildQueue,
    text_meshes: HashMap<usize, crate::canvas::CanvasTextMesh2D>,
    pub(super) selected:Option<usize>,
    pub(super) selection_handler: Option<SelectionHandler>,
    pub(super) selection_events:std::collections::VecDeque<super::ui_tools::CanvasSelectionEvent2D>,
    pub(super) pointers: pointers::UiPointers2D,
    pub(super) resolved_rects: HashMap<usize, (Rect, f32)>,
    values: HashMap<(usize, &'static str), GameUiValue>,
    chosen: HashMap<usize, usize>,
    pub(super) dropdowns: HashMap<usize, usize>,
    pub(super) dropdown_options: HashMap<usize, crate::canvas::UiDropdown2D>,
    focus_request: Option<usize>,
    release_focus: HashMap<usize, bool>,
    scroll: HashMap<usize, f32>,
    scroll_widgets: HashMap<usize, egui::Id>,
    stop_scroll: std::collections::HashSet<usize>,
    textures: HashMap<PathBuf, Option<egui::TextureHandle>>,
    documents: HashMap<PathBuf, Option<GameUiLayout>>,
    document_values: HashMap<usize, HashMap<String, GameUiValue>>,
    touches: HashMap<usize, [f32; 2]>,
    pub(super) virtual_keys: Vec<crate::KeyCode>,
    pub(super) uv1: HashMap<String, [[f32; 2]; 4]>,
}

#[derive(Clone, Copy)]
struct Scope<'a> {
    measured: Option<&'a HashMap<usize, crate::canvas::UiLayoutMeasurement2D>>,
    root: &'a Path,
    area: Rect,
    scale: f32,
    interactive: bool,
    opacity: f32,
    toggle_group: Option<usize>,
    scroll_parent: Option<usize>,
}

struct Drawing<'a> {
    scene: &'a Scene,
    root: &'a Path,
    state: &'a mut CanvasState,
    events: &'a mut std::collections::VecDeque<GameUiEvent>,
}

pub(super) struct CanvasFrame<'a> {
    pub scene: &'a Scene,
    pub root: &'a Path,
    pub playing: bool,
    pub world: &'a hecs::World,
    pub entities: &'a [hecs::Entity],
    pub camera: &'a Camera,
}

impl CanvasState {
    pub(super) fn select(
        &mut self,
        scene: &Scene,
        object: Option<usize>,
        pointer: Option<UiPointer2D>,
    ) -> bool {
        self.select_with_data(scene, object, pointer, &mut ())
    }

    pub(super) fn select_with_data(
        &mut self,
        scene: &Scene,
        object: Option<usize>,
        pointer: Option<UiPointer2D>,
        data: &mut dyn std::any::Any,
    ) -> bool {
        if object.is_some_and(|i| i >= scene.objects.len()) {
            return false;
        }
        if self.selected == object {
            return true;
        }
        if let Some(old) = self.selected {
            self.send_selection(scene, old, false, pointer, data);
        }
        self.selected = object;
        if let Some(new) = object {
            self.send_selection(scene, new, true, pointer, data);
        }
        true
    }

    fn send_selection(
        &mut self,
        scene: &Scene,
        index: usize,
        selected: bool,
        pointer: Option<UiPointer2D>,
        data: &mut dyn std::any::Any,
    ) {
        let Some(node) = scene.objects.get(index) else {
            return;
        };
        if !scene.active_in_hierarchy(index) {
            return;
        }
        let event = super::ui_tools::CanvasSelectionEvent2D {
            object: index,
            selected,
            pointer,
        };
        if self.selection_events.len() == 256 {
            self.selection_events.pop_front();
        }
        self.selection_events.push_back(event);
        if get!(node, TMP_InputField).is_some() {
            self.request_input_focus(index, selected, false);
        }
        if let Some(handler) = &mut self.selection_handler {
            let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                handler(event, self.selected, data);
            }));
            if result.is_err() {
                log::error!("Canvas selection handler panicked for object {index}");
            }
        }
    }

    pub(super) fn show(
        &mut self,
        ui: &mut egui::Ui,
        viewport: Rect,
        frame: CanvasFrame<'_>,
        events: &mut std::collections::VecDeque<GameUiEvent>,
    ) {
        if self.rebuild.pending() {
            self.flush_rebuilds(ui.ctx(), viewport, &frame);
        }
        let CanvasFrame {
            scene,
            root,
            playing,
            world,
            entities,
            camera,
        } = frame;
        if !viewport.is_positive()
            || !scene
                .objects
                .iter()
                .any(|object| get!(object, Canvas).is_some())
        {
            return;
        }
        let mut drawing = Drawing {
            scene,
            root,
            state: self,
            events,
        };
        let mut root_ui = ui.new_child(
            egui::UiBuilder::new()
                .id_salt("scene_canvases")
                .max_rect(viewport),
        );
        root_ui.set_clip_rect(ui.clip_rect().intersect(viewport));
        let system = scene
            .objects
            .iter()
            .enumerate()
            .filter(|(index, _)| scene.active_in_hierarchy(*index))
            .find_map(|(_, object)| get!(object, EventSystem))
            .is_none_or(|config| config.enabled);
        let standalone = scene
            .objects
            .iter()
            .enumerate()
            .filter(|(index, _)| scene.active_in_hierarchy(*index))
            .find_map(|(_, object)| get!(object, StandaloneInputModule))
            .is_none_or(|config| config.pointer);
        for (index, object) in scene.objects.iter().enumerate() {
            let Some(canvas) = get!(object, Canvas)
                .filter(|canvas| canvas.enabled && scene.active_in_hierarchy(index))
            else {
                continue;
            };
            let Some((area, scale)) = canvas_area(ui.ctx(), viewport, object, canvas, index, world, entities, camera) else { continue; };
            let scope = Scope {
                measured: None,
                root,
                area,
                scale,
                interactive: playing
                    && system
                    && standalone
                    && get!(object, GraphicRaycaster).is_some_and(|raycaster| raycaster.enabled),
                opacity: 1.0,
                toggle_group: None,
                scroll_parent: None,
            };
            drawing.draw_node(&mut root_ui, index, scope, Some(area), 0);
        }
    }
}

fn canvas_area(
    ctx: &egui::Context,
    viewport: Rect,
    object: &SceneObject,
    canvas: &crate::canvas::Canvas2D,
    index: usize,
    world: &hecs::World,
    entities: &[hecs::Entity],
    camera: &Camera,
) -> Option<(Rect, f32)> {
    let area = if canvas.world_space {
        let transform = entities
            .get(index)
            .and_then(|&entity| world.get::<&Transform>(entity).ok())
            .map_or(object.transform, |transform| *transform);
        let pixels = ctx.pixels_per_point();
        let view = camera.view_projection_for_target([
            (viewport.width() * pixels).round() as u32,
            (viewport.height() * pixels).round() as u32,
        ]);
        let half = canvas.world_size * 0.5 * transform.scale.truncate().abs();
        let top_left = view.project_point3(transform.position + Vec3::new(-half.x, half.y, 0.0));
        let bottom_right =
            view.project_point3(transform.position + Vec3::new(half.x, -half.y, 0.0));
        if !top_left.is_finite() || !bottom_right.is_finite() || !(0.0..=1.0).contains(&top_left.z)
        {
            return None;
        }
        let point = |ndc: Vec3| {
            viewport.min + viewport.size() * egui::vec2((ndc.x + 1.0) * 0.5, (1.0 - ndc.y) * 0.5)
        };
        let rect = Rect::from_min_max(point(top_left), point(bottom_right));
        if !rect.is_positive() || !rect.intersects(viewport) {
            return None;
        }
        rect
    } else {
        viewport
    };
    let reference = get!(object, CanvasScaler)
        .map(|settings| settings.reference_size)
        .or_else(|| canvas.world_space.then_some(Vec2::new(1280.0, 720.0)));
    let scale = reference.map_or(1.0, |reference| {
        (area.width() / reference.x)
            .min(area.height() / reference.y)
            .clamp(0.01, 8.0)
    });
    Some((area, scale))
}

impl CanvasState {
    pub(super) fn resolve_layout(
        &mut self,
        root: &Path,
        ctx: &egui::Context,
        viewport: Rect,
        scene: &Scene,
        world: &hecs::World,
        entities: &[hecs::Entity],
        camera: &Camera,
    ) {
        self.resolve_pass(root, ctx, viewport, scene, world, entities, camera, None);
    }

    fn resolve_pass(
        &mut self,
        root: &Path,
        ctx: &egui::Context,
        viewport: Rect,
        scene: &Scene,
        world: &hecs::World,
        entities: &[hecs::Entity],
        camera: &Camera,
        branch: Option<(usize, usize, &HashMap<usize, crate::canvas::UiLayoutMeasurement2D>)>,
    ) {
        if branch.is_none() {
            self.resolved_rects.clear();
        }
        if !viewport.is_positive() {
            return;
        }
        for (index, object) in scene.objects.iter().enumerate() {
            let Some(canvas) =
                get!(object, Canvas).filter(|c| c.enabled && scene.active_in_hierarchy(index))
            else {
                continue;
            };
            let Some((area, scale)) = canvas_area(
                ctx, viewport, object, canvas, index, world, entities, camera,
            ) else {
                continue;
            };
            let mut pending = vec![(index, area, 0usize, branch.is_none())];
            while let Some((index, mut area, depth, inside)) = pending.pop() {
                if depth >= 64 {
                    continue;
                }
                let inside = inside || branch.is_some_and(|(start, _, _)| start == index);
                if let Some((start, axis, _)) = branch {
                    if !inside && !rebuild::within(scene, start, index) {
                        continue;
                    }
                    if let Some(&(old, _)) = self.resolved_rects.get(&index) {
                        if !inside {
                            area = old;
                        } else {
                            area.min[1-axis] = old.min[1-axis];
                            area.max[1-axis] = old.max[1-axis];
                        }
                    }
                    if inside && rebuild::controller(&scene.objects[index]) {
                        self.rebuild.placed(index, axis);
                    }
                }
                if inside {
                    self.resolved_rects.insert(index, (area, scale));
                }
                let scope = Scope {
                    measured: branch.map(|(_, _, measurements)| measurements),
                    root,
                    area,
                    scale,
                    interactive: false,
                    opacity: 1.,
                    toggle_group: None,
                    scroll_parent: None,
                };
                let children = child_layout(scene, index, scope, ctx);
                let mut offset = egui::Vec2::ZERO;
                if let Some(scroll) = get!(&scene.objects[index], ScrollRect) {
                    let end = children
                        .iter()
                        .fold(area.max, |end, (_, rect)| end.max(rect.max));
                    let distance = end - area.max;
                    offset = self
                        .scroll
                        .get(&index)
                        .map(|p| distance * *p)
                        .or_else(|| {
                            self.scroll_widgets
                                .get(&index)
                                .and_then(|id| egui::scroll_area::State::load(ctx, *id))
                                .map(|s| s.offset)
                        })
                        .unwrap_or_default()
                        .clamp(egui::Vec2::ZERO, distance);
                    if !scroll.horizontal {
                        offset.x = 0.;
                    }
                    if !scroll.vertical {
                        offset.y = 0.;
                    }
                }
                pending.extend(
                    children
                        .into_iter()
                        .rev()
                        .map(|(i, r)| (i, r.translate(-offset), depth + 1, inside)),
                );
            }
        }
    }
}

impl Drawing<'_> {
    fn draw_node(
        &mut self,
        parent: &mut egui::Ui,
        index: usize,
        mut scope: Scope,
        explicit: Option<Rect>,
        depth: usize,
    ) {
        if depth >= 64 {
            return;
        }
        let object = &self.scene.objects[index];
        if !object.active {
            return;
        }
        let rect = explicit.unwrap_or_else(|| anchored_rect(self.scene, index, scope, parent.ctx()));
        self.state.resolved_rects.insert(index, (rect, scope.scale));
        let mut ui = parent.new_child(egui::UiBuilder::new().id_salt(index).max_rect(rect));
        if let Some(group) = get!(object, CanvasGroup) {
            scope.interactive &= group.interactable;
            scope.opacity *= group.opacity;
        }
        if let Some(policy) = get!(object, PanelInputConfiguration) {
            scope.interactive &= policy.pointer
                || (policy.keyboard
                    && !ui.input(|input| {
                        input.pointer.any_pressed()
                            || input.pointer.any_down()
                            || input.pointer.any_released()
                    }));
        }
        ui.set_opacity(scope.opacity);
        if get!(object, ToggleGroup).is_some_and(|group| group.enabled) {
            scope.toggle_group = Some(index);
        }
        self.draw_graphics(&ui, index, object, rect, scope.scale);
        if get!(object, PositionAsUV1).is_some_and(|config| config.enabled) {
            self.state.uv1.insert(
                object.name.clone(),
                [
                    [0.0, 0.0],
                    [rect.width(), 0.0],
                    [rect.width(), rect.height()],
                    [0.0, rect.height()],
                ],
            );
        }
        ui.add_enabled_ui(scope.interactive, |ui| {
            self.draw_document(ui, index, object);
            self.draw_controls(ui, index, object, scope)
        });
        self.pointer_events(&mut ui, rect, index, object, scope.interactive);

        if let Some(mask) = get!(object, RectMask2D).or_else(|| get!(object, Mask)) {
            ui.set_clip_rect(
                ui.clip_rect()
                    .intersect(rect.shrink(mask.padding * scope.scale)),
            );
        }
        scope.area = rect;
        if let Some(scroll) = get!(object, ScrollRect) {
            scope.scroll_parent = Some(index);
            let children = child_layout(self.scene, index, scope, ui.ctx());
            let content = children
                .iter()
                .map(|(_, rect)| rect.max)
                .fold(rect.max, |max, child| max.max(child));
            let mut view = egui::ScrollArea::new([scroll.horizontal, scroll.vertical])
                .max_width(rect.width())
                .max_height(rect.height())
                .auto_shrink([false, false]);
            if self.state.stop_scroll.remove(&index) {
                if let Some(&id) = self.state.scroll_widgets.get(&index) {
                    if let Some(old) = egui::scroll_area::State::load(ui.ctx(), id) {
                        let mut stopped = egui::scroll_area::State::default();
                        stopped.offset = old.offset;
                        stopped.store(ui.ctx(), id);
                    }
                }
            }
            if let Some(fraction) = self.state.scroll.remove(&index) {
                let distance = (content - rect.max) * fraction;
                let offset = egui::vec2(
                    if scroll.horizontal { distance.x } else { 0.0 },
                    if scroll.vertical { distance.y } else { 0.0 },
                );
                view = view.scroll_offset(offset);
            }
            let shown = view.show(&mut ui, |ui| {
                let delta = ui.cursor().min - rect.min;
                ui.allocate_space((content - rect.min).max(rect.size()));
                for (child, area) in children {
                    self.draw_node(ui, child, scope, Some(area.translate(delta)), depth + 1);
                }
            });
            self.state.scroll_widgets.insert(index, shown.id);
        } else {
            for (child, rect) in child_layout(self.scene, index, scope, ui.ctx()) {
                self.draw_node(&mut ui, child, scope, Some(rect), depth + 1);
            }
        }
    }

    fn draw_document(&mut self, ui: &mut egui::Ui, index: usize, object: &SceneObject) {
        let Some(config) = get!(object, UIDocument) else {
            return;
        };
        if get!(object, PanelRenderer).is_some_and(|panel| !panel.enabled)
            || !valid_asset_path(&config.layout)
        {
            return;
        }
        let path = self.root.join(&config.layout);
        let layout = self.state.documents.entry(path.clone()).or_insert_with(|| {
            if !path
                .canonicalize()
                .ok()?
                .starts_with(self.root.canonicalize().ok()?)
            {
                return None;
            }
            let layout: GameUiLayout = ron::from_str(&std::fs::read_to_string(path).ok()?).ok()?;
            layout.validate().ok()?;
            Some(layout)
        });
        let Some(layout) = layout.as_ref().filter(|layout| layout.visible) else {
            return;
        };
        if !layout.title.is_empty() {
            ui.heading(&layout.title);
        }
        let mut events = Vec::new();
        let values = self.state.document_values.entry(index).or_default();
        let clip = ui.clip_rect();
        let pointers = &mut self.state.pointers;
        let enabled = ui.is_enabled();
        super::ui_tools::render_document(
            ui,
            layout,
            values,
            ui.is_enabled(),
            |element, response, event| {
                if enabled {
                    pointers.hit_rect(response.rect.intersect(clip));
                }
                if let Some(value) = event {
                    events.push((element.id.clone(), value));
                }
            },
        );
        for (id, value) in events {
            self.emit(index, &id, value);
        }
    }

    fn pointer_events(
        &mut self,
        ui: &mut egui::Ui,
        rect: Rect,
        index: usize,
        object: &SceneObject,
        interactive: bool,
    ) {
        if !interactive {
            return;
        }
        let viewport = ui.clip_rect().intersect(rect);
        let raycast_target = object.components.iter().any(|c| {
            matches!(
                c,
                C::Button(_)
                    | C::Toggle(_)
                    | C::Slider(_)
                    | C::Scrollbar(_)
                    | C::TMP_InputField(_)
                    | C::TMP_Dropdown(_)
                    | C::Image(_)
                    | C::RawImage(_)
                    | C::TextMeshProUGUI(_)
                    | C::PanelRaycaster(_)
                    | C::EventTrigger(_)
                    | C::OnScreenStick(_)
                    | C::OnScreenButton(_)
            )
        });
        if raycast_target {
            self.state.pointers.hit_rect(viewport);
        }
        let (point, clicked, pressed, down, released) = ui.input(|input| {
            (
                input.pointer.interact_pos(),
                input.pointer.primary_clicked(),
                input.pointer.primary_pressed(),
                input.pointer.primary_down(),
                input.pointer.primary_released(),
            )
        });
        let inside = point.filter(|point| viewport.contains(*point));
        if clicked && inside.is_some() {
            if let Some(config) = get!(object, EventTrigger) {
                self.emit(
                    index,
                    supplied(&config.event, &object.name),
                    GameUiValue::Click,
                );
            }
            if let (Some(config), Some(point)) = (get!(object, PanelRaycaster), inside) {
                self.emit(
                    index,
                    supplied(&config.event, &object.name),
                    GameUiValue::Pointer(normalized(rect, point)),
                );
            }
        }
        if let Some(config) = get!(object, TouchSimulation) {
            let previous = self.state.touches.get(&index).copied();
            let touch = if let (true, Some(point)) = (pressed, inside) {
                Some(("started", normalized(rect, point)))
            } else if let (true, Some(previous)) = (released, previous) {
                self.state.touches.remove(&index);
                Some((
                    "ended",
                    point.map_or(previous, |point| normalized(rect, point)),
                ))
            } else if let (true, Some(previous), Some(point)) = (down, previous, point) {
                let at = normalized(rect, point);
                (previous != at).then_some(("moved", at))
            } else {
                None
            };
            if let Some((phase, at)) = touch {
                if phase != "ended" {
                    self.state.touches.insert(index, at);
                }
                self.emit(
                    index,
                    supplied(&config.event, "Touch"),
                    GameUiValue::Touch {
                        phase,
                        position: at,
                    },
                );
            }
        }
        if let Some(stick) = get!(object, OnScreenStick) {
            let response = ui.interact(rect, ui.id().with("on_screen_stick"), Sense::drag());
            ui.painter().circle_stroke(
                rect.center(),
                rect.width().min(rect.height()) * 0.5,
                Stroke::new(1.0_f32, Color32::WHITE),
            );
            if let Some(point) = response
                .interact_pointer_pos()
                .filter(|_| response.dragged() || response.is_pointer_button_down_on())
            {
                let direction = Vec2::from_array(normalized(rect, point)) * 2.0 - Vec2::ONE;
                for (active, key) in [
                    (direction.x < -stick.dead_zone, stick.left),
                    (direction.x > stick.dead_zone, stick.right),
                    (direction.y < -stick.dead_zone, stick.up),
                    (direction.y > stick.dead_zone, stick.down),
                ] {
                    if active {
                        self.state.virtual_keys.push(key);
                    }
                }
            }
        }
    }

    fn emit(&mut self, index: usize, id: &str, value: GameUiValue) {
        super::ui_tools::push_event(
            self.events,
            GameUiEvent {
                id: event_path(self.scene, index, id),
                value,
            },
        );
    }

    fn draw_graphics(
        &mut self,
        ui: &egui::Ui,
        index: usize,
        object: &SceneObject,
        area: Rect,
        scale: f32,
    ) {
        if !get!(object, CanvasRenderer).is_some_and(|renderer| renderer.enabled) {
            return;
        }
        let sprite = get!(object, Image);
        if let Some(config) = sprite.or_else(|| get!(object, RawImage)) {
            let texture = texture(&mut self.state.textures, ui.ctx(), self.root, &config.path);
            let uv = Rect::from_min_max(
                egui::pos2(config.uv[0], config.uv[1]),
                egui::pos2(config.uv[2], config.uv[3]),
            );
            let sliced = sprite
                .filter(|image| image.mode != crate::canvas::CanvasImageMode::Simple)
                .map(|image| {
                    (
                        image_sprite_pixels(self.root, image, ui.ctx()),
                        scale * canvas_reference_density(self.scene, index) / image.pixels_per_unit,
                    )
                });
            let draw = |rect: Rect, tint: [f32; 4]| {
                if let Some(texture) = texture {
                    if let Some((pixels, points_per_pixel)) = sliced {
                        ui.painter().add(egui::Shape::mesh(config.mesh(
                            texture,
                            rect,
                            pixels,
                            points_per_pixel,
                            color(tint),
                        )));
                    } else {
                        ui.painter().image(texture, rect, uv, color(tint));
                    }
                } else {
                    ui.painter().rect_filled(rect, 0., color(tint));
                }
            };
            for (offset, tint) in shadows(object, scale) {
                draw(area.translate(offset), tint);
            }
            if let Some(mesh) = texture.and_then(|id| self.state.rebuild.mesh(index, config, area, scale, id)) {
                ui.painter().add(egui::Shape::mesh(mesh));
            } else {
                draw(area, config.tint);
            }
        }
        if let Some(text) = get!(object, TextMeshProUGUI) {
            let mesh = self.state.text_meshes.entry(index).or_default();
            mesh.force_mesh_update(ui.ctx(), text, area.width() / scale, scale, true, false, false);
            if let Some(galley) = mesh.galley() {
                for (offset, tint) in shadows(object, scale) {
                    ui.painter().galley_with_override_text_color(area.min + offset, galley.clone(), color(tint));
                }
                ui.painter().galley(area.min, galley.clone(), color(text.color));
            }
        }
    }

    fn draw_controls(
        &mut self,
        ui: &mut egui::Ui,
        index: usize,
        object: &SceneObject,
        scope: Scope,
    ) {
        for component in &object.components {
            let event = match component {
                C::Button(config) => ui
                    .button(supplied(&config.label, &object.name))
                    .clicked()
                    .then_some((config.event_id.as_str(), GameUiValue::Click)),
                C::Toggle(config) => {
                    let slot = self
                        .state
                        .values
                        .entry((index, "toggle"))
                        .or_insert(GameUiValue::Toggle(false));
                    let mut enabled = scope
                        .toggle_group
                        .map_or(matches!(slot, GameUiValue::Toggle(true)), |group| {
                            self.state.chosen.get(&group) == Some(&index)
                        });
                    if ui
                        .checkbox(&mut enabled, supplied(&config.label, &object.name))
                        .changed()
                    {
                        if let Some(group) = scope.toggle_group {
                            if enabled {
                                self.state.chosen.insert(group, index);
                            } else {
                                self.state.chosen.remove(&group);
                            }
                        }
                        *slot = GameUiValue::Toggle(enabled);
                        Some((config.event_id.as_str(), slot.clone()))
                    } else {
                        None
                    }
                }
                C::Slider(config) | C::Scrollbar(config) => {
                    let scrollbar = matches!(component, C::Scrollbar(_));
                    let key = if scrollbar { "scrollbar" } else { "slider" };
                    let slot = self
                        .state
                        .values
                        .entry((index, key))
                        .or_insert(GameUiValue::Number(config.initial));
                    let GameUiValue::Number(value) = slot else {
                        continue;
                    };
                    if ui
                        .add(egui::Slider::new(value, config.min..=config.max).text(&config.label))
                        .changed()
                    {
                        if let Some(parent) = scope.scroll_parent.filter(|_| scrollbar) {
                            self.state
                                .scroll
                                .insert(parent, (*value - config.min) / (config.max - config.min));
                        }
                        Some((config.event_id.as_str(), GameUiValue::Number(*value)))
                    } else {
                        None
                    }
                }
                C::TMP_InputField(config) => {
                    let id = ui.make_persistent_id("canvas_text");
                    self.state.apply_input_focus(ui, index, id);
                    let slot = self
                        .state
                        .values
                        .entry((index, "text"))
                        .or_insert(GameUiValue::Text(String::new()));
                    let GameUiValue::Text(value) = slot else {
                        continue;
                    };
                    ui.add(
                        egui::TextEdit::singleline(value)
                            .id(id)
                            .hint_text(&config.label),
                    )
                    .changed()
                    .then(|| (config.event_id.as_str(), GameUiValue::Text(value.clone())))
                }
                C::TMP_Dropdown(authored) => {
                    let config = self.state.dropdown_options.get(&index).unwrap_or(authored);
                    let slot = self.state.dropdowns.entry(index).or_default();
                    let mut selected = (*slot).min(config.options.len().saturating_sub(1));
                    let previous = selected;
                    let image = |ui: &egui::Ui, i, cache: &mut HashMap<PathBuf, Option<egui::TextureHandle>>| {
                        let data = config.images.get(&i)?;
                        let id = texture(cache, ui.ctx(), self.root, &data.path)?;
                        let uv = Rect::from_min_max(egui::pos2(data.uv[0],data.uv[1]),egui::pos2(data.uv[2],data.uv[3]));
                        Some(egui::Image::new((id,egui::Vec2::splat(ui.spacing().interact_size.y))).uv(uv).tint(color(data.tint)))
                    };
                    ui.horizontal(|ui| {
                        if let Some(icon) = image(ui, selected, &mut self.state.textures) { ui.add(icon); }
                        egui::ComboBox::from_id_salt("dropdown")
                            .selected_text(config.shown_option(selected).map_or("",|o|o.0))
                            .show_ui(ui, |ui| {
                                for (i,option) in config.options.iter().enumerate() {
                                    if let Some(icon) = image(ui, i, &mut self.state.textures) {
                                        if ui.add(egui::Button::image_and_text(icon,option).selected(selected == i)).clicked() { selected = i; }
                                    } else { ui.selectable_value(&mut selected,i,option); }
                                }
                            });
                    });
                    *slot = selected;
                    (previous != selected).then(|| (authored.event_id.as_str(),GameUiValue::Text(config.options[selected].clone())))
                }
                C::OnScreenButton(config) => {
                    if ui.button(&config.label).is_pointer_button_down_on() {
                        self.state.virtual_keys.push(config.key);
                    }
                    None
                }
                _ => None,
            };
            if let Some((id, value)) = event {
                self.state.select(self.scene,Some(index),None);
                self.emit(index, supplied(id, &object.name), value);
            }
        }
    }
}

pub(super) fn event_path(scene: &Scene, index: usize, id: &str) -> String {
    let mut names = Vec::new();
    let mut ancestor = Some(index);
    while let Some(owner) = ancestor {
        let object = &scene.objects[owner];
        if let Some(handler) =
            get!(object, PanelEventHandler).filter(|config| !config.event.is_empty())
        {
            names.push(handler.event.clone());
        }
        if let Some(slot) = get!(object, MultiplayerEventSystem) {
            names.push(format!("p{}", slot.player));
        }
        ancestor = object.parent;
    }
    names.reverse();
    names.push(id.to_owned());
    names.join(".")
}

fn normalized(rect: Rect, point: Pos2) -> [f32; 2] {
    let size = rect.size().max(egui::Vec2::splat(0.01));
    let point = point - rect.min;
    [
        (point.x / size.x).clamp(0.0, 1.0),
        (point.y / size.y).clamp(0.0, 1.0),
    ]
}

fn supplied<'a>(value: &'a str, fallback: &'a str) -> &'a str {
    if value.is_empty() {
        fallback
    } else {
        value
    }
}

fn color(rgba: [f32; 4]) -> Color32 {
    let [r, g, b, a] = rgba.map(|channel| (channel * 255.0).round() as u8);
    Color32::from_rgba_unmultiplied(r, g, b, a)
}

fn shadows(object: &SceneObject, scale: f32) -> impl Iterator<Item = (egui::Vec2, [f32; 4])> {
    let shadow = get!(object, Shadow).map(|effect| {
        (
            egui::vec2(effect.offset.x, effect.offset.y) * scale,
            effect.color,
        )
    });
    let outline = get!(object, Outline)
        .copied()
        .into_iter()
        .flat_map(move |effect| {
            let [x, y] = effect.offset.abs().to_array().map(|value| value * scale);
            [(-x, 0.0), (x, 0.0), (0.0, -y), (0.0, y)]
                .map(|(x, y)| (egui::vec2(x, y), effect.color))
        });
    shadow.into_iter().chain(outline)
}

fn texture(
    cache: &mut HashMap<PathBuf, Option<egui::TextureHandle>>,
    ctx: &egui::Context,
    root: &Path,
    name: &str,
) -> Option<egui::TextureId> {
    if !valid_asset_path(name) {
        return None;
    }
    let path = root.join(name);
    cache
        .entry(path.clone())
        .or_insert_with(|| {
            if !path
                .canonicalize()
                .ok()?
                .starts_with(root.canonicalize().ok()?)
            {
                return None;
            }
            let image = image::open(&path).ok()?;
            let image = if image.width().max(image.height()) > 2048 {
                image.thumbnail(2048, 2048)
            } else {
                image
            }.into_rgba8();
            let size = [image.width() as usize, image.height() as usize];
            Some(ctx.load_texture(
                path.display().to_string(),
                egui::ColorImage::from_rgba_unmultiplied(size, image.as_raw()),
                egui::TextureOptions::LINEAR,
            ))
        })
        .as_ref()
        .map(egui::TextureHandle::id)
}

pub(super) fn measure_layout(
    root: &Path,
    scene: &Scene,
    index: usize,
    ctx: &egui::Context,
    scale: f32,
) -> crate::canvas::UiLayoutMeasurement2D {
    measure_layout_in_rects(root,scene,index,ctx,scale,&HashMap::new())
}

pub(super) fn measure_layout_in_rects(
    root: &Path,
    scene: &Scene,
    index: usize,
    ctx: &egui::Context,
    scale: f32,
    rects: &HashMap<usize, (Rect, f32)>,
) -> crate::canvas::UiLayoutMeasurement2D {
    use crate::canvas::UiLayoutMeasurement2D;
    let Some(node) = scene.objects.get(index).filter(|o| o.active) else {
        return Default::default();
    };
    let is_group = |o: &SceneObject| {
        get!(o, HorizontalLayoutGroup).is_some()
            || get!(o, VerticalLayoutGroup).is_some()
            || get!(o, GridLayoutGroup).is_some()
    };
    let mut measured = HashMap::new();
    if !is_group(node) {
        return measure_node(root, scene, index, ctx, scale, &[], &measured, rects.get(&index).copied());
    }
    let mut children = HashMap::<usize, Vec<usize>>::new();
    for (i, object) in scene.objects.iter().enumerate() {
        if let Some(parent) = object
            .parent
            .filter(|_| object.active && get!(object, Canvas).is_none())
        {
            children.entry(parent).or_default().push(i);
        }
    }
    // Compute descendants before parents without using the Rust call stack.
    let mut order = vec![index];
    let mut cursor = 0;
    while let Some(&next) = order.get(cursor) {
        if is_group(&scene.objects[next]) {
            if let Some(list) = children.get(&next) {
                order.extend_from_slice(list);
            }
        }
        cursor += 1;
    }
    for i in order.into_iter().rev() {
        let value = measure_node(
            root,
            scene,
            i,
            ctx,
            scale,
            children.get(&i).map_or(&[], Vec::as_slice),
            &measured,
            rects.get(&i).copied(),
        );
        measured.insert(i, value);
    }
    measured
        .get(&index)
        .copied()
        .unwrap_or_else(UiLayoutMeasurement2D::default)
}

fn measure_node(
    root: &Path,
    scene: &Scene,
    index: usize,
    ctx: &egui::Context,
    scale: f32,
    children: &[usize],
    measured: &HashMap<usize, crate::canvas::UiLayoutMeasurement2D>,
    resolved: Option<(Rect, f32)>,
) -> crate::canvas::UiLayoutMeasurement2D {
    use crate::canvas::{UiLayoutMeasurement2D, UiLayoutSource2D};
    let object = &scene.objects[index];
    let linear = get!(object, HorizontalLayoutGroup)
        .map(|config| (0, config))
        .or_else(|| get!(object, VerticalLayoutGroup).map(|config| (1, config)));
    let linear_group = linear.map(|(axis, config)| {
        let mut minimum = Vec2::ZERO;
        let mut preferred = Vec2::ZERO;
        for child in children {
            let measure = measured[child];
            minimum[axis] += measure.minimum[axis];
            preferred[axis] += measure.preferred[axis];
            minimum[1 - axis] = minimum[1 - axis].max(measure.minimum[1 - axis]);
            preferred[1 - axis] = preferred[1 - axis].max(measure.preferred[1 - axis]);
        }
        minimum += config.padding_start + config.padding_end;
        preferred += config.padding_start + config.padding_end;
        let gap = children.len().saturating_sub(1) as f32 * config.spacing;
        minimum[axis] += gap;
        preferred[axis] += gap;
        UiLayoutSource2D {
            minimum,
            preferred,
            priority: 0,
            enabled: true,
        }
    });
    let grid = get!(object, GridLayoutGroup).map(|config| {
        let columns = usize::from(config.columns.max(1));
        let preferred = if let Some(cell) = config.cell_size {
            let count = children.len();
            let rows = count.div_ceil(columns);
            Vec2::new(
                cell.x * columns as f32 + config.spacing * columns.saturating_sub(1) as f32,
                cell.y * rows as f32 + config.spacing * rows.saturating_sub(1) as f32,
            )
        } else {
            let mut size = Vec2::ZERO;
            let mut row = Vec2::ZERO;
            for (position, child) in children.iter().enumerate() {
                let data = &scene.objects[*child];
                if position > 0 && position % columns == 0 {
                    size.y += row.y + config.spacing;
                    row = Vec2::ZERO;
                }
                let measurement = measured[child];
                let child_size = if has_intrinsic_size(data) {
                    measurement.preferred
                } else {
                    get!(data, RectTransform).copied().unwrap_or_default().size
                };
                if position % columns != 0 {
                    row.x += config.spacing;
                }
                row.x += child_size.x;
                row.y = row.y.max(child_size.y);
                size.x = size.x.max(row.x);
            }
            size.y += row.y;
            size
        };
        UiLayoutSource2D {
            minimum: preferred + config.padding_start + config.padding_end,
            preferred: preferred + config.padding_start + config.padding_end,
            priority: 0,
            enabled: true,
        }
    });
    let image = get!(object, Image).map(|img| UiLayoutSource2D {
        minimum: Vec2::ZERO,
        preferred: img.preferred_size(image_sprite_pixels(root, img, ctx), canvas_reference_density(scene,index)),
        priority: 0,
        enabled: true,
    });
    let text = get!(object, TextMeshProUGUI).map(|t| UiLayoutSource2D {
        minimum: Vec2::ZERO,
        preferred: {
            let available = resolved.filter(|(rect, s)| rect.is_finite() && s.is_finite() && *s > 0.)
                .map(|(rect, s)| Vec2::new(rect.width(), rect.height()) / s)
                .or_else(|| get!(object, RectTransform)
                    .filter(|r| r.anchor_max.is_none() && r.size.x > 0.)
                    .map(|r| r.size));
            t.preferred_size(ctx, None, available, scale)
        },
        priority: 0,
        enabled: true,
    });
    let authored = object.components.iter().filter_map(|entry| match entry {
            C::LayoutElement(element) => Some(element),
            _ => None,
        })
        .flat_map(|e| e.sources());
    let input = get!(object, TMP_InputField).map(|_| UiLayoutSource2D {
        minimum: Vec2::ZERO,
        preferred: text.map_or(Vec2::ZERO, |t| t.preferred),
        priority: 1,
        enabled: true,
    });
    UiLayoutMeasurement2D::resolve(
        authored
            .chain(text)
            .chain(image)
            .chain(input)
            .chain(linear_group)
            .chain(grid),
    )
}

fn canvas_reference_density(scene: &Scene, index: usize) -> f32 {
    let mut node = Some(index);
    while let Some(object) = node.and_then(|i| scene.objects.get(i)) {
        if let Some(canvas) = get!(object, Canvas) {
            return canvas.reference_pixels_per_unit;
        }
        node = object.parent;
    }
    100.
}

fn image_sprite_pixels(root: &Path, img: &crate::canvas::CanvasImage2D, ctx: &egui::Context) -> Vec2 {
    if !valid_asset_path(&img.path) {
        return Vec2::ZERO;
    }
    let path = root.join(&img.path);
    let Ok(actual) = path.canonicalize() else {
        return Vec2::ZERO;
    };
    if !root
        .canonicalize()
        .is_ok_and(|base| actual.starts_with(base))
    {
        return Vec2::ZERO;
    }
    let Ok(meta) = actual.metadata() else {
        return Vec2::ZERO;
    };
    let id = egui::Id::new((
        "canvas image dimensions",
        &actual,
        meta.len(),
        meta.modified().ok(),
    ));
    let pixels = ctx.data(|d| d.get_temp::<Vec2>(id)).unwrap_or_else(|| {
        let size = image::image_dimensions(actual)
            .map_or(Vec2::ZERO, |(w, h)| Vec2::new(w as f32, h as f32));
        ctx.data_mut(|d| d.insert_temp(id, size));
        size
    });
    pixels * Vec2::new(img.uv[2] - img.uv[0], img.uv[3] - img.uv[1]).abs()
}

fn has_intrinsic_size(object: &SceneObject) -> bool {
    get!(object, TextMeshProUGUI).is_some()
        || get!(object, Image).is_some()
        || get!(object, HorizontalLayoutGroup).is_some()
        || get!(object, VerticalLayoutGroup).is_some()
        || get!(object, GridLayoutGroup).is_some()
        || get!(object, LayoutElement).is_some_and(|e| e.sources().any(|s| s.enabled))
}

fn layout_sizes(
    scene: &Scene,
    index: usize,
    scope: Scope,
    ctx: &egui::Context,
    in_group: bool,
) -> (egui::Vec2, egui::Vec2) {
    let object = &scene.objects[index];
    let parent = Vec2::new(scope.area.width(), scope.area.height()) / scope.scale;
    let rect = get!(object, RectTransform).copied().unwrap_or_default();
    let use_sources = get!(object, LayoutElement).is_some_and(|e| e.sources().any(|s| s.enabled))
        || (in_group || get!(object, ContentSizeFitter).is_some_and(|f| f.enabled))
            && has_intrinsic_size(object);
    let (mut size, minimum) = if use_sources {
        let measured = scope.measured.and_then(|m| m.get(&index)).copied()
            .unwrap_or_else(|| measure_layout(scope.root, scene, index, ctx, scope.scale));
        (measured.preferred, measured.minimum)
    } else {
        let size = rect.resolved_size(parent);
        (size, size)
    };
    if let Some(fitter) = get!(object, AspectRatioFitter) {
        size.x = size.x.min(size.y * fitter.ratio);
        size.y = size.x / fitter.ratio;
    }
    if use_sources {
        size = size.max(minimum);
    }
    let floor = if use_sources { 0.0 } else { 1.0 };
    let size = egui::vec2(size.x, size.y).max(egui::Vec2::splat(floor)) * scope.scale;
    let min = if use_sources {
        egui::vec2(minimum.x, minimum.y) * scope.scale
    } else {
        size
    };
    (size, min)
}

fn anchored_rect(scene: &Scene, index: usize, scope: Scope, ctx: &egui::Context) -> Rect {
    let config = get!(&scene.objects[index], RectTransform)
        .copied()
        .unwrap_or_default();
    let (size, _) = layout_sizes(scene, index, scope, ctx, false);
    let anchor = config.pivot_anchor();
    let point = scope.area.lerp_inside(egui::vec2(anchor.x, anchor.y));
    let offset = egui::vec2(config.offset.x, config.offset.y) * scope.scale;
    let pivot = egui::vec2(config.pivot.x * size.x, config.pivot.y * size.y);
    Rect::from_min_size(point + offset - pivot, size)
}

fn child_layout(
    scene: &Scene,
    parent: usize,
    scope: Scope,
    ctx: &egui::Context,
) -> Vec<(usize, Rect)> {
    let object = &scene.objects[parent];
    let layout = get!(object, GridLayoutGroup)
        .map(|layout| (usize::from(layout.columns), layout))
        .or_else(|| get!(object, VerticalLayoutGroup).map(|layout| (1, layout)))
        .or_else(|| get!(object, HorizontalLayoutGroup).map(|layout| (usize::MAX, layout)));
    let mut children = Vec::new();
    let mut offset = egui::Vec2::ZERO;
    let mut row_height = 0.0_f32;
    let active = scene.objects.iter().enumerate().filter(|(_, object)| {
        object.parent == Some(parent) && object.active && get!(object, Canvas).is_none()
    });
    let Some((columns, layout)) = layout else {
        return active
            .map(|(i, _)| (i, anchored_rect(scene, i, scope, ctx)))
            .collect();
    };
    let axis = if get!(object, GridLayoutGroup).is_some() {
        None
    } else if get!(object, VerticalLayoutGroup).is_some() {
        Some(1)
    } else if get!(object, HorizontalLayoutGroup).is_some() {
        Some(0)
    } else {
        None
    };
    let mut sizes: Vec<_> = active
        .map(|(i, _)| {
            let (size, min) =
                if let Some(cell) = get!(object, GridLayoutGroup).and_then(|g| g.cell_size) {
                    let size = egui::vec2(cell.x, cell.y) * scope.scale;
                    (size, size)
                } else {
                    layout_sizes(scene, i, scope, ctx, true)
                };
            (i, min, size)
        })
        .collect();
    if let Some(axis) = axis {
        let preferred: f32 = sizes.iter().map(|(_, _, s)| s[axis]).sum();
        let minimum: f32 = sizes.iter().map(|(_, min, _)| min[axis]).sum();
        let available = scope.area.size()[axis]
            - scope.scale
                * (layout.padding_start[axis]
                    + layout.padding_end[axis]
                    + layout.spacing * sizes.len().saturating_sub(1) as f32);
        if preferred > minimum && available < preferred {
            let weight = ((available - minimum) / (preferred - minimum)).clamp(0., 1.);
            for (_, min, size) in &mut sizes {
                let lower = min[axis];
                size[axis] = lower + (size[axis] - lower) * weight;
            }
        }
    }
    let gap = layout.spacing * scope.scale;
    let origin =
        scope.area.min + egui::vec2(layout.padding_start.x, layout.padding_start.y) * scope.scale;
    for (index, _, size) in sizes {
        if !children.is_empty() && children.len() % columns == 0 {
            offset = egui::vec2(0.0, offset.y + row_height + gap);
            row_height = 0.0;
        }
        let rect = Rect::from_min_size(origin + offset, size);
        row_height = row_height.max(size.y);
        offset.x += size.x + gap;
        children.push((index, rect));
    }
    children
}

mod rebuild;
mod controls;
pub use controls::CanvasControlValue;

mod pointers;
pub use pointers::UiPointer2D;

#[cfg(test)]
mod rect_layout_tests {
    use super::*;
    #[test]
    fn image_size_and_fixed_grid_reach_the_canvas_layout_query() {
        let dir=tempfile::tempdir().unwrap();
        let img=image::RgbaImage::new(32,12);
        img.save(dir.path().join("panel.png")).unwrap();
        let editor=Editor::new(Scene{objects:vec![]},dir.path().join("test.ron"));
        let mut group=editor.new_scene_object(crate::scene::ObjectKind::Empty,"Grid");
        group.components.push(C::GridLayoutGroup(crate::canvas::UiLayout2D {
            spacing:4.,columns:2,cell_size:Some(Vec2::new(30.,10.)),padding_start:Vec2::new(1.,2.),padding_end:Vec2::new(3.,4.)
        }));
        let mut child=editor.new_scene_object(crate::scene::ObjectKind::Empty,"Panel");
        child.parent=Some(0);
        child.components.push(C::Image(crate::canvas::CanvasImage2D {
            path:"panel.png".into(),uv:[0.,0.,0.5,1.],..Default::default()
        }));
        let scene=Scene {objects:vec![group,child.clone(),child.clone(),child]};
        let ctx=egui::Context::default();
        let _=ctx.run(Default::default(),|ctx|{
            assert_eq!(measure_layout(dir.path(),&scene,1,ctx,1.).preferred,Vec2::new(16.,12.));
            let grid=measure_layout(dir.path(),&scene,0,ctx,1.);
            assert_eq!(grid.minimum, Vec2::new(68.,30.));
            assert_eq!(grid.preferred, grid.minimum);
            let scope=Scope {measured:None,root:dir.path(),area:Rect::from_min_size(egui::Pos2::ZERO,egui::vec2(80.,40.)),
                scale:1.,interactive:true,opacity:1.,toggle_group:None,scroll_parent:None};
            let rects=child_layout(&scene,0,scope,ctx);
            assert_eq!(rects[2].1.min,egui::pos2(1.,16.));
            assert_eq!(rects[2].1.size(),egui::vec2(30.,10.));
        });
        let mut scene = scene;
        scene.objects[0].components.push(C::Canvas(crate::canvas::Canvas2D {
            reference_pixels_per_unit: 150., ..Default::default()
        }));
        let _ = ctx.run(Default::default(), |ctx| {
            for mode in [crate::canvas::CanvasImageMode::Sliced, crate::canvas::CanvasImageMode::Tiled] {
                let config = scene.objects[1].components.iter_mut().find_map(|c| match c { C::Image(img) => Some(img), _ => None }).unwrap();
                config.mode = mode;
                config.borders = [1., 5., 2., 4.];
                config.pixels_per_unit = 75.;
                assert_eq!(measure_layout(dir.path(), &scene, 1, ctx, 1.).preferred, Vec2::splat(12.));
            }
        });
    }
    #[test]
    fn preferred_axis_uses_the_resolved_rect_and_all_sources() {
        let editor = Editor::new(Scene {objects:Vec::new()}, "sizes.ron");
        let mut obj = editor.new_scene_object(crate::scene::ObjectKind::Empty,"Label");
        let label = crate::canvas::CanvasText2D {text:"word word word word".into(), ..Default::default()};
        obj.components.push(C::TextMeshProUGUI(label.clone()));
        for (priority, width) in [(1,120.),(2,60.),(2,80.)] {
            obj.components.push(C::LayoutElement(crate::canvas::UiLayoutElement2D {
                preferred:Vec2::new(width,-1.),priority,..Default::default()
            }));
        }
        let editor = Editor::new(Scene {objects:vec![obj]}, "sizes.ron");
        let ctx = egui::Context::default();
        let _ = ctx.run(Default::default(), |ctx| {
            let rect=Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(110.,500.));
            let rects=HashMap::from([(0,(rect,2.))]);
            assert_eq!(editor.canvas_preferred_size(0,0,ctx),80.);
            let height=label.preferred_size(ctx,None,Some(Vec2::new(55.,250.)),2.).y;
            assert!(height>label.preferred_size(ctx,None,None,2.).y);
            let m=measure_layout_in_rects(Path::new("."),editor.document.scene(),0,ctx,2.,&rects);
            assert_eq!(m.get_preferred_size(-1),height);
            assert_eq!(editor.canvas_preferred_size(99,0,ctx),0.);
        });
    }
    #[test]
    fn authored_priorities_round_trip_and_drive_queries_and_child_rects() {
        let legacy: crate::canvas::UiLayoutElement2D = ron::from_str("(minimum:(4,8),preferred:(70,24))").unwrap();
        assert!(legacy.enabled && legacy.priority == 1);
        let editor = Editor::new(Scene {objects:Vec::new()}, "sizes.ron");
        let mut group = editor.new_scene_object(crate::scene::ObjectKind::Empty,"Group");
        group.components.push(C::HorizontalLayoutGroup(Default::default()));
        let mut child = editor.new_scene_object(crate::scene::ObjectKind::Empty,"Child");
        child.parent=Some(0);
        let mut config=legacy;
        config.additional_sources.push(crate::canvas::UiLayoutSource2D {
            minimum:Vec2::new(30.,-1.), preferred:Vec2::new(-1.,2.), priority:3, enabled:true
        });
        child.components.push(C::LayoutElement(config));
        let scene=Scene { objects:vec![group,child] };
        let scene:Scene=ron::from_str(&ron::to_string(&scene).unwrap()).unwrap();
        scene.validate().unwrap();
        let editor=Editor::new(scene,"sizes.ron");
        let ctx=egui::Context::default();
        let _=ctx.run(Default::default(),|ctx|{
            let measurement=editor.canvas_layout_measurement(1,ctx);
            assert_eq!(measurement.minimum, Vec2::new(30.,8.));
            assert_eq!(measurement.preferred, Vec2::new(70.,8.));
            let group = editor.canvas_layout_measurement(0,ctx);
            assert_eq!(group.get_min_size(0),30.);
            assert_eq!(group.get_preferred_size(0),70.);
            assert_eq!(group.get_preferred_size(1),8.);
            let scope=Scope {measured:None,root:Path::new("."),area:Rect::from_min_size(egui::Pos2::ZERO,egui::vec2(20.,90.)),
                scale:1.,interactive:true,opacity:1.,toggle_group:None,scroll_parent:None};
            assert_eq!(child_layout(editor.document.scene(),0,scope,ctx)[0].1.size(),egui::vec2(30.,8.));
        });
    }
    #[test]
    fn horizontal_groups_shrink_children_toward_their_individual_minimums() {
        let editor = Editor::new(Scene {objects:Vec::new()}, "ui.ron");
        let mut group = editor.new_scene_object(crate::scene::ObjectKind::Empty,"Group");
        group.components.push(C::HorizontalLayoutGroup(crate::canvas::UiLayout2D {spacing:10., ..Default::default()}));
        let child = |name, min, preferred| {
            let mut child = editor.new_scene_object(crate::scene::ObjectKind::Empty,name);
            child.parent=Some(0);
            child.components.push(C::LayoutElement(crate::canvas::UiLayoutElement2D {
                minimum:Vec2::new(min,4.), preferred:Vec2::new(preferred,12.), ..Default::default()
            }));
            child
        };
        let scene=Scene { objects:vec![group,child("Title",40.,100.),child("Icon",20.,40.)] };
        let ctx=egui::Context::default();
        let _=ctx.run(Default::default(),|ctx|{
            for (width, expected) in [(150.,[100.,40.]),(110.,[70.,30.]),(40.,[40.,20.])] {
                let scope=Scope {measured:None,root:Path::new("."),area:Rect::from_min_size(egui::Pos2::ZERO,egui::vec2(width,60.)),
                    scale:1.,interactive:true,opacity:1.,toggle_group:None,scroll_parent:None};
                let children=child_layout(&scene,0,scope,ctx);
                assert_eq!([children[0].1.width(),children[1].1.width()],expected);
                assert_eq!(children[1].1.min.x,expected[0]+10.);
            }
        });
    }

    #[test]
    fn resolves_stretched_bounds_before_painting() {
        let mut editor = Editor::new(
            Scene {
                objects: Vec::new(),
            },
            "ui.ron",
        );
        let mut canvas = editor.new_scene_object(crate::scene::ObjectKind::Empty, "Canvas");
        canvas.components.push(C::Canvas(Default::default()));
        let mut child = editor.new_scene_object(crate::scene::ObjectKind::Empty, "Child");
        child.parent = Some(0);
        child
            .components
            .push(C::RectTransform(crate::canvas::RectTransform2D {
                anchor_max: Some(Vec2::ONE),
                pivot: Vec2::splat(0.5),
                offset: Vec2::ZERO,
                size: Vec2::splat(-20.),
                ..Default::default()
            }));
        editor.document.scene.objects = vec![canvas, child];
        let ctx = egui::Context::default();
        let world = hecs::World::new();
        let _ = ctx.run(Default::default(), |ctx| {
            for width in [200., 400.] {
                editor.force_update_rect_transforms(
                    ctx,
                    Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(width, 120.)),
                    &world,
                );
                let bounds = editor.canvas_relative_rect_bounds(0, Some(1)).unwrap();
                assert_eq!(bounds.position, Vec2::splat(10.));
                assert_eq!(bounds.size, Vec2::new(width - 20., 100.));
            }
        });
    }
}
