use super::*;
use crate::project_data::{self, ProjectAsset};
use egui::{Key, KeyboardShortcut, Modifiers};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd, Serialize, Deserialize)]
pub(super) enum Action {
    NewScene,
    OpenScene,
    Save,
    SaveAs,
    Undo,
    Redo,
    Duplicate,
    Delete,
    Play,
    NewObject,
    Build,
    BuildRun,
    Refresh,
    Hand,
    Move,
    Rotate,
    Scale,
    Frame,
    Gizmos,
    Workspace,
}

impl Action {
    const ALL: [Self; 20] = [
        Self::NewScene,
        Self::OpenScene,
        Self::Save,
        Self::SaveAs,
        Self::Undo,
        Self::Redo,
        Self::Duplicate,
        Self::Delete,
        Self::Play,
        Self::NewObject,
        Self::Build,
        Self::BuildRun,
        Self::Refresh,
        Self::Hand,
        Self::Move,
        Self::Rotate,
        Self::Scale,
        Self::Frame,
        Self::Gizmos,
        Self::Workspace,
    ];

    fn default_binding(self) -> (&'static str, KeyboardShortcut) {
        let (label, modifiers, key) = match self {
            Self::NewScene => ("New Scene", Modifiers::CTRL, Key::N),
            Self::OpenScene => ("Open Scene", Modifiers::CTRL, Key::O),
            Self::Save => ("Save", Modifiers::CTRL, Key::S),
            Self::SaveAs => ("Save As…", Modifiers::CTRL | Modifiers::SHIFT, Key::S),
            Self::Undo => ("Undo", Modifiers::CTRL, Key::Z),
            Self::Redo => ("Redo", Modifiers::CTRL, Key::Y),
            Self::Duplicate => ("Duplicate", Modifiers::CTRL, Key::D),
            Self::Delete => ("Delete", Modifiers::NONE, Key::Delete),
            Self::Play => ("Play / Stop", Modifiers::CTRL, Key::P),
            Self::NewObject => ("Create Empty", Modifiers::CTRL | Modifiers::SHIFT, Key::N),
            Self::Build => ("Build Profiles", Modifiers::CTRL | Modifiers::SHIFT, Key::B),
            Self::BuildRun => ("Build And Run", Modifiers::CTRL, Key::B),
            Self::Refresh => ("Refresh Assets", Modifiers::CTRL, Key::R),
            Self::Hand => ("Hand Tool", Modifiers::NONE, Key::Q),
            Self::Move => ("Move Tool", Modifiers::NONE, Key::W),
            Self::Rotate => ("Rotate Tool", Modifiers::NONE, Key::E),
            Self::Scale => ("Scale Tool", Modifiers::NONE, Key::R),
            Self::Frame => ("Frame Selection", Modifiers::NONE, Key::F),
            Self::Gizmos => ("Toggle Gizmos", Modifiers::NONE, Key::F1),
            Self::Workspace => ("Toggle Workspace", Modifiers::NONE, Key::F3),
        };
        (label, KeyboardShortcut::new(modifiers, key))
    }
}

#[derive(Clone, Serialize, Deserialize)]
struct Binding {
    key: String,
    ctrl: bool,
    shift: bool,
    alt: bool,
    mac_cmd: bool,
}

impl Binding {
    fn new(shortcut: KeyboardShortcut) -> Self {
        Self {
            key: shortcut.logical_key.name().to_owned(),
            ctrl: shortcut.modifiers.ctrl,
            shift: shortcut.modifiers.shift,
            alt: shortcut.modifiers.alt,
            mac_cmd: shortcut.modifiers.mac_cmd,
        }
    }

    fn shortcut(&self) -> Option<KeyboardShortcut> {
        let key = Key::from_name(&self.key)?;
        Some(KeyboardShortcut::new(
            Modifiers {
                ctrl: self.ctrl,
                shift: self.shift,
                alt: self.alt,
                mac_cmd: self.mac_cmd,
                command: self.ctrl || self.mac_cmd,
            },
            key,
        ))
    }
}

#[derive(Clone, Default, Serialize, Deserialize)]
pub(super) struct Shortcuts(BTreeMap<Action, Binding>);

impl ProjectAsset for Shortcuts {
    const FILE_NAME: &'static str = "editor-shortcuts.rfkeys";

    fn validate(&self) -> Result<()> {
        let mut assigned = Vec::new();
        for action in Action::ALL {
            let binding = match self.0.get(&action) {
                Some(binding) => binding.shortcut().ok_or_else(|| {
                    anyhow::anyhow!("Unknown key for {}", action.default_binding().0)
                })?,
                None => action.default_binding().1,
            };
            let clipboard = binding.modifiers.command
                && matches!(binding.logical_key, Key::C | Key::V | Key::X);
            anyhow::ensure!(
                !clipboard
                    && !matches!(
                        binding.logical_key,
                        Key::Escape | Key::Tab | Key::Copy | Key::Cut | Key::Paste
                    ),
                "That key is reserved by the editor or operating system"
            );
            if let Some((other, _)) =
                assigned
                    .iter()
                    .find(|(_, previous): &&(Action, KeyboardShortcut)| {
                        previous.logical_key == binding.logical_key
                            && previous.modifiers.matches_exact(binding.modifiers)
                    })
            {
                anyhow::bail!("{} already uses this shortcut", other.default_binding().0);
            }
            assigned.push((action, binding));
        }
        Ok(())
    }
}

impl Shortcuts {
    fn binding(&self, action: Action) -> KeyboardShortcut {
        self.0
            .get(&action)
            .and_then(Binding::shortcut)
            .unwrap_or_else(|| action.default_binding().1)
    }
}

impl Editor {
    pub(super) fn load_shortcuts(&mut self) {
        self.workspace.shortcut_capture = None;
        self.workspace.shortcuts = match project_data::load(self.project_asset_root()) {
            Ok(bindings) => bindings,
            Err(error) => {
                self.report(Err(error), "");
                Shortcuts::default()
            }
        };
    }

    pub(super) fn shortcut_pressed(&self, ctx: &egui::Context, action: Action) -> bool {
        let binding = self.workspace.shortcuts.binding(action);
        ctx.input_mut(|input| {
            let event = input.events.iter().position(|event| {
                matches!(
                    event,
                    egui::Event::Key { key, pressed: true, modifiers, .. }
                    if *key == binding.logical_key && modifiers.matches_exact(binding.modifiers)
                )
            });
            if let Some(index) = event {
                input.events.remove(index);
                true
            } else {
                false
            }
        })
    }

    pub(super) fn shortcut_label(&self, ctx: &egui::Context, action: Action) -> String {
        let label = action.default_binding().0;
        let shortcut = ctx.format_shortcut(&self.workspace.shortcuts.binding(action));
        format!("{label}    {shortcut}")
    }

    fn save_shortcuts(&mut self, shortcuts: Shortcuts) {
        let result = project_data::save(self.project_asset_root(), &shortcuts);
        if result.is_ok() {
            self.workspace.shortcuts = shortcuts;
        }
        self.report(result, "Saved editor shortcuts");
    }

    pub(super) fn shortcuts_window(&mut self, ui: &mut egui::Ui) {
        if let Some(action) = self.workspace.shortcut_capture {
            let key = ui.input(|input| {
                input.events.iter().find_map(|event| match event {
                    egui::Event::Key {
                        key,
                        pressed: true,
                        repeat: false,
                        modifiers,
                        ..
                    } => Some((*key, *modifiers)),
                    _ => None,
                })
            });
            if let Some((key, modifiers)) = key {
                self.workspace.shortcut_capture = None;
                if key != Key::Escape {
                    let mut shortcuts = self.workspace.shortcuts.clone();
                    shortcuts
                        .0
                        .insert(action, Binding::new(KeyboardShortcut::new(modifiers, key)));
                    self.save_shortcuts(shortcuts);
                }
            }
        }
        if ui.button("Restore defaults").clicked() {
            self.workspace.shortcut_capture = None;
            self.save_shortcuts(Shortcuts::default());
        }
        if let Some(action) = self.workspace.shortcut_capture {
            ui.label(format!(
                "Press a shortcut for {}. Escape cancels.",
                action.default_binding().0
            ));
        }
        egui::ScrollArea::vertical()
            .max_height(420.0)
            .show(ui, |ui| {
                egui::Grid::new("project-shortcuts").show(ui, |ui| {
                    for action in Action::ALL {
                        ui.label(action.default_binding().0);
                        let label = ui
                            .ctx()
                            .format_shortcut(&self.workspace.shortcuts.binding(action));
                        if ui.button(label).clicked() {
                            self.workspace.shortcut_capture = Some(action);
                        }
                        if ui
                            .add_enabled(
                                self.workspace.shortcuts.0.contains_key(&action),
                                egui::Button::new("Reset"),
                            )
                            .clicked()
                        {
                            let mut shortcuts = self.workspace.shortcuts.clone();
                            shortcuts.0.remove(&action);
                            self.save_shortcuts(shortcuts);
                        }
                        ui.end_row();
                    }
                });
            });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rebound_shortcut_survives_reload_and_respects_exact_modifiers() -> Result<()> {
        let project = tempfile::tempdir()?;
        let root = project.path().join("assets");
        std::fs::create_dir(&root)?;
        let mut editor = Editor::new(Scene { objects: vec![] }, root.join("main.ron"));
        editor.prepare_workspace();
        let mut shortcuts = Shortcuts::default();
        shortcuts.0.insert(
            Action::Save,
            Binding::new(KeyboardShortcut::new(Modifiers::CTRL, Key::K)),
        );
        project_data::save(&root, &shortcuts)?;
        editor.load_shortcuts();

        let context = egui::Context::default();
        for (extra, expected) in [(Modifiers::SHIFT, false), (Modifiers::NONE, true)] {
            let modifiers = Modifiers::CTRL | Modifiers::COMMAND | extra;
            let raw = egui::RawInput {
                events: vec![egui::Event::Key {
                    key: Key::K,
                    physical_key: None,
                    pressed: true,
                    repeat: false,
                    modifiers,
                }],
                ..Default::default()
            };
            let _ = context.run(raw, |ctx| {
                assert_eq!(editor.shortcut_pressed(ctx, Action::Save), expected)
            });
        }

        shortcuts.0.insert(
            Action::Undo,
            Binding::new(KeyboardShortcut::new(Modifiers::CTRL, Key::K)),
        );
        assert!(project_data::save(&root, &shortcuts).is_err());
        let reloaded: Shortcuts = project_data::load(&root)?;
        assert_eq!(reloaded.binding(Action::Undo).logical_key, Key::Z);
        Ok(())
    }
}
