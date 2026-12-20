use super::audio_editor::AudioClipDrag;
use super::prefabs::{is_prefab, PrefabDrag, PrefabPreview};
use super::sprite_assets::{is_png, SpriteImageDrag};
use super::*;
use crate::{audio::AudioClip2D, prefab::PrefabAsset};

enum ProjectAction {
    Select(AssetEntry),
    External(PathBuf),
    InstantiatePrefab(PathBuf),
    MoveSprite { source: PathBuf, folder: PathBuf },
}

impl Editor {
    pub(super) fn project_panel(&mut self, ui: &mut egui::Ui, changed: &mut bool) {
        let ctx = ui.ctx().clone();
        let root = self.workspace.commands.asset_root().to_owned();
        if self.workspace.asset_dir.is_none() {
            let result = self.workspace.refresh_assets(&root);
            if let Err(e) = result {
                self.report(Err(e), "");
            }
        }
        let mut navigate = None;
        ui.horizontal(|ui| {
            ui.menu_button("+", |ui| self.create_asset_menu(ui))
                .response
                .on_hover_text("Create asset");
            if ui.button("Assets").clicked() {
                self.workspace.selected_asset = None;
                self.workspace.thumbnail = None;
                navigate = Some(root.clone());
            }
            if ui.button("Refresh").clicked() {
                self.workspace.reload_sprite_images = true;
                navigate = self.workspace.asset_dir.clone();
            }
        });
        ui.add(
            egui::TextEdit::singleline(&mut self.workspace.asset_search)
                .id("project_search".into())
                .hint_text("Search assets")
                .desired_width(ui.available_width()),
        );
        let mut action = None;
        egui::ScrollArea::vertical().show(ui, |ui| {
            let filter = self.workspace.asset_search.to_lowercase();
            if filter.is_empty() {
                let header = egui::CollapsingHeader::new("Assets")
                    .id_salt(&root)
                    .default_open(true)
                    .open(self.workspace.reveal_asset.as_ref().map(|_| true))
                    .show(ui, |ui| {
                        asset_tree(ui, &self.workspace, &root, &mut action);
                    });
                accept_sprite_move(
                    &header.header_response,
                    self.workspace.playing,
                    &root,
                    &mut action,
                );
            } else {
                for entry in self
                    .workspace
                    .tree
                    .values()
                    .flatten()
                    .filter(|e| e.name.to_lowercase().contains(&filter))
                {
                    asset_file_row(ui, &self.workspace, entry, &mut action);
                }
            }
        });
        self.workspace.reveal_asset = None;
        if let Some(action) = action {
            let result = match action {
                ProjectAction::External(path) => open_rust_source(&path).map(|()| false),
                ProjectAction::Select(entry) => self.open_project_asset(&ctx, entry),
                ProjectAction::InstantiatePrefab(path) => self.instantiate_prefab(&path),
                ProjectAction::MoveSprite { source, folder } => {
                    self.move_sprite_to_folder(&source, &folder)
                }
            };
            match result {
                Ok(rebuild) => *changed |= rebuild,
                Err(error) => self.report(Err(error), ""),
            }
        }
        if let Some(directory) = navigate {
            let result = self.workspace.refresh_assets(&directory);
            if let Err(e) = result {
                self.report(Err(e), "");
            }
        }
    }
    pub(super) fn open_project_asset(
        &mut self,
        ctx: &egui::Context,
        entry: AssetEntry,
    ) -> Result<bool> {
        self.workspace.asset_dir = if entry.directory {
            Some(entry.path.clone())
        } else {
            entry.path.parent().map(Path::to_owned)
        };
        self.select_only(None);
        self.workspace.thumbnail = None;
        self.workspace.prefab_preview = None;
        self.workspace.material_editor = None;
        self.workspace.physics_material_editor = None;
        let path = entry.path.clone();
        let directory = entry.directory;
        self.workspace.selected_asset = Some(entry);
        if directory {
            if !self.workspace.asset_search.is_empty() {
                self.workspace.asset_search.clear();
                self.workspace.reveal_asset = Some(path);
            }
            return Ok(false);
        }
        if path
            == self
                .project_asset_root()
                .join(crate::audio::AudioMixer2D::FILE_NAME)
        {
            self.show_panel(Panel::AudioMixer);
            return Ok(false);
        }
        let extension = path
            .extension()
            .and_then(|e| e.to_str())
            .unwrap_or("")
            .to_ascii_lowercase();
        match extension.as_str() {
            "ron" => return self.open_project_scene(&path),
            "rfpalette" => self.open_tile_palette(&path)?,
            "prefab" => {
                self.show_panel(Panel::Inspector);
                let prefab = PrefabAsset::load(&path)?;
                self.workspace.prefab_preview = Some(PrefabPreview::new(&path, &prefab));
            }

            "rs" | "txt" | "md" | "json" | "toml" | "wgsl" | "csv" | "xml" | "yaml" | "yml" => {
                self.open_script(&path)?
            }
            "png" => {
                let image = image::open(&path)?.thumbnail(512, 512).to_rgba8();
                self.workspace.thumbnail = Some(ctx.load_texture(
                    "asset_preview",
                    egui::ColorImage::from_rgba_unmultiplied(
                        [image.width() as usize, image.height() as usize],
                        image.as_raw(),
                    ),
                    egui::TextureOptions::NEAREST,
                ));
                self.show_panel(Panel::Inspector);
            }
            "pdf" | "jpg" | "jpeg" | "gif" | "bmp" => {
                super::commands::shell_open(path.as_os_str())?
            }
            _ => self.show_panel(Panel::Inspector),
        }
        Ok(false)
    }
    pub(super) fn console_contents(&mut self, ui: &mut egui::Ui) {
        let mut open = None;
        ui.horizontal_wrapped(|ui| {
            if ui.button("Clear").clicked() {
                self.workspace.logs.clear();
            }
            ui.checkbox(&mut self.workspace.console_collapse, "Collapse");
            let mut totals = [0usize; 3];
            for entry in &self.workspace.logs {
                totals[console_level(entry.level)] += 1;
            }
            for (index, label) in ["Messages", "Warnings", "Errors"].into_iter().enumerate() {
                ui.toggle_value(
                    &mut self.workspace.console_levels[index],
                    format!("{label} {}", totals[index]),
                );
            }
            ui.add(
                egui::TextEdit::singleline(&mut self.workspace.console_search)
                    .hint_text("Filter messages"),
            );
        });
        egui::ScrollArea::vertical()
            .stick_to_bottom(true)
            .show(ui, |ui| {
                let filter = self.workspace.console_search.to_lowercase();
                let mut rows = Vec::new();
                let mut repeats = std::collections::HashMap::<_, usize>::new();
                for (index, entry) in self.workspace.logs.iter().enumerate() {
                    if !self.workspace.console_levels[console_level(entry.level)]
                        || !entry.message.to_lowercase().contains(&filter)
                    {
                        continue;
                    }
                    if self.workspace.console_collapse {
                        let key = (entry.level, &entry.message, &entry.source, &entry.trace);
                        let row = *repeats.entry(key).or_insert(rows.len());
                        if let Some((_, _, count)) = rows.get_mut(row) {
                            *count += 1;
                            continue;
                        }
                    }
                    rows.push((index, entry, 1usize));
                }
                for (index, entry, count) in rows {
                    let first_line = entry.message.lines().next().unwrap_or_default();
                    let summary = if count > 1 {
                        format!("×{count}  {first_line}")
                    } else {
                        first_line.to_owned()
                    };
                    let color = match entry.level {
                        log::Level::Error => Color32::LIGHT_RED,
                        log::Level::Warn => Color32::GOLD,
                        _ => Color32::LIGHT_GRAY,
                    };
                    if entry.source.is_some()
                        || entry.trace.is_some()
                        || entry.message.contains('\n')
                    {
                        egui::CollapsingHeader::new(egui::RichText::new(summary).color(color))
                            .id_salt(index)
                            .show(ui, |ui| {
                                if let Some((path, line)) = &entry.source {
                                    let project_path = self.project_asset_root().join(path);
                                    let existing = if path.is_file() {
                                        Some(path.clone())
                                    } else if project_path.is_file() {
                                        Some(project_path)
                                    } else {
                                        None
                                    };
                                    let label = format!("{}:{line}", path.display());
                                    if let Some(path) = existing {
                                        if ui.link(label).clicked() {
                                            open = Some((path, *line));
                                        }
                                    } else {
                                        ui.label(label);
                                    }
                                }
                                if entry.message.contains('\n') {
                                    ui.monospace(&entry.message);
                                }
                                if let Some(trace) = &entry.trace {
                                    ui.monospace(trace);
                                }
                            });
                    } else {
                        ui.colored_label(color, summary);
                    }
                }
            });
        if let Some((path, line)) = open {
            let result = self.open_script_at(&path, line);
            self.report(result, "Opened source location");
        }
    }
}

fn console_level(level: log::Level) -> usize {
    match level {
        log::Level::Error => 2,
        log::Level::Warn => 1,
        _ => 0,
    }
}

fn asset_tree(
    ui: &mut egui::Ui,
    workspace: &Workspace,
    folder: &Path,
    action: &mut Option<ProjectAction>,
) {
    if let Some(entries) = workspace.tree.get(folder) {
        for entry in entries {
            if entry.directory {
                let response = egui::CollapsingHeader::new(&entry.name)
                    .id_salt(&entry.path)
                    .open(
                        workspace
                            .reveal_asset
                            .as_ref()
                            .filter(|p| p.starts_with(&entry.path))
                            .map(|_| true),
                    )
                    .show(ui, |ui| asset_tree(ui, workspace, &entry.path, action));
                accept_sprite_move(
                    &response.header_response,
                    workspace.playing,
                    &entry.path,
                    action,
                );
                if response.header_response.clicked() {
                    *action = Some(ProjectAction::Select(entry.clone()));
                }
            } else {
                asset_file_row(ui, workspace, entry, action);
            }
        }
    }
}

fn accept_sprite_move(
    header: &egui::Response,
    playing: bool,
    folder: &Path,
    action: &mut Option<ProjectAction>,
) {
    if playing {
        return;
    }
    if let Some(drag) = header.dnd_release_payload::<SpriteImageDrag>() {
        *action = Some(ProjectAction::MoveSprite {
            source: drag.0.clone(),
            folder: folder.to_owned(),
        });
    }
}

fn asset_file_row(
    ui: &mut egui::Ui,
    workspace: &Workspace,
    entry: &AssetEntry,
    action: &mut Option<ProjectAction>,
) {
    let selected = workspace
        .selected_asset
        .as_ref()
        .is_some_and(|a| a.path == entry.path);
    let prefab = !entry.directory && is_prefab(&entry.path);
    let png = !entry.directory && is_png(&entry.path);
    let audio = !entry.directory && AudioClip2D::is_audio_file(&entry.path);
    let row = if prefab || png || audio {
        let row = ui.add(
            egui::Button::new(&entry.name)
                .selected(selected)
                .frame(false)
                .sense(Sense::click_and_drag()),
        );
        if !workspace.playing {
            if prefab {
                row.dnd_set_drag_payload(PrefabDrag(entry.path.clone()));
            } else if png {
                row.dnd_set_drag_payload(SpriteImageDrag(entry.path.clone()));
            } else {
                row.dnd_set_drag_payload(AudioClipDrag(entry.path.clone()));
            }
        }
        row
    } else {
        ui.selectable_label(selected, &entry.name)
    };
    if row.clicked() {
        *action = Some(ProjectAction::Select(entry.clone()));
    }
    if prefab {
        row.context_menu(|ui| {
            if ui
                .add_enabled(
                    !workspace.playing,
                    egui::Button::new("Instantiate in Scene"),
                )
                .clicked()
            {
                *action = Some(ProjectAction::InstantiatePrefab(entry.path.clone()));
                ui.close_menu();
            }
        });
    } else if !entry.directory
        && crate::scripting::is_script_source(&entry.path)
    {
        row.context_menu(|ui| {
            let label = if cfg!(windows) {
                "Open in Visual Studio"
            } else {
                "Open in external editor"
            };
            if ui.button(label).clicked() {
                *action = Some(ProjectAction::External(entry.path.clone()));
                ui.close_menu();
            }
        });
    }
}

#[cfg(windows)]
fn open_rust_source(path: &Path) -> Result<()> {
    use anyhow::Context;
    use std::{env, os::windows::process::CommandExt, process::Command};
    let launcher = env::var_os("ProgramFiles(x86)")
        .map(PathBuf::from)
        .map(|base| base.join("Microsoft Visual Studio/Installer/vswhere.exe"));
    let installed = launcher.filter(|p| p.is_file()).and_then(|p| {
        let output = Command::new(p)
            .args([
                "-products",
                "*",
                "-sort",
                "-utf8",
                "-find",
                r"Common7\IDE\devenv.exe",
            ])
            .creation_flags(0x08000000)
            .output()
            .ok()?;
        String::from_utf8_lossy(&output.stdout)
            .lines()
            .map(str::trim)
            .map(PathBuf::from)
            .find(|p| p.is_file())
    });
    let exe = installed
        .or_else(|| {
            env::var_os("PATH").and_then(|paths| {
                env::split_paths(&paths)
                    .map(|p| p.join("devenv.exe"))
                    .find(|p| p.is_file())
            })
        })
        .context("Visual Studio IDE (devenv.exe) was not found")?;
    Command::new(exe)
        .arg("/Edit")
        .arg(std::path::absolute(path)?)
        .spawn()
        .context("Opening script in Visual Studio")?;
    Ok(())
}
#[cfg(not(windows))]
fn open_rust_source(path: &Path) -> Result<()> {
    super::commands::shell_open(path.as_os_str())
}
