use super::*;
use crate::project_data::{self, BuildProfile, BuildProfiles};
use anyhow::{ensure, Context};

#[derive(Default)]
pub(super) struct ProfilesEditor {
    root: PathBuf,
    profiles: BuildProfiles,
    new_name: String,
    asset_filter: String,
}

impl Editor {
    pub(super) fn build_profiles_panel(&mut self, ui: &mut egui::Ui) -> bool {
        let root = self.project_asset_root().to_owned();
        if self.workspace.commands.profiles.root != root {
            match project_data::load(&root) {
                Ok(profiles) => {
                    self.workspace.commands.profiles = ProfilesEditor {
                        root: root.clone(),
                        profiles,
                        ..Default::default()
                    }
                }
                Err(error) => {
                    self.report(Err(error), "");
                    return false;
                }
            }
        }
        let state = &mut self.workspace.commands.profiles;
        let mut result = None;
        egui::CollapsingHeader::new("Profile and Player settings")
            .default_open(true)
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    egui::ComboBox::from_label("Profile")
                        .selected_text(&state.profiles.active)
                        .show_ui(ui, |ui| {
                            for name in state.profiles.profiles.keys() {
                                ui.selectable_value(&mut state.profiles.active, name.clone(), name);
                            }
                        });
                    ui.add(
                        egui::TextEdit::singleline(&mut state.new_name).hint_text("New profile"),
                    );
                    let name = state.new_name.trim();
                    if ui
                        .add_enabled(
                            !name.is_empty() && !state.profiles.profiles.contains_key(name),
                            egui::Button::new("Add Profile"),
                        )
                        .clicked()
                    {
                        let base = state.profiles.profiles[&state.profiles.active].clone();
                        state.profiles.profiles.insert(name.to_owned(), base);
                        state.profiles.active = name.to_owned();
                        state.new_name.clear();
                    }
                });
                if let Some(profile) = state.profiles.profiles.get_mut(&state.profiles.active) {
                    ui.add(
                        egui::TextEdit::singleline(&mut profile.target)
                            .hint_text("Rust target triple, blank for current platform"),
                    );
                    ui.checkbox(&mut profile.release, "Release build");
                    ui.add(
                        egui::TextEdit::singleline(&mut profile.player.title)
                            .hint_text("Window title"),
                    );
                    ui.horizontal(|ui| {
                        ui.add(
                            egui::DragValue::new(&mut profile.player.width)
                                .range(320..=7680)
                                .prefix("Width "),
                        );
                        ui.add(
                            egui::DragValue::new(&mut profile.player.height)
                                .range(240..=4320)
                                .prefix("Height "),
                        );
                        ui.checkbox(&mut profile.player.resizable, "Resizable");
                        ui.checkbox(&mut profile.player.fullscreen, "Fullscreen");
                    });
                    let mut select = !profile.assets.is_empty();
                    if ui
                        .checkbox(&mut select, "Choose assets to include")
                        .changed()
                    {
                        if select {
                            profile.assets = vec!["atlas.png".into()];
                        } else {
                            profile.assets.clear();
                        }
                    }
                    if select {
                        ui.add(
                            egui::TextEdit::singleline(&mut state.asset_filter)
                                .hint_text("Filter Assets"),
                        );
                        let filter = state.asset_filter.to_lowercase();
                        egui::ScrollArea::vertical()
                            .max_height(160.0)
                            .show(ui, |ui| {
                                for entry in self
                                    .workspace
                                    .tree
                                    .values()
                                    .flatten()
                                    .filter(|entry| !entry.directory)
                                {
                                    let Ok(path) = entry.path.strip_prefix(&root) else {
                                        continue;
                                    };
                                    let path = path.to_string_lossy().replace('\\', "/");
                                    if path == "atlas.png" || !path.to_lowercase().contains(&filter)
                                    {
                                        continue;
                                    }
                                    let mut included = profile.assets.contains(&path);
                                    if ui.checkbox(&mut included, &path).changed() {
                                        if included {
                                            profile.assets.push(path);
                                        } else {
                                            profile.assets.retain(|value| value != &path);
                                        }
                                    }
                                }
                            });
                    }
                    if ui.button("Save Profiles").clicked() {
                        result = Some(project_data::save(&root, &state.profiles));
                    }
                }
            });
        if let Some(result) = result {
            self.report(result, "Build profiles saved");
        }
        true
    }

    pub(super) fn active_build_profile(&self) -> Result<BuildProfile> {
        let root = self.project_asset_root();
        let state = &self.workspace.commands.profiles;
        let profiles = if state.root == root {
            state.profiles.clone()
        } else {
            project_data::load(root)?
        };
        use crate::project_data::ProjectAsset;
        profiles.validate()?;
        profiles
            .profiles
            .get(&profiles.active)
            .cloned()
            .context("Choose a build profile")
    }
}

pub(super) fn executable(profile: &BuildProfile, run: bool) -> Result<(PathBuf, &'static str)> {
    if profile.target.is_empty() && !profile.release {
        return Ok((std::env::current_exe()?, std::env::consts::EXE_SUFFIX));
    }
    let workspace = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .context("Cargo workspace unavailable")?;
    let cargo = std::env::var_os("CARGO").unwrap_or_else(|| "cargo".into());
    let target_dir = workspace.join("target");
    let mut command = std::process::Command::new(cargo);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        command.creation_flags(0x0800_0000);
    }
    command
        .current_dir(&workspace)
        .args([
            "build",
            "--package",
            "sandbox",
            "--bin",
            "sandbox",
            "--target-dir",
        ])
        .arg(&target_dir);
    if run && !profile.target.is_empty() {
        let rustc = std::env::var_os("RUSTYFUR_RUSTC").unwrap_or_else(|| "rustc".into());
        let output = std::process::Command::new(rustc).arg("-vV").output()?;
        ensure!(
            String::from_utf8_lossy(&output.stdout)
                .lines()
                .any(|line| line.strip_prefix("host: ") == Some(&profile.target)),
            "Build And Run requires the local target. Use Build for another target."
        );
    }
    let directory = if profile.target.is_empty() {
        target_dir
    } else {
        command.args(["--target", &profile.target]);
        target_dir.join(&profile.target)
    };
    if profile.release {
        command.arg("--release");
    }
    let output = command.output()?;
    ensure!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr).trim()
    );
    let suffix = if profile.target.is_empty() {
        std::env::consts::EXE_SUFFIX
    } else if profile.target.contains("windows") {
        ".exe"
    } else {
        ""
    };
    let binary = directory
        .join(if profile.release { "release" } else { "debug" })
        .join(format!("sandbox{suffix}"));
    ensure!(
        binary.is_file(),
        "Player binary was not produced for this target"
    );
    Ok((binary, suffix))
}

pub(super) fn includes(profile: &BuildProfile, path: &Path) -> bool {
    if profile.assets.is_empty() {
        return true;
    }
    let path = path.to_string_lossy().replace('\\', "/");
    let runtime_settings = matches!(
        path.as_str(),
        "atlas.png"
            | "input_maps.rfinput"
            | "input_actions.rfinput"
            | "localization.rflocale"
            | "language.rflang"
            | "addressables.rfaddress"
            | "timeline.rftime"
            | "game_ui.rfui"
            | "audio_mixer.rfmix"
            | "sorting_layers.rflayers"
            | "physics_layers.rflayers"
            | "physics_defaults.rfsettings"
            | "tags.rfsettings"
    );
    runtime_settings
        || profile.assets.contains(&path)
        || profile
            .assets
            .iter()
            .any(|asset| path == format!("{asset}.rfmeta"))
}
