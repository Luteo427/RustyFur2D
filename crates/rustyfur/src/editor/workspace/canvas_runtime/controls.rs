use super::*;

/// Change live widget state without adding an input event to the game's queue.
#[derive(Clone, Debug)]
pub enum CanvasControlValue {
    Text(String),
    Dropdown(usize),
    Toggle(bool),
    Slider(f32),
    Scrollbar(f32),
}

impl CanvasState {
    pub(in crate::editor::workspace) fn stop_scroll(&mut self, index: usize) {
        self.stop_scroll.insert(index);
    }
    pub(in crate::editor::workspace) fn clear_toggle_group(
        &mut self,
        scene: &Scene,
        group: usize,
        notify: bool,
        events: &mut std::collections::VecDeque<GameUiEvent>,
    ) -> bool {
        if scene
            .objects
            .get(group)
            .and_then(|o| get!(o, ToggleGroup))
            .is_none()
        {
            return false;
        }
        if let Some(chosen) = self.chosen.remove(&group) {
            self.values
                .insert((chosen, "toggle"), GameUiValue::Toggle(false));
            if let Some(object) = scene.objects.get(chosen).filter(|_| notify) {
                if let Some(toggle) = get!(object, Toggle) {
                    super::super::ui_tools::push_event(
                        events,
                        GameUiEvent {
                            id: event_path(scene, chosen, supplied(&toggle.event_id, &object.name)),
                            value: GameUiValue::Toggle(false),
                        },
                    );
                }
            }
        }
        true
    }

    pub(super) fn apply_input_focus(&mut self, ui: &egui::Ui, index: usize, id: egui::Id) {
        if let Some(clear) = self.release_focus.remove(&index) {
            ui.memory_mut(|m| m.surrender_focus(id));
            if clear {
                if let Some(mut state) = egui::TextEdit::load_state(ui.ctx(), id) {
                    if let Some(range) = state.cursor.char_range() {
                        state
                            .cursor
                            .set_char_range(Some(egui::text::CCursorRange::one(range.primary)));
                        state.store(ui.ctx(), id);
                    }
                }
            }
        }
        if self.focus_request == Some(index) && ui.is_enabled() {
            ui.memory_mut(|m| m.request_focus(id));
            self.focus_request = None;
        }
    }

    pub(in crate::editor::workspace) fn request_input_focus(
        &mut self,
        index: usize,
        active: bool,
        clear_selection: bool,
    ) {
        if active {
            self.focus_request = Some(index);
            self.release_focus.remove(&index);
        } else {
            if self.focus_request == Some(index) {
                self.focus_request = None;
            }
            self.release_focus.insert(index, clear_selection);
        }
    }

    pub(in crate::editor::workspace) fn set_silent(
        &mut self,
        scene: &Scene,
        index: usize,
        value: CanvasControlValue,
    ) -> bool {
        let Some(object) = scene.objects.get(index) else {
            return false;
        };
        let ancestor = |mut current: Option<usize>,
                        check: fn(&crate::scene::SceneObject) -> bool| {
            while let Some(i) = current {
                let obj = scene.objects.get(i)?;
                if check(obj) {
                    return Some(i);
                }
                current = obj.parent;
            }
            None
        };
        let (key, stored) = match value {
            CanvasControlValue::Text(v) if get!(object, TMP_InputField).is_some() => {
                ("text", GameUiValue::Text(v))
            }
            CanvasControlValue::Dropdown(v) => {
                let Some(config) = get!(object, TMP_Dropdown) else {
                    return false;
                };
                let config = self.dropdown_options.get(&index).unwrap_or(config);
                if config.options.is_empty() {
                    return false;
                }
                self.dropdowns
                    .insert(index, v.min(config.options.len() - 1));
                return true;
            }
            CanvasControlValue::Toggle(v) if get!(object, Toggle).is_some() => {
                if let Some(group) = ancestor(Some(index), |o| {
                    get!(o, ToggleGroup).is_some_and(|g| g.enabled)
                }) {
                    if v {
                        self.chosen.insert(group, index);
                    } else if self.chosen.get(&group) == Some(&index) {
                        self.chosen.remove(&group);
                    }
                }
                ("toggle", GameUiValue::Toggle(v))
            }
            CanvasControlValue::Slider(v) | CanvasControlValue::Scrollbar(v) if v.is_finite() => {
                let scrollbar = matches!(value, CanvasControlValue::Scrollbar(_));
                let range = if scrollbar {
                    get!(object, Scrollbar)
                } else {
                    get!(object, Slider)
                };
                let Some(range) = range else { return false };
                let clamped = v.clamp(range.min, range.max);
                if scrollbar {
                    if let Some(parent) = ancestor(object.parent, |o| get!(o, ScrollRect).is_some())
                    {
                        self.scroll
                            .insert(parent, (clamped - range.min) / (range.max - range.min));
                    }
                }
                (
                    if scrollbar { "scrollbar" } else { "slider" },
                    GameUiValue::Number(clamped),
                )
            }
            _ => return false,
        };
        self.values.insert((index, key), stored);
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn text_focus_is_applied_and_released_on_the_widget() {
        let ctx = egui::Context::default();
        let mut canvas = CanvasState::default();
        let id = egui::Id::new("canvas input");
        let mut text = String::from("sample");
        let mut frame = |canvas: &mut CanvasState| {
            let _ = ctx.run(Default::default(), |ctx| {
                egui::CentralPanel::default().show(ctx, |ui| {
                    canvas.apply_input_focus(ui, 5, id);
                    ui.add(egui::TextEdit::singleline(&mut text).id(id));
                });
            });
        };
        frame(&mut canvas);
        canvas.request_input_focus(5, true, false);
        frame(&mut canvas);
        assert!(ctx.memory(|m| m.has_focus(id)));
        canvas.request_input_focus(5, false, true);
        frame(&mut canvas);
        assert!(!ctx.memory(|m| m.has_focus(id)));
    }
}
