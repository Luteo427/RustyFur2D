use super::*;
use crate::{
    assets::{relative_asset_path, valid_asset_path},
    project_data::{self, ProjectAsset},
};
use anyhow::Context;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

type ObjectPath = Vec<String>;
type Groups = BTreeMap<String, Vec<ObjectPath>>;

#[derive(Clone, Default, Serialize, Deserialize)]
struct SelectionGroups(BTreeMap<String, Groups>);

impl ProjectAsset for SelectionGroups {
    const FILE_NAME: &'static str = "selection-groups.rfselection";

    fn validate(&self) -> Result<()> {
        for (scene, groups) in &self.0 {
            anyhow::ensure!(
                valid_asset_path(scene),
                "Selection groups must reference a project scene"
            );
            for (name, paths) in groups {
                anyhow::ensure!(
                    !name.is_empty() && name.len() <= 80 && !name.chars().any(char::is_control),
                    "Enter a group name with 1–80 bytes and no control characters"
                );
                anyhow::ensure!(
                    !paths.is_empty() && paths.iter().all(|path| !path.is_empty()),
                    "Empty selection group"
                );
            }
        }
        Ok(())
    }
}

#[derive(Default)]
pub(super) struct SelectionGroupsEditor {
    data: SelectionGroups,
    name: String,
}

fn object_path(scene: &Scene, index: usize) -> Result<ObjectPath> {
    let mut path = Vec::new();
    let mut next = Some(index);
    while let Some(index) = next {
        let object = scene
            .objects
            .get(index)
            .context("Selected object no longer exists")?;
        anyhow::ensure!(
            scene.objects.iter().filter(|other| other.parent == object.parent && other.name == object.name).take(2).count() == 1,
            "Name {:?} is shared by siblings. Give these objects distinct names before saving a group.",
            object.name
        );
        path.push(object.name.clone());
        next = object.parent;
    }
    path.reverse();
    Ok(path)
}

fn resolve_path(scene: &Scene, path: &[String]) -> Option<usize> {
    let mut parent = None;
    for name in path {
        let mut candidates = scene
            .objects
            .iter()
            .enumerate()
            .filter(|(_, object)| object.parent == parent && object.name == *name);
        let (index, _) = candidates.next()?;
        if candidates.next().is_some() {
            return None;
        }
        parent = Some(index);
    }
    parent
}

impl Editor {
    pub(super) fn load_selection_groups(&mut self) {
        let data = match project_data::load(self.project_asset_root()) {
            Ok(data) => data,
            Err(error) => {
                self.report(Err(error), "");
                SelectionGroups::default()
            }
        };
        self.workspace.selection_groups = SelectionGroupsEditor {
            data,
            name: String::new(),
        };
    }

    fn save_selection_group(&mut self, scene: &str, name: &str) -> Result<()> {
        let paths = self
            .selection()
            .map(|index| object_path(self.document.scene(), index))
            .collect::<Result<Vec<_>>>()?;
        let mut data = self.workspace.selection_groups.data.clone();
        data.0
            .entry(scene.to_owned())
            .or_default()
            .insert(name.to_owned(), paths);
        project_data::save(self.project_asset_root(), &data)?;
        self.workspace.selection_groups.data = data;
        Ok(())
    }

    fn restore_selection_group(&mut self, paths: &[ObjectPath]) -> Result<usize> {
        let indices = paths
            .iter()
            .filter_map(|path| resolve_path(self.document.scene(), path))
            .collect::<Vec<_>>();
        anyhow::ensure!(
            !indices.is_empty(),
            "None of this group's paths can be found in the scene"
        );
        self.select_object(indices[0], false);
        self.secondary_selection
            .extend(indices.iter().skip(1).copied());
        Ok(paths.len() - indices.len())
    }

    pub(super) fn selection_groups_window(&mut self, ui: &mut egui::Ui) {
        let Ok(scene) = relative_asset_path(self.project_asset_root(), self.document.path()) else {
            ui.label("Open a scene inside Assets to manage its selection groups.");
            return;
        };
        ui.label(&scene);
        ui.label("Members are saved by hierarchy path. Update the group after renaming or moving objects.");
        let mut save = false;
        let mut restore = None;
        let mut remove = None;
        ui.horizontal(|ui| {
            ui.add(
                egui::TextEdit::singleline(&mut self.workspace.selection_groups.name)
                    .hint_text("Group name"),
            );
            let name = self.workspace.selection_groups.name.trim();
            let exists = self
                .workspace
                .selection_groups
                .data
                .0
                .get(&scene)
                .is_some_and(|groups| groups.contains_key(name));
            save = ui
                .add_enabled(
                    !name.is_empty() && self.selection().next().is_some(),
                    egui::Button::new(if exists {
                        "Update from selection"
                    } else {
                        "Save selection"
                    }),
                )
                .clicked();
        });
        if let Some(groups) = self.workspace.selection_groups.data.0.get(&scene) {
            egui::ScrollArea::vertical()
                .max_height(340.0)
                .show(ui, |ui| {
                    for (name, paths) in groups {
                        ui.horizontal(|ui| {
                            if ui.button(format!("{name} ({})", paths.len())).clicked() {
                                restore = Some(paths.clone());
                            }
                            if ui.small_button("Remove").clicked() {
                                remove = Some(name.clone());
                            }
                        });
                    }
                });
        }
        if save {
            let name = self.workspace.selection_groups.name.trim().to_owned();
            let result = self.save_selection_group(&scene, &name);
            self.report(result, "Saved selection group");
        }
        if let Some(paths) = restore {
            match self.restore_selection_group(&paths) {
                Ok(0) => self.report(Ok(()), "Selected group"),
                Ok(missing) => self.workspace.log(
                    false,
                    format!("Selected group. {missing} member paths are unavailable."),
                ),
                Err(error) => self.report(Err(error), ""),
            }
        }
        if let Some(name) = remove {
            let mut data = self.workspace.selection_groups.data.clone();
            if let Some(groups) = data.0.get_mut(&scene) {
                groups.remove(&name);
                if groups.is_empty() {
                    data.0.remove(&scene);
                }
            }
            let result = project_data::save(self.project_asset_root(), &data);
            if result.is_ok() {
                self.workspace.selection_groups.data = data;
            }
            self.report(result, "Removed selection group");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scene::ObjectKind;

    #[test]
    fn selection_group_survives_reload_and_scene_reordering() -> Result<()> {
        let project = tempfile::tempdir()?;
        let root = project.path().join("assets");
        std::fs::create_dir(&root)?;
        let mut editor = Editor::new(Scene { objects: vec![] }, root.join("main.ron"));
        editor.prepare_workspace();
        let parent = editor.new_scene_object(ObjectKind::Empty, "Parent");
        let mut child = editor.new_scene_object(ObjectKind::Sprite, "Child");
        child.parent = Some(0);
        let prop = editor.new_scene_object(ObjectKind::Sprite, "Prop");
        editor.document.scene.objects.extend([parent, child, prop]);
        editor.select_object(1, false);
        editor.select_object(2, true);
        editor.save_selection_group("main.ron", "Actors")?;

        let mut scene = editor.document.scene.clone();
        scene.objects.rotate_right(1);
        scene.objects[2].parent = Some(1);
        let mut reopened = Editor::new(scene, root.join("main.ron"));
        reopened.prepare_workspace();
        let members = reopened.workspace.selection_groups.data.0["main.ron"]["Actors"].clone();
        assert_eq!(reopened.restore_selection_group(&members)?, 0);
        assert!(reopened.is_selected(0) && reopened.is_selected(2));
        assert!(!reopened.is_selected(1));
        reopened.document.scene.objects[2].name = "Renamed".into();
        assert_eq!(reopened.restore_selection_group(&members)?, 1);
        assert!(reopened.is_selected(0) && !reopened.is_selected(2));
        Ok(())
    }
}
