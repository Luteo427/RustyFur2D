mod relative_bounds;
use super::*;
use crate::project_data::{self, GameUiLayout, UiElement, UiElementKind};
use std::collections::{HashMap, VecDeque};

#[derive(Clone, Debug, PartialEq)]
pub enum GameUiValue {
    Click,
    Toggle(bool),
    Text(String),
    Number(f32),
    Pointer([f32; 2]),
    Touch {
        phase: &'static str,
        position: [f32; 2],
    },
    WorldHit {
        name: String,
        position: [f32; 2],
    },
}

#[derive(Clone, Debug, PartialEq)]
pub struct GameUiEvent {
    pub id: String,
    pub value: GameUiValue,
}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct CanvasSelectionEvent2D {
    pub object:usize,
    pub selected:bool,
    pub pointer:Option<UiPointer2D>,
}

struct ElementTrace {
    id: String,
    label: String,
    kind: UiElementKind,
    rect: Rect,
    hovered: bool,
    focused: bool,
    enabled: bool,
}

#[derive(Default)]
pub(super) struct UiTools {
    root: Option<PathBuf>,
    layout: GameUiLayout,
    trace: Vec<ElementTrace>,
    values: HashMap<String, GameUiValue>,
    events: VecDeque<GameUiEvent>,
    was_playing: bool,
    shown: bool,
    canvas: super::canvas_runtime::CanvasState,
}

impl Editor {
    fn ensure_game_ui(&mut self) {
        let root = self.project_asset_root();
        if self.workspace.ui_tools.root.as_deref() != Some(root) {
            let root = root.to_owned();
            let layout = GameUiLayout::load(&root).unwrap_or_else(|error| {
                self.workspace.log(true, format!("{error:#}"));
                GameUiLayout::default()
            });
            self.workspace.ui_tools = UiTools {
                root: Some(root),
                layout,
                ..Default::default()
            };
        }
    }

    pub(super) fn begin_ui_frame(&mut self) {
        self.ensure_game_ui();
        let state = &mut self.workspace.ui_tools;
        state.canvas.pointers.clear_hits();
        state.canvas.resolved_rects.clear();
        state.canvas.virtual_keys.clear();
        state.canvas.uv1.clear();
        if !state.shown {
            state.trace.clear();
        }
        state.shown = false;
        if state.was_playing != self.workspace.playing {
            state.was_playing = self.workspace.playing;
            state.values.clear();
            state.events.clear();
            let handler = state.canvas.selection_handler.take();
            state.canvas = Default::default();
            state.canvas.selection_handler = handler;
        }
    }

    /// Observe every dirty notification, including duplicate requests, and the coalesced passes.
    pub fn set_canvas_update_handler(&mut self, handler: impl FnMut(usize,crate::canvas::CanvasUpdate2D) + Send + Sync + 'static) {
        self.ensure_game_ui();
        self.workspace.ui_tools.canvas.update_handler(Some(Box::new(handler)));
    }

    pub fn clear_canvas_update_handler(&mut self) {
        self.workspace.ui_tools.canvas.update_handler(None);
    }

    fn dirty_graphic(&mut self, object: usize, event: crate::canvas::CanvasUpdate2D) -> bool {
        self.ensure_game_ui();
        let scene = self.localized_scene.as_ref().unwrap_or(&self.document.scene);
        self.workspace.ui_tools.canvas.dirty(scene, object, event, self.workspace.playing)
    }

    pub fn set_layout_dirty(&mut self, object: usize) -> bool {
        self.dirty_graphic(object, crate::canvas::CanvasUpdate2D::LayoutDirty)
    }
    pub fn set_vertices_dirty(&mut self, object: usize) -> bool {
        self.dirty_graphic(object, crate::canvas::CanvasUpdate2D::VerticesDirty)
    }
    pub fn set_material_dirty(&mut self, object: usize) -> bool {
        self.dirty_graphic(object, crate::canvas::CanvasUpdate2D::MaterialDirty)
    }
    pub fn mark_layout_for_rebuild(&mut self, object: usize) -> bool {
        self.ensure_game_ui();
        let scene = self.localized_scene.as_ref().unwrap_or(&self.document.scene);
        self.workspace.ui_tools.canvas.mark_layout(scene,object,self.workspace.playing)
    }

    /// Recalculate just this subtree without consuming the deferred layout or graphics queues.
    pub fn force_rebuild_layout_immediate(&mut self, object: usize, ctx: &egui::Context, viewport: Rect, world: &hecs::World) -> bool {
        self.rebuild_canvas_pass(Some(object),ctx,viewport,world)
    }

    pub fn force_update_canvases(&mut self, ctx: &egui::Context, viewport: Rect, world: &hecs::World) {
        self.rebuild_canvas_pass(None,ctx,viewport,world);
    }

    fn rebuild_canvas_pass(&mut self, object: Option<usize>, ctx: &egui::Context, viewport: Rect, world: &hecs::World) -> bool {
        self.ensure_game_ui();
        let root=self.project_asset_root().to_owned();
        let frame=super::canvas_runtime::CanvasFrame {
            scene:self.localized_scene.as_ref().unwrap_or(&self.document.scene),
            root:&root, world, playing:self.workspace.playing, entities:&self.preview_entities,
            camera:self.last_game_camera.as_ref().unwrap_or(&self.workspace.gameplay_camera),
        };
        let canvas=&mut self.workspace.ui_tools.canvas;
        if let Some(i)=object { return canvas.immediate(ctx,viewport,&frame,i); }
        canvas.flush_rebuilds(ctx,viewport,&frame);
        true
    }

    /// Recalculate screen and world canvas rectangles for bounds queries before rendering.
    pub fn force_update_rect_transforms(&mut self, ctx: &egui::Context, viewport: Rect, world: &hecs::World) {
        let root = self.project_asset_root().to_owned();
        let scene = self.localized_scene.as_ref().unwrap_or(&self.document.scene);
        self.workspace.ui_tools.canvas.resolve_layout(&root, ctx, viewport, scene, world, &self.preview_entities,
            self.last_game_camera.as_ref().unwrap_or(&self.workspace.gameplay_camera));
    }

    /// Intrinsic sizes in canvas units. Query during an egui frame when measuring text.
    pub fn canvas_layout_measurement(&self, object: usize, ctx: &egui::Context) -> crate::canvas::UiLayoutMeasurement2D {
        let scene = self.localized_scene.as_ref().unwrap_or(&self.document.scene);
        if object >= scene.objects.len() || !scene.active_in_hierarchy(object) { return Default::default() }
        let scale = self.workspace.ui_tools.canvas.resolved_rects.get(&object).map_or(1., |(_,scale)| *scale);
        super::canvas_runtime::measure_layout_in_rects(self.project_asset_root(), scene, object, ctx, scale,
            &self.workspace.ui_tools.canvas.resolved_rects)
    }

    /// The horizontal dimension is axis zero. Every other axis requests height.
    pub fn canvas_preferred_size(&self, object: usize, axis: i32, ctx: &egui::Context) -> f32 {
        self.canvas_layout_measurement(object, ctx).get_preferred_size(axis)
    }

    /// Edit options during play. The override lasts until the canvas session is reset.
    pub fn edit_canvas_dropdown(&mut self, object: usize, clear: bool, edit: impl FnOnce(&mut crate::canvas::UiDropdown2D)) -> bool {
        self.ensure_game_ui();
        let scene = self.localized_scene.as_ref().unwrap_or(&self.document.scene);
        let Some(authored) = scene.objects.get(object).and_then(|o| o.components.iter().find_map(|c| match c {
            crate::object_components::ObjectComponent::TMP_Dropdown(d) => Some(d),
            _ => None,
        })) else { return false; };
        let canvas = &mut self.workspace.ui_tools.canvas;
        let config = canvas.dropdown_options.entry(object).or_insert_with(|| authored.clone());
        if clear {
            config.clear_options();
            canvas.dropdowns.insert(object,0);
        }
        edit(config);
        true
    }

    pub fn set_canvas_value_without_notify(
        &mut self,
        object: usize,
        value: CanvasControlValue,
    ) -> bool {
        self.ensure_game_ui();
        let scene = self
            .localized_scene
            .as_ref()
            .unwrap_or(&self.document.scene);
        self.workspace
            .ui_tools
            .canvas
            .set_silent(scene, object, value)
    }

    /// Apply keyboard focus on the next frame in which the canvas input is drawn.
    pub fn set_canvas_input_focus(
        &mut self,
        object: usize,
        active: bool,
        clear_selection: bool,
    ) -> bool {
        self.ensure_game_ui();
        let Some(node) = self.runtime_scene().objects.get(object) else {
            return false;
        };
        if !node.components.iter().any(|c| {
            matches!(
                c,
                crate::object_components::ObjectComponent::TMP_InputField(_)
            )
        }) {
            return false;
        }
        self.workspace
            .ui_tools
            .canvas
            .request_input_focus(object, active, clear_selection);
        true
    }

    pub fn clear_canvas_toggle_group(&mut self, group: usize, notify: bool) -> bool {
        self.ensure_game_ui();
        let scene = self
            .localized_scene
            .as_ref()
            .unwrap_or(&self.document.scene);
        let tools = &mut self.workspace.ui_tools;
        tools
            .canvas
            .clear_toggle_group(scene, group, notify, &mut tools.events)
    }

    pub fn stop_canvas_scroll(&mut self, object: usize) -> bool {
        self.ensure_game_ui();
        let Some(node) = self.runtime_scene().objects.get(object) else {
            return false;
        };
        if !node
            .components
            .iter()
            .any(|c| matches!(c, crate::object_components::ObjectComponent::ScrollRect(_)))
        {
            return false;
        }
        self.workspace.ui_tools.canvas.stop_scroll(object);
        true
    }

    pub fn is_pointer_over_game_ui(&self, pointer: UiPointer2D) -> bool {
        self.workspace.ui_tools.canvas.pointers.is_over(pointer)
    }
    pub fn selected_game_ui_object(&self)->Option<usize>{self.workspace.ui_tools.canvas.selected}
    pub fn set_selected_game_ui_object(&mut self, object:Option<usize>,pointer:Option<UiPointer2D>)->bool{
        self.ensure_game_ui();
        let scene=self.localized_scene.as_ref().unwrap_or(&self.document.scene);
        self.workspace.ui_tools.canvas.select(scene,object,pointer)
    }
    /// Deliver both selection notifications synchronously with the same caller-owned payload.
    pub fn set_selected_game_ui_object_with_data(
        &mut self,
        object: Option<usize>,
        pointer: Option<UiPointer2D>,
        data: &mut dyn std::any::Any,
    ) -> bool {
        self.ensure_game_ui();
        let scene = self
            .localized_scene
            .as_ref()
            .unwrap_or(&self.document.scene);
        self.workspace
            .ui_tools
            .canvas
            .select_with_data(scene, object, pointer, data)
    }

    /// The callback receives the recipient, current selection at delivery, and event data.
    /// It also runs for selection changes originating from canvas controls.
    pub fn set_canvas_selection_handler(
        &mut self,
        handler: impl FnMut(CanvasSelectionEvent2D, Option<usize>, &mut dyn std::any::Any)
            + Send
            + Sync
            + 'static,
    ) {
        self.ensure_game_ui();
        self.workspace.ui_tools.canvas.selection_handler = Some(Box::new(handler));
    }

    pub fn clear_canvas_selection_handler(&mut self) {
        self.workspace.ui_tools.canvas.selection_handler = None;
    }

    pub fn take_canvas_selection_events(&mut self)->impl Iterator<Item=CanvasSelectionEvent2D>+'_ {
        self.workspace.ui_tools.canvas.selection_events.drain(..)
    }

    pub fn take_game_ui_events(&mut self) -> impl Iterator<Item = GameUiEvent> + '_ {
        self.workspace.ui_tools.events.drain(..)
    }

    pub fn ui_uv1(&self, object: &str) -> Option<[[f32; 2]; 4]> {
        self.workspace.ui_tools.canvas.uv1.get(object).copied()
    }

    pub fn virtual_keys(&self) -> &[crate::KeyCode] {
        &self.workspace.ui_tools.canvas.virtual_keys
    }

    pub fn virtual_mouse(&self) -> Option<crate::canvas::VirtualMouse2D> {
        if !self.workspace.playing || self.paused {
            return None;
        }
        let scene = self.runtime_scene();
        scene
            .objects
            .iter()
            .enumerate()
            .filter(|(index, _)| scene.active_in_hierarchy(*index))
            .find_map(|(_, object)| {
                object.components.iter().find_map(|component| {
                    if let crate::object_components::ObjectComponent::VirtualMouseInput(config) =
                        component
                    {
                        Some(*config)
                    } else {
                        None
                    }
                })
            })
    }

    pub fn route_ui_actions(&mut self, input: &crate::input::Input) {
        use crate::object_components::ObjectComponent;
        if !self.workspace.playing {
            return;
        }
        let scene = self.runtime_scene();
        let modules: Vec<_> = scene
            .objects
            .iter()
            .enumerate()
            .filter(|(index, _)| scene.active_in_hierarchy(*index))
            .flat_map(|(_, object)| {
                object.components.iter().filter_map(|component| {
                    if let ObjectComponent::InputSystemUIInputModule(config) = component {
                        Some((object.name.clone(), config.clone()))
                    } else {
                        None
                    }
                })
            })
            .collect();
        if modules.is_empty() {
            return;
        }
        let bindings = self.input_actions();
        let mut events = Vec::new();
        for (name, module) in modules {
            if bindings.pressed(&module.submit, input) {
                events.push(GameUiEvent {
                    id: format!("{name}.Submit"),
                    value: GameUiValue::Click,
                });
            }
            if bindings.pressed(&module.cancel, input) {
                events.push(GameUiEvent {
                    id: format!("{name}.Cancel"),
                    value: GameUiValue::Click,
                });
            }
        }
        for event in events {
            push_event(&mut self.workspace.ui_tools.events, event);
        }
    }

    pub(super) fn ui_world_raycast(&mut self, ui: &egui::Ui, world: &hecs::World, rect: Rect) {
        use crate::object_components::ObjectComponent;
        if !self.workspace.playing || !rect.is_positive() {
            return;
        }
        let Some(point) = ui
            .input(|input| {
                input
                    .pointer
                    .primary_clicked()
                    .then(|| input.pointer.interact_pos())
                    .flatten()
            })
            .filter(|point| rect.contains(*point))
        else {
            return;
        };
        let scene = self.runtime_scene();
        let routes: Vec<_> = scene
            .objects
            .iter()
            .enumerate()
            .filter(|(index, _)| scene.active_in_hierarchy(*index))
            .flat_map(|(_, object)| {
                object.components.iter().filter_map(|component| {
                    if let ObjectComponent::Physics2DRaycaster(config) = component {
                        Some(if config.event.is_empty() {
                            object.name.clone()
                        } else {
                            config.event.clone()
                        })
                    } else {
                        None
                    }
                })
            })
            .collect();
        if routes.is_empty() {
            return;
        }
        let camera = self
            .last_game_camera
            .as_ref()
            .unwrap_or(&self.workspace.gameplay_camera);
        let at = (point - rect.min) / rect.size();
        let target = camera
            .point_on_plane(Vec2::new(at.x, at.y), rect.width() / rect.height(), 0.0)
            .truncate();
        let hit = world
            .query::<(
                &String,
                &Transform,
                Option<&Collider2D>,
                Option<&crate::components::CircleCollider2D>,
            )>()
            .iter()
            .filter(|(_, (_, transform, collider, circle))| {
                let delta = target - transform.position.truncate();
                collider.is_some_and(|collider| delta.abs().cmple(collider.half_extents).all())
                    || circle.is_some_and(|circle| {
                        (delta - circle.offset).length_squared() <= circle.radius * circle.radius
                    })
            })
            .map(|(_, (name, transform, _, _))| (name.clone(), transform.position.z))
            .max_by(|a, b| a.1.total_cmp(&b.1));
        if let Some((name, _)) = hit {
            for id in routes {
                push_event(
                    &mut self.workspace.ui_tools.events,
                    GameUiEvent {
                        id,
                        value: GameUiValue::WorldHit {
                            name: name.clone(),
                            position: target.to_array(),
                        },
                    },
                );
            }
        }
    }

    pub(super) fn show_runtime_ui(
        &mut self,
        ui: &mut egui::Ui,
        viewport: Rect,
        world: &hecs::World,
    ) {
        let tools = &mut self.workspace.ui_tools;
        tools.canvas.pointers.begin(ui);
        if let Some(root) = tools.root.as_deref() {
            let scene = self
                .localized_scene
                .as_ref()
                .unwrap_or(&self.document.scene);
            tools.canvas.show(
                ui,
                viewport,
                super::canvas_runtime::CanvasFrame {
                    scene,
                    root,
                    world,
                    playing: self.workspace.playing,
                    entities: &self.preview_entities,
                    camera: self
                        .last_game_camera
                        .as_ref()
                        .unwrap_or(&self.workspace.gameplay_camera),
                },
                &mut tools.events,
            );
            if scene.objects.iter().enumerate().any(|(index, object)| {
                scene.active_in_hierarchy(index)
                    && object.components.iter().any(|component| {
                        matches!(
                            component,
                            crate::object_components::ObjectComponent::UIDocument(_)
                        )
                    })
            }) {
                return;
            }
        }
        if !tools.layout.visible || viewport.width() < 30.0 || viewport.height() < 30.0 {
            return;
        }
        tools.shown = true;
        tools.trace.clear();
        let size = egui::vec2(viewport.width().min(280.0), viewport.height());
        let rect = Rect::from_min_size(viewport.min, size).shrink(6.0);
        let mut overlay = ui.new_child(egui::UiBuilder::new().id_salt("game_ui").max_rect(rect));
        overlay.set_clip_rect(ui.clip_rect().intersect(rect));
        egui::Frame::group(overlay.style())
            .fill(Color32::from_black_alpha(205))
            .show(&mut overlay, |ui| {
                egui::ScrollArea::vertical()
                    .max_height((rect.height() - 24.0).max(1.0))
                    .show(ui, |ui| {
                        if !tools.layout.title.is_empty() {
                            ui.heading(&tools.layout.title);
                        }
                        let viewport_clip = ui.clip_rect();
                        render_document(
                            ui,
                            &tools.layout,
                            &mut tools.values,
                            self.workspace.playing,
                            |element, response, event| {
                                if self.workspace.playing {
                                    tools
                                        .canvas
                                        .pointers
                                        .hit_rect(response.rect.intersect(viewport_clip));
                                }
                                if let Some(value) = event {
                                    tools.events.push_back(GameUiEvent {
                                        id: element.id.clone(),
                                        value,
                                    });
                                    if tools.events.len() > 128 {
                                        tools.events.pop_front();
                                    }
                                }
                                tools.trace.push(ElementTrace {
                                    id: element.id.clone(),
                                    label: element.label.clone(),
                                    kind: element.kind,
                                    rect: response.rect,
                                    hovered: response.hovered(),
                                    focused: response.has_focus(),
                                    enabled: response.enabled(),
                                });
                            },
                        );
                    });
            });
    }

    pub(super) fn ui_builder(&mut self, ui: &mut egui::Ui) {
        self.ensure_game_ui();
        ui.horizontal_wrapped(|ui| {
            if ui.button("Save UI").clicked() {
                self.report(
                    project_data::save(self.project_asset_root(), &self.workspace.ui_tools.layout),
                    "Saved game UI",
                );
            }
            if ui.button("Reload UI").clicked() {
                let result = GameUiLayout::load(self.project_asset_root()).map(|layout| {
                    self.workspace.ui_tools.layout = layout;
                    self.workspace.ui_tools.values.clear();
                });
                self.report(result, "Reloaded game UI");
            }
            if ui.button("Open Game").clicked() {
                self.show_panel(Panel::Game);
            }
        });
        let layout = &mut self.workspace.ui_tools.layout;
        ui.checkbox(&mut layout.visible, "Show in Game");
        ui.add(egui::TextEdit::singleline(&mut layout.title).hint_text("Panel title"));
        ui.horizontal_wrapped(|ui| {
            for kind in UiElementKind::ALL {
                if ui.button(format!("Add {}", kind.name())).clicked() {
                    let mut number = layout.elements.len() + 1;
                    while layout
                        .elements
                        .iter()
                        .any(|element| element.id == format!("element_{number}"))
                    {
                        number += 1;
                    }
                    layout.elements.push(UiElement {
                        id: format!("element_{number}"),
                        kind,
                        label: kind.name().to_owned(),
                        enabled: true,
                        parent: None,
                    });
                }
            }
        });
        let mut remove = None;
        let mut swap = None;
        let mut rename = None;
        let count = layout.elements.len();
        let parents: Vec<_> = layout
            .elements
            .iter()
            .filter(|element| element.kind.container())
            .map(|element| (element.id.clone(), element.label.clone()))
            .collect();
        egui::ScrollArea::vertical().show(ui, |ui| {
            for (index, element) in layout.elements.iter_mut().enumerate() {
                ui.push_id(index, |ui| {
                    ui.horizontal_wrapped(|ui| {
                        ui.strong(element.kind.name());
                        ui.checkbox(&mut element.enabled, "Enabled");
                        if ui.add_enabled(index > 0, egui::Button::new("↑")).clicked() {
                            swap = Some((index, index - 1));
                        }
                        if ui
                            .add_enabled(index + 1 < count, egui::Button::new("↓"))
                            .clicked()
                        {
                            swap = Some((index, index + 1));
                        }
                        if ui.small_button("Remove").clicked() {
                            remove = Some(index);
                        }
                    });
                    let old_id = element.id.clone();
                    if ui
                        .add(egui::TextEdit::singleline(&mut element.id).hint_text("Element ID"))
                        .changed()
                    {
                        rename = Some((old_id, element.id.clone()));
                    }
                    ui.add(
                        egui::TextEdit::singleline(&mut element.label).hint_text("Visible label"),
                    );
                    egui::ComboBox::from_label("Parent")
                        .selected_text(element.parent.as_deref().unwrap_or("Root"))
                        .show_ui(ui, |ui| {
                            ui.selectable_value(&mut element.parent, None, "Root");
                            for (id, label) in &parents {
                                if id != &element.id {
                                    ui.selectable_value(
                                        &mut element.parent,
                                        Some(id.clone()),
                                        format!("{label} ({id})"),
                                    );
                                }
                            }
                        });
                    ui.separator();
                });
            }
        });
        if let Some(index) = remove {
            let removed = layout.elements.remove(index);
            for element in &mut layout.elements {
                if element.parent.as_ref() == Some(&removed.id) {
                    element.parent = removed.parent.clone();
                }
            }
        } else if let Some((a, b)) = swap {
            layout.elements.swap(a, b);
        }
        if let Some((old, new)) = rename {
            for element in &mut layout.elements {
                if element.parent.as_ref() == Some(&old) {
                    element.parent = Some(new.clone());
                }
            }
        }
    }

    pub(super) fn ui_debugger(&mut self, ui: &mut egui::Ui, accessibility: bool) {
        let trace = self.workspace.ui_tools.trace.as_slice();
        if trace.is_empty() {
            ui.label("Open Game and enable Show in Game in UI Builder.");
            return;
        }
        let heading = if accessibility {
            "Game UI roles and accessible labels"
        } else {
            "Rendered Game UI"
        };
        ui.heading(heading);
        egui::ScrollArea::vertical().show(ui, |ui| {
            for element in trace.iter() {
                ui.horizontal_wrapped(|ui| {
                    ui.strong(element.kind.name());
                    ui.label(&element.label);
                    if accessibility {
                        if element.label.trim().is_empty() {
                            ui.colored_label(Color32::YELLOW, "Missing label");
                        }
                        if element.focused {
                            ui.label("Focused");
                        }
                    } else {
                        ui.monospace(&element.id);
                        ui.label(format!(
                            "{:.0} × {:.0}",
                            element.rect.width(),
                            element.rect.height()
                        ));
                        if element.hovered {
                            ui.label("Hovered");
                        }
                        if !element.enabled {
                            ui.label("Disabled");
                        }
                    }
                });
            }
        });
    }
}

pub(super) fn render_element(
    ui: &mut egui::Ui,
    element: &UiElement,
    value: &mut GameUiValue,
) -> (egui::Response, Option<GameUiValue>) {
    match element.kind {
        UiElementKind::Row | UiElementKind::Column => (ui.label(&element.label), None),
        UiElementKind::Label => (ui.label(&element.label), None),
        UiElementKind::Button => {
            let response = ui.button(&element.label);
            let event = response.clicked().then_some(GameUiValue::Click);
            (response, event)
        }
        UiElementKind::Toggle => {
            let mut state = matches!(value, GameUiValue::Toggle(true));
            let response = ui.checkbox(&mut state, &element.label);
            *value = GameUiValue::Toggle(state);
            let event = response.changed().then(|| value.clone());
            (response, event)
        }
        UiElementKind::TextInput => {
            if !matches!(value, GameUiValue::Text(_)) {
                *value = GameUiValue::Text(String::new());
            }
            let GameUiValue::Text(text) = value else {
                unreachable!();
            };
            let response = ui.add(egui::TextEdit::singleline(text).hint_text(&element.label));
            let event = response.changed().then(|| value.clone());
            (response, event)
        }
    }
}

pub(super) fn render_document(
    ui: &mut egui::Ui,
    layout: &GameUiLayout,
    values: &mut HashMap<String, GameUiValue>,
    interactive: bool,
    mut observe: impl FnMut(&UiElement, egui::Response, Option<GameUiValue>),
) {
    let mut nodes: HashMap<Option<&str>, Vec<&UiElement>> = HashMap::new();
    for element in &layout.elements {
        nodes
            .entry(element.parent.as_deref())
            .or_default()
            .push(element);
    }
    if !interactive {
        ui.disable();
    }
    DocumentDraw {
        nodes,
        values,
        observe: &mut observe,
    }
    .children(ui, None, 0);
}

struct DocumentDraw<'a, F> {
    nodes: HashMap<Option<&'a str>, Vec<&'a UiElement>>,
    values: &'a mut HashMap<String, GameUiValue>,
    observe: &'a mut F,
}

impl<F: FnMut(&UiElement, egui::Response, Option<GameUiValue>)> DocumentDraw<'_, F> {
    fn children(&mut self, ui: &mut egui::Ui, parent: Option<&str>, depth: usize) {
        if depth >= 64 {
            return;
        }
        let Some(children) = self.nodes.get(&parent).cloned() else {
            return;
        };
        for element in children {
            let (response, event) = ui
                .push_id(&element.id, |ui| {
                    ui.add_enabled_ui(element.enabled, |ui| {
                        if element.kind.container() {
                            let response = ui
                                .group(|ui| {
                                    if !element.label.is_empty() {
                                        ui.strong(&element.label);
                                    }
                                    if element.kind == UiElementKind::Row {
                                        ui.horizontal_wrapped(|ui| {
                                            self.children(ui, Some(&element.id), depth + 1)
                                        });
                                    } else {
                                        self.children(ui, Some(&element.id), depth + 1);
                                    }
                                })
                                .response;
                            (response, None)
                        } else {
                            let value = self
                                .values
                                .entry(element.id.clone())
                                .or_insert(GameUiValue::Click);
                            render_element(ui, element, value)
                        }
                    })
                    .inner
                })
                .inner;
            (self.observe)(element, response, event);
        }
    }
}

pub(super) fn push_event(events: &mut VecDeque<GameUiEvent>, event: GameUiEvent) {
    if events.len() >= 128 {
        events.pop_front();
    }
    events.push_back(event);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn game_ui_uses_saved_layout_and_emits_button_events_in_play_mode() -> Result<()> {
        let root = tempfile::tempdir()?;
        project_data::save(
            root.path(),
            &GameUiLayout {
                visible: true,
                title: "Demo".into(),
                elements: vec![UiElement {
                    id: "start".into(),
                    kind: UiElementKind::Button,
                    parent: None,
                    label: "Start Game".into(),
                    enabled: true,
                }],
            },
        )?;
        let mut editor = Editor::new(
            Scene { objects: vec![] },
            root.path().join("playground.ron"),
        );
        editor.workspace.playing = true;
        let ctx = egui::Context::default();
        let frame = |editor: &mut Editor, events| {
            editor.begin_ui_frame();
            ctx.run(
                egui::RawInput {
                    events,
                    screen_rect: Some(Rect::from_min_size(Pos2::ZERO, egui::vec2(640.0, 480.0))),
                    ..Default::default()
                },
                |ctx| {
                    egui::CentralPanel::default().show(ctx, |ui| {
                        editor.show_runtime_ui(ui, ui.max_rect(), &hecs::World::new());
                    });
                },
            )
        };
        frame(&mut editor, vec![]);
        frame(&mut editor, vec![]);
        let pos = editor.workspace.ui_tools.trace[0].rect.center();
        let event = |pressed| egui::Event::PointerButton {
            pos,
            pressed,
            button: egui::PointerButton::Primary,
            modifiers: egui::Modifiers::NONE,
        };
        frame(
            &mut editor,
            vec![egui::Event::PointerMoved(pos), event(true)],
        );
        frame(&mut editor, vec![event(false)]);
        assert_eq!(
            editor.take_game_ui_events().collect::<Vec<_>>(),
            vec![GameUiEvent {
                id: "start".into(),
                value: GameUiValue::Click
            }]
        );
        Ok(())
    }
}

pub use super::canvas_runtime::{CanvasControlValue, UiPointer2D};
