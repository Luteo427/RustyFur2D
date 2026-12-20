mod direction_editor;
use super::*;
use crate::{
    assets::relative_asset_path,
    input::GamepadControl,
    project_data::{
        self, AddressablesGroups, GameLanguage, InputActions, InputMaps, LocalizationTables,
        ProjectAsset,
    },
    KeyCode,
};

pub(super) const PACKAGE_MARKER: &str = ".rustyfur-package";

#[derive(Default)]
pub(super) struct ProjectTools {
    root: Option<PathBuf>,
    pub(super) binding_visible: bool,
    bindings: InputMaps,
    input_map_name: String,
    binding_target: Option<String>,
    action: String,
    localization: LocalizationTables,
    language: GameLanguage,
    locale: String,
    translation_key: String,
    addressables: AddressablesGroups,
    address_load: Option<project_data::AssetGroupLoad>,
    loaded_addresses: Option<project_data::LoadedAssetGroup>,
    group: String,
    address: String,
    pub(super) packages: Option<Vec<PathBuf>>,
    pub(super) registry: super::package_registry::RegistryEditor,
}

fn load<T: ProjectAsset>(root: &Path, errors: &mut Vec<String>) -> T {
    project_data::load(root).unwrap_or_else(|error| {
        errors.push(format!("{error:#}"));
        T::default()
    })
}

impl Editor {
    fn ensure_project_tools(&mut self) {
        let root = self.project_asset_root();
        if self.workspace.project_tools.root.as_deref() == Some(root) {
            return;
        }
        let mut errors = Vec::new();
        self.workspace.project_tools = ProjectTools {
            root: Some(root.to_owned()),
            bindings: InputMaps::load(root).unwrap_or_else(|error| {
                errors.push(format!("{error:#}"));
                InputMaps::default()
            }),
            localization: load(root, &mut errors),
            language: load(root, &mut errors),
            addressables: load(root, &mut errors),
            ..Default::default()
        };
        self.workspace.project_tools.bindings.capture_binding_order();
        for error in errors {
            self.workspace.log(true, error);
        }
    }

    pub fn input_actions(&mut self) -> &InputActions {
        self.input_maps().active_actions()
    }

    pub fn input_maps(&mut self) -> &InputMaps {
        self.ensure_project_tools();
        &self.workspace.project_tools.bindings
    }

    pub fn capture_binding(&mut self, key: KeyCode) -> bool {
        if self.workspace.shortcut_capture.is_some() {
            if key == KeyCode::Escape {
                self.workspace.shortcut_capture = None;
                return true;
            }
            return false;
        }
        let tools = &mut self.workspace.project_tools;
        if !tools.binding_visible {
            tools.binding_target = None;
            return false;
        }
        let Some(action) = tools.binding_target.take() else {
            return false;
        };
        if key != KeyCode::Escape {
            if let Some(keys) = tools
                .bindings
                .maps
                .get_mut(&tools.bindings.active)
                .and_then(|map| map.0.get_mut(&action))
            {
                if !keys.contains(&key) {
                    keys.push(key);
                    tools.bindings.capture_binding_order();
                }
            }
        }
        true
    }

    pub(super) fn input_actions_panel(&mut self, ui: &mut egui::Ui) {
        self.ensure_project_tools();
        let tools = &mut self.workspace.project_tools;
        tools.binding_visible = true;
        let previous_map = tools.bindings.active.clone();
        ui.horizontal_wrapped(|ui| {
            egui::ComboBox::from_label("Active input map")
                .selected_text(&tools.bindings.active)
                .show_ui(ui, |ui| {
                    for name in tools.bindings.maps.keys() {
                        ui.selectable_value(&mut tools.bindings.active, name.clone(), name);
                    }
                });
            ui.add(egui::TextEdit::singleline(&mut tools.input_map_name).hint_text("New map name"));
            let name = tools.input_map_name.trim();
            if ui
                .add_enabled(
                    !name.is_empty() && !tools.bindings.maps.contains_key(name),
                    egui::Button::new("Add Map"),
                )
                .clicked()
            {
                tools
                    .bindings
                    .maps
                    .insert(name.to_owned(), InputActions(Default::default()));
                tools.bindings.capture_binding_order();
                tools.bindings.active = name.to_owned();
                tools.input_map_name.clear();
            }
        });
        if tools.bindings.active != previous_map {
            tools.binding_target = None;
        }
        ui.horizontal_wrapped(|ui| {
            let action = tools.action.trim();
            if ui
                .add_enabled(!action.is_empty(), egui::Button::new("Add Action"))
                .clicked()
            {
                let map = tools.bindings.active.clone();
                if tools.bindings.add_map_action(&map, action).is_ok() { tools.action.clear(); }
            }
            ui.text_edit_singleline(&mut tools.action)
                .on_hover_text("Action name");
        });
        if let Some(action) = &tools.binding_target {
            ui.label(format!("Press a key for {action}, or Escape to cancel"));
        }
        let (save, reload) = file_buttons(ui);
        if save {
            self.report(
                project_data::save(
                    self.project_asset_root(),
                    &self.workspace.project_tools.bindings,
                ),
                "Saved input actions",
            );
        }
        if reload {
            let result = InputMaps::load(self.project_asset_root()).map(|mut asset| {
                asset.capture_binding_order();
                self.workspace.project_tools.bindings = asset;
                self.workspace.project_tools.binding_target = None;
            });
            self.report(result, "Reloaded input actions");
        }
        egui::ScrollArea::vertical().show(ui, |ui| {
            let tools = &mut self.workspace.project_tools;
            let action_ids: std::collections::BTreeMap<_,_> = tools.bindings.maps.get(&tools.bindings.active)
                .into_iter().flat_map(|map| map.0.keys())
                .filter_map(|name| Some((name.clone(), tools.bindings.action_id(&tools.bindings.active,name)?))).collect();
            let Some(bindings) = tools.bindings.maps.get_mut(&tools.bindings.active) else {
                return;
            };
            let gamepad = tools
                .bindings
                .gamepads
                .entry(tools.bindings.active.clone())
                .or_default();
            let mut changed = false;
            bindings.0.retain(|name, keys| {
                ui.push_id(name, |ui| {
                    let remove = ui
                        .horizontal_wrapped(|ui| {
                            ui.strong(name);
                            if ui.small_button("Add Keyboard Binding").clicked() {
                                tools.binding_target = Some(name.clone());
                            }
                            ui.menu_button("Add Gamepad Binding", |ui| {
                                egui::ScrollArea::vertical()
                                    .max_height(260.0)
                                    .show(ui, |ui| {
                                        for control in GamepadControl::ALL {
                                            let bindings = gamepad.entry(name.clone()).or_default();
                                            if ui
                                                .add_enabled(
                                                    !bindings.contains(&control),
                                                    egui::Button::new(format!("{control:?}")),
                                                )
                                                .clicked()
                                            {
                                                bindings.push(control);
                                                changed = true;
                                                ui.close_menu();
                                            }
                                        }
                                    });
                            });
                            let remove = ui.small_button("Remove Action").clicked();
                            if remove && tools.binding_target.as_ref() == Some(name) {
                                tools.binding_target = None;
                            }
                            remove
                        })
                        .inner;
                    if !remove {
                        if let Some(&id) = action_ids.get(name) {
                            direction_editor::edit(ui, id, &tools.bindings.binding_layout, &mut tools.bindings.direction_composites);
                            ui.collapsing("Interaction", |ui| {
                                use crate::project_data::{ActionBehavior2D,ActionKind2D};
                                let settings=&mut tools.bindings.action_behaviors;
                                let behavior=settings.iter().find(|entry| entry.action==id);
                                let mut kind=behavior.map_or(ActionKind2D::Value,|entry|entry.kind);
                                let mut initial=behavior.is_some_and(|entry|entry.initial_state_check);
                                egui::ComboBox::from_label("Action type").selected_text(format!("{kind:?}")).show_ui(ui,|ui|{
                                    for option in [ActionKind2D::Value,ActionKind2D::Button,ActionKind2D::PassThrough] {
                                        ui.selectable_value(&mut kind,option,format!("{option:?}"));
                                    }
                                });
                                if kind!=ActionKind2D::Value {ui.checkbox(&mut initial,"Check held controls when enabled");}
                                if kind==ActionKind2D::Value {settings.retain(|entry|entry.action!=id);}
                                else if let Some(entry)=settings.iter_mut().find(|entry|entry.action==id) {entry.kind=kind;entry.initial_state_check=initial;}
                                else {settings.push(ActionBehavior2D{action:id,kind,initial_state_check:initial});}
                                let multi_taps = &mut tools.bindings.multi_taps;
                                let mut enabled = multi_taps.iter().any(|tap| tap.action == id);
                                if ui.checkbox(&mut enabled, "Multi-tap").changed() {
                                    if enabled { multi_taps.push(crate::project_data::MultiTap2D::new(id)); }
                                    else { multi_taps.retain(|tap| tap.action != id); }
                                }
                                if let Some(tap) = multi_taps.iter_mut().find(|tap|tap.action==id) {
                                    ui.add(egui::DragValue::new(&mut tap.tap_count).range(1..=u32::MAX).prefix("Tap count "));
                                    ui.add(egui::DragValue::new(&mut tap.tap_time).range(0.001..=f64::MAX).speed(0.01).prefix("Maximum press (s) "));
                                    ui.add(egui::DragValue::new(&mut tap.tap_delay).range(0.001..=f64::MAX).speed(0.01).prefix("Maximum gap (s) "));
                                    ui.add(egui::DragValue::new(&mut tap.press_point).range(0.001..=f32::MAX).speed(0.01).prefix("Press threshold "));
                                    ui.add(egui::DragValue::new(&mut tap.release_ratio).range(0.001..=1.).speed(0.01).prefix("Release threshold ratio "));
                                }
                            });
                        }
                        let old_key_count=keys.len();
                        keys.retain(|key| !ui.small_button(format!("{key:?} ×")).clicked());
                        changed |= old_key_count != keys.len();
                        if let Some(controls) = gamepad.get_mut(name) {
                            let old_pad_count=controls.len();
                            controls.retain(|control| {
                                !ui.small_button(format!("Gamepad {control:?} ×")).clicked()
                            });
                            changed |= old_pad_count != controls.len();
                        }
                    } else {
                        changed = true;
                        gamepad.remove(name);
                        if let Some(id) = action_ids.get(name) {
                            tools.bindings.direction_composites.retain(|group|group.action != *id);
                            tools.bindings.multi_taps.retain(|tap| tap.action != *id);
                            tools.bindings.action_behaviors.retain(|entry|entry.action!=*id);
                            tools.bindings.action_order.retain(|item| item != id);
                        }
                    }
                    !remove
                })
                .inner
            });
            gamepad.retain(|_, bindings| !bindings.is_empty());
            tools
                .bindings
                .gamepads
                .retain(|_, actions| !actions.is_empty());
            if changed {tools.bindings.capture_binding_order();}
        });
    }

    pub(super) fn localization_panel(&mut self, ui: &mut egui::Ui) {
        self.ensure_project_tools();
        let tools = &mut self.workspace.project_tools;
        let save_language = ui
            .horizontal_wrapped(|ui| {
                ui.label("Game language");
                ui.text_edit_singleline(&mut tools.language.locale);
                ui.label("Fallback");
                ui.text_edit_singleline(&mut tools.language.fallback);
                ui.button("Save Game Language").clicked()
            })
            .inner;
        ui.horizontal_wrapped(|ui| {
            ui.add(egui::TextEdit::singleline(&mut tools.locale).hint_text("Locale, e.g. ru"));
            let locale = tools.locale.trim();
            if ui
                .add_enabled(!locale.is_empty(), egui::Button::new("Open Locale"))
                .clicked()
            {
                let name = locale.to_owned();
                tools.localization.0.entry(name.clone()).or_default();
                tools.locale = name;
            }
        });
        egui::ComboBox::from_label("Locales")
            .selected_text(&tools.locale)
            .show_ui(ui, |ui| {
                for locale in tools.localization.0.keys() {
                    ui.selectable_value(&mut tools.locale, locale.clone(), locale);
                }
            });
        let (save, reload) = file_buttons(ui);
        if save_language {
            let result = project_data::save(
                self.project_asset_root(),
                &self.workspace.project_tools.language,
            );
            self.workspace.reload_sprite_images |= result.is_ok();
            self.report(result, "Saved game language");
        }
        if save {
            let result = project_data::save(
                self.project_asset_root(),
                &self.workspace.project_tools.localization,
            );
            self.workspace.reload_sprite_images |= result.is_ok();
            self.report(result, "Saved localization tables");
        }
        if reload {
            let result = (|| -> Result<()> {
                let root = self.project_asset_root();
                let tables = LocalizationTables::load(root)?;
                let language = GameLanguage::load(root)?;
                self.workspace.project_tools.localization = tables;
                self.workspace.project_tools.language = language;
                self.workspace.reload_sprite_images = true;
                Ok(())
            })();
            self.report(result, "Reloaded localization tables");
        }
        let tools = &mut self.workspace.project_tools;
        if let Some(entries) = tools.localization.0.get_mut(&tools.locale) {
            ui.horizontal_wrapped(|ui| {
                ui.add(
                    egui::TextEdit::singleline(&mut tools.translation_key)
                        .hint_text("Translation key"),
                );
                let key = tools.translation_key.trim();
                if ui
                    .add_enabled(!key.is_empty(), egui::Button::new("Add Entry"))
                    .clicked()
                {
                    entries.entry(key.to_owned()).or_default();
                    tools.translation_key.clear();
                }
            });
            egui::ScrollArea::vertical().show(ui, |ui| {
                entries.retain(|key, translation| {
                    ui.push_id(key, |ui| {
                        ui.horizontal_wrapped(|ui| {
                            ui.monospace(key);
                            ui.text_edit_multiline(translation);
                            !ui.small_button("Remove").clicked()
                        })
                        .inner
                    })
                    .inner
                });
            });
            if entries.is_empty() && ui.button("Remove Empty Locale").clicked() {
                tools.localization.0.remove(&tools.locale);
                tools.locale.clear();
            }
        }
    }

    pub(super) fn addressables_panel(&mut self, ui: &mut egui::Ui) {
        self.ensure_project_tools();
        if self
            .workspace
            .project_tools
            .address_load
            .as_ref()
            .is_some_and(project_data::AssetGroupLoad::is_finished)
        {
            let worker = self
                .workspace
                .project_tools
                .address_load
                .take()
                .expect("Completed load");
            match worker.finish() {
                Ok(group) => self.workspace.project_tools.loaded_addresses = Some(group),
                Err(error) => self.report(Err(error), ""),
            }
        }
        let selected = self
            .workspace
            .selected_asset
            .as_ref()
            .filter(|asset| !asset.directory)
            .and_then(|asset| relative_asset_path(self.project_asset_root(), &asset.path).ok());
        let tools = &mut self.workspace.project_tools;
        ui.horizontal_wrapped(|ui| {
            ui.add(egui::TextEdit::singleline(&mut tools.group).hint_text("Group name"));
            let group = tools.group.trim();
            if ui
                .add_enabled(!group.is_empty(), egui::Button::new("Open Group"))
                .clicked()
            {
                let name = group.to_owned();
                tools.addressables.0.entry(name.clone()).or_default();
                tools.group = name;
            }
        });
        egui::ComboBox::from_label("Groups")
            .selected_text(&tools.group)
            .show_ui(ui, |ui| {
                for group in tools.addressables.0.keys() {
                    ui.selectable_value(&mut tools.group, group.clone(), group);
                }
            });
        let (save, reload) = file_buttons(ui);
        if save {
            let asset = &self.workspace.project_tools.addressables;
            let root = self.project_asset_root();
            let result = asset
                .0
                .iter()
                .try_for_each(|(group, entries)| {
                    entries
                        .keys()
                        .try_for_each(|key| asset.path(root, group, key).map(|_| ()))
                })
                .and_then(|()| project_data::save(root, asset));
            self.report(result, "Saved addressable groups");
        }
        if reload {
            let result = AddressablesGroups::load(self.project_asset_root()).map(|asset| {
                self.workspace.project_tools.addressables = asset;
                self.workspace.project_tools.address_load = None;
                self.workspace.project_tools.loaded_addresses = None;
            });
            self.report(result, "Reloaded addressable groups");
        }
        let root = self.project_asset_root().to_owned();
        let tools = &mut self.workspace.project_tools;
        let mut load_error = None;
        ui.horizontal_wrapped(|ui| {
            if tools.address_load.is_some() {
                ui.spinner();
                if ui.button("Cancel Load").clicked() {
                    tools.address_load = None;
                }
            } else if ui
                .add_enabled(
                    tools.addressables.0.contains_key(&tools.group),
                    egui::Button::new("Load Group in Background"),
                )
                .clicked()
            {
                match tools.addressables.load_group_async(&root, &tools.group) {
                    Ok(load) => tools.address_load = Some(load),
                    Err(error) => load_error = Some(error),
                }
            }
            if let Some(loaded) = &tools.loaded_addresses {
                let bytes: usize = loaded.assets.values().map(|asset| asset.len()).sum();
                ui.label(format!(
                    "{} · {} assets · {bytes} bytes",
                    loaded.name,
                    loaded.assets.len()
                ));
                if ui.button("Unload Group").clicked() {
                    tools.loaded_addresses = None;
                }
            }
        });
        if let Some(entries) = tools.addressables.0.get_mut(&tools.group) {
            ui.horizontal_wrapped(|ui| {
                ui.add(egui::TextEdit::singleline(&mut tools.address).hint_text("Address"));
                if ui
                    .add_enabled(
                        selected.is_some() && !tools.address.trim().is_empty(),
                        egui::Button::new("Use Selected Asset"),
                    )
                    .clicked()
                {
                    if let Some(path) = selected {
                        entries.insert(tools.address.trim().to_owned(), path);
                        tools.address.clear();
                    }
                }
            });
            egui::ScrollArea::vertical().show(ui, |ui| {
                entries.retain(|address, path| {
                    ui.push_id(address, |ui| {
                        ui.horizontal_wrapped(|ui| {
                            ui.monospace(address);
                            ui.text_edit_singleline(path);
                            !ui.small_button("Remove").clicked()
                        })
                        .inner
                    })
                    .inner
                });
            });
            if entries.is_empty() && ui.button("Remove Empty Group").clicked() {
                tools.addressables.0.remove(&tools.group);
                tools.group.clear();
            }
        }
        if let Some(error) = load_error {
            self.report(Err(error), "");
        }
    }

    pub(super) fn package_manager_panel(&mut self, ui: &mut egui::Ui) {
        use super::commands::{self, Operation};
        self.ensure_project_tools();
        self.online_packages(ui);
        ui.horizontal_wrapped(|ui| {
            if ui.button("Import TAR…").clicked() {
                self.dialog(Operation::ImportPackage);
            }
            if ui.button("Export Project Package…").clicked() {
                self.dialog(Operation::ExportPackage);
            }
            if ui.button("Refresh").clicked() {
                self.workspace.project_tools.packages = None;
            }
        });
        if self.workspace.project_tools.packages.is_none() {
            let result = commands::files(self.project_asset_root()).map(|files| {
                files
                    .into_iter()
                    .filter(|path| path.file_name().is_some_and(|name| name == PACKAGE_MARKER))
                    .filter_map(|file| file.parent().map(Path::to_owned))
                    .collect()
            });
            match result {
                Ok(packages) => self.workspace.project_tools.packages = Some(packages),
                Err(error) => {
                    self.report(Err(error), "");
                    self.workspace.project_tools.packages = Some(Vec::new());
                }
            }
        }
        let mut open = None;
        if let Some(packages) = &self.workspace.project_tools.packages {
            if packages.is_empty() {
                ui.label("No tracked TAR packages installed.");
            }
            egui::ScrollArea::vertical().show(ui, |ui| {
                for directory in packages {
                    let name = directory
                        .strip_prefix(self.project_asset_root())
                        .unwrap_or(directory);
                    if ui.button(name.display().to_string()).clicked() {
                        open = Some(directory.clone());
                    }
                }
            });
        }
        if let Some(directory) = open {
            self.report(
                commands::shell_open(directory.as_os_str()),
                "Opened package folder",
            );
        }
    }
}

fn file_buttons(ui: &mut egui::Ui) -> (bool, bool) {
    ui.horizontal_wrapped(|ui| (ui.button("Save").clicked(), ui.button("Reload").clicked()))
        .inner
}
