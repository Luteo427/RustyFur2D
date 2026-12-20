use super::*;

impl Editor {
    pub(super) fn activate_scene_tab(&mut self, index: usize) {
        self.finish_drag();
        self.finish_tile_stroke();
        std::mem::swap(&mut self.document, &mut self.inactive_scenes[index]);
        self.select_only(None);
        self.workspace.selected_asset = None;
        self.workspace.thumbnail = None;
    }

    pub(super) fn poll_scene_tab(&mut self) -> bool {
        if self.workspace.playing
            || self.close_prompt
            || !self
                .pending_scene
                .as_ref()
                .is_some_and(|(_, load)| load.is_finished())
        {
            return false;
        }
        let (path, load) = self.pending_scene.take().expect("Finished scene load");
        match load.finish() {
            Ok(scene) => {
                self.inactive_scenes.push(SceneDocument::new(scene, path));
                self.activate_scene_tab(self.inactive_scenes.len() - 1);
                true
            }
            Err(error) => {
                self.report(Err(error), "");
                false
            }
        }
    }

    fn scene_tabs(&mut self, ui: &mut egui::Ui, changed: &mut bool) {
        let mut switch = None;
        let mut close = None;
        let mut close_active = false;
        let label = |document: &SceneDocument| {
            format!(
                "{}{}",
                document
                    .path()
                    .file_stem()
                    .unwrap_or_default()
                    .to_string_lossy(),
                if document.dirty() { " *" } else { "" }
            )
        };
        ui.add_enabled_ui(!self.workspace.playing, |ui| {
            ui.horizontal_wrapped(|ui| {
                for (index, scene) in self.inactive_scenes.iter().enumerate() {
                    let tab = ui
                        .selectable_label(false, label(scene))
                        .on_hover_text(scene.path().display().to_string());
                    if tab.clicked() {
                        switch = Some(index);
                    }
                    tab.context_menu(|ui| {
                        if ui
                            .add_enabled(!scene.dirty(), egui::Button::new("Close Tab"))
                            .clicked()
                        {
                            close = Some(index);
                            ui.close_menu();
                        }
                    });
                }
                let active = ui
                    .selectable_label(true, label(&self.document))
                    .on_hover_text(self.document.path().display().to_string());
                active.context_menu(|ui| {
                    if ui
                        .add_enabled(
                            !self.document.dirty() && !self.inactive_scenes.is_empty(),
                            egui::Button::new("Close Tab"),
                        )
                        .clicked()
                    {
                        close_active = true;
                        ui.close_menu();
                    }
                });
                if ui
                    .add_enabled(
                        self.pending_scene.is_none(),
                        egui::Button::new("+ Open Scene"),
                    )
                    .clicked()
                {
                    self.dialog(super::commands::Operation::OpenTab);
                }
                if self.pending_scene.is_some() {
                    ui.spinner();
                }
            });
        });
        if let Some(index) = switch {
            self.activate_scene_tab(index);
            *changed = true;
        } else if close_active {
            let index = self.inactive_scenes.len() - 1;
            self.activate_scene_tab(index);
            self.inactive_scenes.remove(index);
            *changed = true;
        } else if let Some(index) = close {
            self.inactive_scenes.remove(index);
        }
    }

    pub(super) fn hierarchy_panel(
        &mut self,
        ui: &mut egui::Ui,
        changed: &mut bool,
        world: &hecs::World,
    ) {
        if self.workspace.playing {
            ui.horizontal(|ui| {
                if ui
                    .selectable_value(&mut self.workspace.live_hierarchy, false, "Scene Objects")
                    .clicked()
                {
                    self.runtime_selected = None;
                }
                ui.selectable_value(&mut self.workspace.live_hierarchy, true, "Runtime Objects");
            });
            if self.workspace.live_hierarchy {
                self.runtime_hierarchy(ui, world);
                return;
            }
        }
        ui.horizontal(|ui| {
            if ui
                .add_enabled(!self.workspace.playing, egui::Button::new("+ Create"))
                .clicked()
            {
                *changed |= self.add_rectangle();
            }
            ui.add(
                egui::TextEdit::singleline(&mut self.workspace.search)
                    .hint_text("Search")
                    .desired_width(ui.available_width()),
            );
        });
        ui.separator();
        self.scene_tabs(ui, changed);
        let mut save_prefab = None;
        let mut picked = None;
        let mut visible = Vec::new();
        egui::ScrollArea::vertical()
            .id_salt("hierarchy_objects")
            .show(ui, |ui| {
                let filter = self.workspace.search.to_lowercase();
                let scene = &self.document.scene;
                let mut children = vec![Vec::new(); scene.objects.len() + 1];
                let root = scene.objects.len();
                for (i, o) in scene.objects.iter().enumerate() {
                    children[o.parent.unwrap_or(root)].push(i);
                }
                let mut pending: Vec<_> = children[root].iter().rev().map(|&i| (i, 0)).collect();
                while let Some((index, depth)) = pending.pop() {
                    pending.extend(children[index].iter().rev().map(|&i| (i, depth + 1)));
                    let object = &scene.objects[index];
                    if !object.name.to_lowercase().contains(&filter) {
                        continue;
                    }
                    visible.push(index);
                    let response = ui.selectable_label(
                        self.is_selected(index) && self.workspace.selected_asset.is_none(),
                        format!(
                            "{}{} {}",
                            "  ".repeat(depth + 1),
                            if object.active { "◇" } else { "×" },
                            object.name
                        ),
                    );
                    response.context_menu(|ui| {
                        if ui
                            .add_enabled(
                                !self.workspace.playing,
                                egui::Button::new("Save as Prefab..."),
                            )
                            .clicked()
                        {
                            save_prefab = Some(index);
                            ui.close_menu();
                        }
                    });
                    if response.clicked() {
                        picked = Some((index, ui.input(|input| input.modifiers)));
                    }
                    if response.double_clicked() {
                        picked = Some((index, egui::Modifiers::NONE));
                        self.workspace.camera.target = object.transform.position.truncate();
                    }
                }
            });
        if let Some((index, modifiers)) = picked {
            let range = self.selected.and_then(|anchor| {
                let start = visible.iter().position(|&row| row == anchor)?;
                let end = visible.iter().position(|&row| row == index)?;
                Some(&visible[start.min(end)..=start.max(end)])
            });
            if let Some(range) = range.filter(|_| modifiers.shift) {
                if modifiers.command {
                    self.secondary_selection.extend(self.selected);
                } else {
                    self.secondary_selection.clear();
                }
                self.secondary_selection.extend(range.iter().copied());
                self.secondary_selection.remove(&index);
                self.selected = Some(index);
                self.runtime_selected = None;
                self.workspace.selected_asset = None;
            } else {
                self.select_object(index, modifiers.command);
            }
        }
        if let Some(index) = save_prefab {
            self.select_object(index, false);
            self.dialog(super::commands::Operation::CreatePrefab);
        }
    }

    fn runtime_hierarchy(&mut self, ui: &mut egui::Ui, world: &hecs::World) {
        use crate::components::SceneParent;
        ui.add(
            egui::TextEdit::singleline(&mut self.workspace.search)
                .hint_text("Search runtime entities"),
        );
        let show_unnamed = ui.id().with("unnamed_entities");
        let mut unnamed = ui
            .data_mut(|data| data.get_temp::<bool>(show_unnamed))
            .unwrap_or_default();
        ui.checkbox(&mut unnamed, "Show unnamed objects");
        ui.data_mut(|data| data.insert_temp(show_unnamed, unnamed));
        let mut names = std::collections::BTreeMap::new();
        let mut children = std::collections::BTreeMap::<_, Vec<_>>::new();
        for entity in world.iter() {
            let name = entity.get::<&String>();
            if name.is_none() && !unnamed {
                continue;
            }
            names.insert(
                entity.entity(),
                name.map_or_else(
                    || format!("Entity {}", entity.entity().to_bits()),
                    |name| name.to_string(),
                ),
            );
        }
        for &entity in names.keys() {
            let parent = world
                .get::<&SceneParent>(entity)
                .ok()
                .map(|parent| parent.0)
                .filter(|parent| names.contains_key(parent));
            children.entry(parent).or_default().push(entity);
        }
        let filter = self.workspace.search.to_lowercase();
        let mut selected = None;
        egui::ScrollArea::vertical().show(ui, |ui| {
            let mut pending: Vec<_> = children
                .get(&None)
                .into_iter()
                .flatten()
                .rev()
                .map(|&entity| (entity, 0_usize))
                .collect();
            let mut visited = std::collections::HashSet::new();
            while let Some((entity, depth)) = pending.pop() {
                if !visited.insert(entity) {
                    continue;
                }
                pending.extend(
                    children
                        .get(&Some(entity))
                        .into_iter()
                        .flatten()
                        .rev()
                        .map(|&entity| (entity, depth + 1)),
                );
                let name = &names[&entity];
                if !name.to_lowercase().contains(&filter) {
                    continue;
                }
                if ui
                    .selectable_label(
                        self.runtime_selected == Some(entity),
                        format!("{}{}", "  ".repeat(depth.min(32)), name),
                    )
                    .clicked()
                {
                    selected = Some(entity);
                }
            }
        });
        if let Some(entity) = selected {
            self.runtime_selected = Some(entity);
            self.workspace.selected_asset = None;
            self.show_panel(Panel::Inspector);
        }
    }
}
