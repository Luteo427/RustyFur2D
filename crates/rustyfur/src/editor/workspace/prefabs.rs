use super::*;
use crate::prefab::{PrefabAsset, PrefabId};
use anyhow::{ensure, Context};

pub(super) fn is_prefab(path: &Path) -> bool {
    path.extension()
        .is_some_and(|ext| ext.eq_ignore_ascii_case("prefab"))
}

pub(super) struct PrefabDrag(pub PathBuf);

pub(super) struct PrefabPreview {
    pub path: PathBuf,
    pub root: String,
    pub objects: usize,
}

impl PrefabPreview {
    pub(super) fn new(path: &Path, prefab: &PrefabAsset) -> Self {
        Self {
            path: path.to_owned(),
            root: prefab.root_name().to_owned(),
            objects: prefab.object_count(),
        }
    }
}

pub(super) struct PrefabUpdate {
    path: PathBuf,
    original: PrefabAsset,
    replacement: PrefabAsset,
}

impl Editor {
    pub(super) fn instantiate_prefab(&mut self, path: &Path) -> Result<bool> {
        self.place_prefab(path, self.workspace.camera.target)
    }

    pub(super) fn place_prefab(&mut self, path: &Path, position: Vec2) -> Result<bool> {
        ensure!(
            !self.workspace.playing,
            "Stop Play Mode to instantiate a prefab"
        );
        let prefab = self.resolve_prefab(&PrefabAsset::load(path)?)?;
        let branch = prefab.instantiate_at(position);
        let mut next = self.document.scene.clone();
        let index = next.append_scene(branch);
        let changed = self.document.edit(next)?;
        self.select_prefab_instance(index);
        self.show_panel(Panel::Inspector);
        Ok(changed)
    }

    pub(super) fn reveal_prefab_source(&mut self, id: PrefabId) -> Result<()> {
        let (asset, prefab) = self.find_prefab_source(id)?;
        self.workspace.prefab_preview = Some(PrefabPreview::new(&asset.path, &prefab));
        self.workspace.asset_dir = asset.path.parent().map(Path::to_owned);
        self.workspace.reveal_asset = Some(asset.path.clone());
        self.workspace.asset_search.clear();
        self.workspace.selected_asset = Some(asset);
        self.workspace.thumbnail = None;
        self.select_only(None);
        self.show_panel(Panel::Project);
        Ok(())
    }

    pub(super) fn revert_prefab_instance(&mut self, index: usize) -> Result<bool> {
        ensure!(
            !self.workspace.playing,
            "Stop Play Mode to revert a prefab instance"
        );
        let object = self
            .document
            .scene
            .objects
            .get(index)
            .context("Select a prefab instance")?;
        let id = object
            .prefab_source
            .context("Select the root of a prefab instance")?;
        let transform = object.transform;
        let (_, prefab) = self.find_prefab_source(id)?;
        let prefab = self.resolve_prefab(&prefab)?;
        self.replace_prefab_branch(index, prefab.instantiate_with_transform(transform))
    }

    pub(super) fn refresh_prefab_instance(&mut self, index: usize) -> Result<bool> {
        ensure!(
            !self.workspace.playing,
            "Stop Play Mode before updating prefab instances"
        );
        let current = self.document.scene.branch(index);
        let object = &current.objects[0];
        let id = object
            .prefab_source
            .context("Select the root of a prefab instance")?;
        let mut origin = object
            .prefab_origin
            .as_deref()
            .context("Revert this legacy instance once to record its original properties")?
            .clone();
        origin
            .validate()
            .context("Invalid prefab instance baseline")?;
        let root = origin
            .objects
            .first_mut()
            .context("Prefab instance baseline has no root")?;
        let before = root.transform;
        root.transform = object.transform;
        origin.move_children(0, before);
        let source = self.resolve_prefab(&self.read_prefab(id)?)?;
        let updated = crate::prefab::merge_overrides(
            &origin,
            &current,
            source.instantiate_with_transform(object.transform),
        )?;
        self.replace_prefab_branch(index, updated)
    }

    fn replace_prefab_branch(&mut self, index: usize, mut branch: Scene) -> Result<bool> {
        let current = &self.document.scene;
        let keep: Vec<_> = (0..current.objects.len())
            .filter(|&i| !current.descends_from(i, index))
            .collect();
        let root_index = keep.binary_search(&index).expect("Retained prefab root");
        let mut next = current.subset(&keep);
        let children_start = next.objects.len();
        let destination = |index| if index == 0 { root_index } else { children_start + (index - 1) };
        for object in &mut branch.objects {
            object.remap_grid_targets(|index| Some(destination(index)));
        }
        let mut root = branch.objects.remove(0);
        root.parent = next.objects[root_index].parent;
        next.objects[root_index] = root;
        next.objects
            .extend(branch.objects.into_iter().map(|mut object| {
                object.parent = object.parent.map(destination);
                object
            }));
        let changed = self.document.edit(next)?;
        self.select_prefab_instance(root_index);
        Ok(changed)
    }

    pub(super) fn read_prefab(&self, id: PrefabId) -> Result<PrefabAsset> {
        let mut matches = super::commands::files(self.project_asset_root())?
            .into_iter()
            .filter(|path| is_prefab(path))
            .filter_map(|path| PrefabAsset::load(path).ok())
            .filter(|prefab| prefab.id() == id);
        let prefab = matches
            .next()
            .context("Source prefab is missing or invalid")?;
        ensure!(
            matches.next().is_none(),
            "Multiple prefab assets have the same ID"
        );
        Ok(prefab)
    }

    pub(super) fn resolve_prefab(&self, prefab: &PrefabAsset) -> Result<PrefabAsset> {
        prefab.resolve(&|id| self.read_prefab(id))
    }

    pub(super) fn prepare_prefab_update(&mut self, index: usize) -> Result<()> {
        ensure!(!self.workspace.playing, "Stop Play Mode to update a prefab");
        let id = self
            .document
            .scene
            .objects
            .get(index)
            .and_then(|object| object.prefab_source)
            .context("Select the root of a prefab instance")?;
        let (source, original) = self.find_prefab_source(id)?;
        let replacement = original.updated_from_branch(self.document.scene.branch(index))?;
        self.workspace.prefab_update = Some(PrefabUpdate {
            path: source.path,
            original,
            replacement,
        });
        Ok(())
    }

    pub(super) fn prefab_update_dialog(&mut self, ctx: &egui::Context) {
        let Some(update) = self.workspace.prefab_update.take() else {
            return;
        };
        let response = egui::Modal::new("apply_prefab_update".into()).show(ctx, |ui| {
            ui.heading("Apply to Source Prefab");
            ui.label(update.path.display().to_string());
            ui.label("Replace the source contents with this instance's hierarchy and components?");
            ui.small("The source keeps its root transform. Use Revert Instance to reload existing instances.");
            ui.horizontal(|ui| (ui.button("Replace Source").clicked(), ui.button("Cancel").clicked())).inner
        });
        let (apply, cancel) = response.inner;
        if apply {
            let result = update
                .replacement
                .write_update(&update.path, &update.original);
            self.report(result, "Source prefab updated");
        } else if !cancel && !response.should_close() {
            self.workspace.prefab_update = Some(update);
        }
    }

    fn select_prefab_instance(&mut self, index: usize) {
        self.select_only(Some(index));
        self.workspace.selected_asset = None;
        self.workspace.thumbnail = None;
    }

    fn find_prefab_source(&mut self, id: PrefabId) -> Result<(AssetEntry, PrefabAsset)> {
        let root = self.workspace.commands.asset_root().to_owned();
        let directory = self
            .workspace
            .asset_dir
            .clone()
            .unwrap_or_else(|| root.clone());
        self.workspace.refresh_assets(&directory)?;
        let mut found = None;
        for entry in self
            .workspace
            .tree
            .values()
            .flatten()
            .filter(|entry| !entry.directory && is_prefab(&entry.path))
        {
            if let Ok(prefab) = PrefabAsset::load(&entry.path) {
                if prefab.id() == id {
                    ensure!(found.is_none(), "Multiple prefab assets have the same ID");
                    found = Some((entry.clone(), prefab));
                }
            }
        }
        found.context("Source prefab is missing, invalid or outside this project's Assets")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn prefab_variant_inherits_source_updates_and_keeps_authored_sprite_overrides() -> Result<()> {
        let folder = tempfile::tempdir()?;
        let root = folder.path();
        let mut editor = Editor::new(Scene { objects: vec![] }, root.join("main.ron"));
        editor.prepare_workspace();
        assert!(editor.add_rectangle());
        let base = PrefabAsset::capture(&editor.document.scene, 0)?;
        let source = root.join("base.prefab");
        base.save_new(&source)?;
        assert!(editor.place_prefab(&source, Vec2::new(3.0, 2.0))?);
        let index = editor.selected.unwrap();
        let tint = [0.1, 0.8, 0.2, 1.0];
        editor.document.scene.objects[index].sprite.tint = tint;
        let variant = PrefabAsset::capture_variant(&editor.document.scene, index, &base)?;
        let variant_path = root.join("variant.prefab");
        variant.save_new(&variant_path)?;

        let mut changed_branch = base.source_scene().clone();
        changed_branch.objects[0].sprite.size = Vec2::splat(5.0);
        let edited = base.updated_from_branch(changed_branch)?;
        edited.write_update(&source, &base)?;

        assert!(editor.refresh_prefab_instance(index)?);
        let refreshed = &editor.document.scene.objects[index];
        assert_eq!(refreshed.sprite.size, Vec2::splat(5.0));
        assert_eq!(refreshed.sprite.tint, tint);
        assert!(editor.place_prefab(&variant_path, Vec2::new(7.0, 8.0))?);
        let variant_instance = &editor.document.scene.objects[editor.selected.unwrap()];
        assert_eq!(variant_instance.prefab_source, Some(variant.id()));
        assert_eq!(variant_instance.sprite.size, Vec2::splat(5.0));
        assert_eq!(variant_instance.sprite.tint, tint);
        Ok(())
    }

    #[test]
    fn refreshing_overridden_prefab_picks_up_new_child_and_component_overrides_merge_by_kind(
    ) -> Result<()> {
        use crate::object_components::ObjectComponentKind as K;
        let folder = tempfile::tempdir()?;
        let root = folder.path();
        let mut editor = Editor::new(Scene { objects: vec![] }, root.join("main.ron"));
        editor.prepare_workspace();
        assert!(editor.add_rectangle());
        let base = PrefabAsset::capture(&editor.document.scene, 0)?;
        let path = root.join("base.prefab");
        base.save_new(&path)?;
        assert!(editor.place_prefab(&path, Vec2::new(2.0, 4.0))?);
        let index = editor.selected.unwrap();
        editor.document.scene.objects[index].sprite.tint = [0.4, 0.5, 0.6, 1.0];
        let mut branch = base.source_scene().clone();
        let mut child = branch.objects[0].clone();
        child.name = "New child".into();
        child.parent = Some(0);
        branch.objects.push(child);
        let revised = base.updated_from_branch(branch)?;
        revised.write_update(&path, &base)?;
        assert!(editor.refresh_prefab_instance(index)?);
        let current = editor.document.scene.branch(index);
        assert_eq!(current.objects[1].name, "New child");
        assert_eq!(current.objects[0].sprite.tint, [0.4, 0.5, 0.6, 1.0]);
        let mut local = current.clone();
        local.objects[0].components.push(K::SortingGroup.create());
        let mut source = current.clone();
        source.objects[0].components.push(K::CanvasGroup.create());
        let result = crate::prefab::merge_overrides(&current, &local, source)?;
        for kind in [K::SortingGroup, K::CanvasGroup] {
            assert!(result.objects[0]
                .components
                .iter()
                .any(|c| c.kind() == kind));
        }
        let mut baseline = current;
        let mut sibling = baseline.objects[1].clone();
        sibling.name = "Sibling".into();
        baseline.objects.push(sibling);
        let mut local = baseline.clone();
        local.objects[1].sprite.tint = [0.2; 4];
        let mut reordered = baseline.clone();
        reordered.objects.swap(1, 2);
        let merged = crate::prefab::merge_overrides(&baseline, &local, reordered)?;
        assert_eq!(merged.objects[2].name, "New child");
        assert_eq!(merged.objects[2].sprite.tint, [0.2; 4]);
        let mut removed = baseline.clone();
        removed.objects.remove(1);
        assert!(crate::prefab::merge_overrides(&baseline, &local, removed).is_err());
        Ok(())
    }

    #[test]
    fn dragging_asset_row_into_scene_places_one_linked_instance_at_pointer() -> Result<()> {
        let project = tempfile::tempdir()?;
        let assets = project.path().join("assets");
        std::fs::create_dir(&assets)?;
        let mut editor = Editor::new(Scene { objects: vec![] }, assets.join("main.ron"));
        editor.prepare_workspace();
        editor.add_rectangle();
        let prefab = PrefabAsset::capture(&editor.document.scene, 0)?;
        prefab.save_new(assets.join("Drag Me.prefab"))?;
        editor.workspace.refresh_assets(&assets)?;
        let ctx = egui::Context::default();
        let screen = Rect::from_min_size(Pos2::ZERO, egui::vec2(1000.0, 680.0));
        let frame = |editor: &mut Editor, events| {
            ctx.run(
                egui::RawInput {
                    screen_rect: Some(screen),
                    events,
                    ..Default::default()
                },
                |ctx| {
                    let mut changed = false;
                    egui::SidePanel::left("project_fixture")
                        .exact_width(240.0)
                        .show(ctx, |ui| {
                            editor.project_panel(ui, &mut changed);
                        });
                    egui::CentralPanel::default()
                        .show(ctx, |ui| editor.viewport_panel(ui, &mut changed));
                },
            )
        };
        frame(&mut editor, vec![]);
        let output = frame(&mut editor, vec![]);
        let source = output
            .shapes
            .iter()
            .find_map(|shape| {
                if let egui::epaint::Shape::Text(text) = &shape.shape {
                    if text.galley.job.text == "Drag Me.prefab" {
                        return Some(text.visual_bounding_rect().center());
                    }
                }
                None
            })
            .context("Missing Project row for Drag Me.prefab")?;
        let viewport = editor.workspace.viewport;
        let target = viewport.center() + egui::vec2(90.0, 55.0);
        let pointer_button = |pos, pressed| egui::Event::PointerButton {
            pos,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        };
        frame(
            &mut editor,
            vec![
                egui::Event::PointerMoved(source),
                pointer_button(source, true),
            ],
        );
        frame(&mut editor, vec![egui::Event::PointerMoved(target)]);
        frame(&mut editor, vec![pointer_button(target, false)]);
        assert_eq!(editor.document.scene.objects.len(), 2);
        let root = &editor.document.scene.objects[1];
        assert_eq!(root.prefab_source, Some(prefab.id()));
        let uv = (target - viewport.min) / viewport.size();
        let expected = editor.workspace.camera.point_on_plane(
            Vec2::new(uv.x, uv.y),
            viewport.width() / viewport.height(),
            0.0,
        );
        assert!(root.transform.position.abs_diff_eq(expected, 0.0001));
        Ok(())
    }

    #[test]
    fn renaming_source_preserves_link_and_revert_preserves_instance_transform() -> Result<()> {
        let project = tempfile::tempdir()?;
        let assets = project.path().join("assets");
        std::fs::create_dir(&assets)?;
        let mut editor = Editor::new(Scene { objects: vec![] }, assets.join("main.ron"));
        editor.prepare_workspace();
        editor.add_rectangle();
        editor.add_rectangle();
        editor.add_rectangle();
        editor.document.scene.objects[1].parent = Some(0);
        editor.document.scene.objects[1].transform.position = Vec3::X * 2.0;
        editor.document.scene.objects[2].parent = Some(1);
        let prefab = PrefabAsset::capture(&editor.document.scene, 0)?;
        let original = assets.join("Original.prefab");
        prefab.save_new(&original)?;
        assert!(editor.place_prefab(&original, Vec2::new(1.0, 2.0))?);
        let root = editor.selected.unwrap();

        let renamed = assets.join("Renamed.prefab");
        std::fs::rename(original, &renamed)?;
        editor.reveal_prefab_source(prefab.id())?;
        assert_eq!(
            editor.workspace.selected_asset.as_ref().unwrap().path,
            renamed
        );

        let object = &mut editor.document.scene.objects[root];
        object.parent = Some(2);
        object.name = "local name".into();
        object.transform = Transform {
            position: Vec3::new(-8.0, 5.0, 2.0),
            rotation: Quat::from_rotation_z(std::f32::consts::FRAC_PI_2),
            scale: Vec3::new(2.0, 2.0, 1.0),
        };
        let local = object.transform;
        editor.document.scene.objects[root + 1].trigger_zone = true;
        let before = editor.document.scene.clone();

        assert!(editor.revert_prefab_instance(root)?);
        let objects = &editor.document.scene.objects;
        assert_eq!(objects[root].name, prefab.root_name());
        assert_eq!(objects[root].parent, Some(2));
        assert_eq!(objects[root].transform, local);
        assert_eq!(objects[root + 1].parent, Some(root));
        assert_eq!(objects[root + 2].parent, Some(root + 1));
        assert!(!objects[root + 1].trigger_zone);
        assert!(objects[root + 1]
            .transform
            .position
            .abs_diff_eq(Vec3::new(-8.0, 9.0, 2.0), 0.0001));
        assert!(editor.document.undo());
        assert_eq!(editor.document.scene, before);
        Ok(())
    }

    #[test]
    fn applying_instance_edits_preserves_source_id_and_rejects_stale_updates() -> Result<()> {
        let project = tempfile::tempdir()?;
        let assets = project.path().join("assets");
        std::fs::create_dir(&assets)?;
        let mut editor = Editor::new(Scene { objects: vec![] }, assets.join("main.ron"));
        editor.prepare_workspace();
        editor.add_rectangle();
        editor.add_rectangle();
        editor.document.scene.objects[1].parent = Some(0);
        editor.document.scene.objects[1].transform.position.x = 2.0;
        let original = PrefabAsset::capture(&editor.document.scene, 0)?;
        let path = assets.join("Prop.prefab");
        original.save_new(&path)?;

        assert!(editor.place_prefab(&path, Vec2::X * 14.0)?);
        let instance = editor.selected.unwrap();
        editor.document.scene.objects[instance + 1]
            .transform
            .position
            .x = 17.0;
        editor.document.scene.objects[instance + 1].trigger_zone = true;
        editor.prepare_prefab_update(instance)?;
        let update = editor.workspace.prefab_update.take().unwrap();
        update
            .replacement
            .write_update(&update.path, &update.original)?;
        assert!(update
            .replacement
            .write_update(&update.path, &update.original)
            .is_err());

        let updated = PrefabAsset::load(&path)?;
        assert_eq!(updated.id(), original.id());
        let branch = updated.instantiate_at(Vec2::ZERO);
        assert_eq!(branch.objects[1].transform.position.x, 3.0);
        assert!(branch.objects[1].trigger_zone);
        assert!(branch.objects[1].prefab_source.is_none());
        assert_eq!(editor.document.scene.objects[1].transform.position.x, 2.0);
        Ok(())
    }
}
