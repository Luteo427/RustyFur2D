use super::*;

impl Editor {
    fn runtime_inspector(&self, ui: &mut egui::Ui, world: &hecs::World, entity: hecs::Entity) {
        use crate::components::{Rigidbody2D, Tag, Velocity};
        let name = world.get::<&String>(entity).map_or_else(
            |_| format!("Entity {}", entity.to_bits()),
            |name| name.to_string(),
        );
        ui.heading(name);
        ui.weak("Runtime entity · Play Mode");
        let editable = world
            .get::<&crate::network::RemoteAuthority2D>(entity)
            .is_err();
        if !editable {
            ui.label("Controlled by the server");
        }
        ui.add_enabled_ui(editable, |ui| {
            if let Ok(mut tag) = world.get::<&mut Tag>(entity) {
                ui.add(
                    egui::TextEdit::singleline(&mut tag.0)
                        .char_limit(64)
                        .hint_text("Runtime tag"),
                );
            }
            if let Ok(mut transform) = world.get::<&mut Transform>(entity) {
                egui::CollapsingHeader::new("Transform")
                    .default_open(true)
                    .show(ui, |ui| {
                        ui.label("Position");
                        position_fields(ui, &mut transform.position);
                        ui.label("Scale");
                        live_vector(ui, &mut transform.scale.as_mut()[..2], 0.01..=100.0);
                        let mut degrees = transform
                            .rotation
                            .to_euler(glam::EulerRot::XYZ)
                            .2
                            .to_degrees();
                        if ui
                            .add(
                                egui::DragValue::new(&mut degrees)
                                    .prefix("Z rotation ")
                                    .suffix("°")
                                    .speed(0.5),
                            )
                            .changed()
                        {
                            transform.rotation = Quat::from_rotation_z(degrees.to_radians());
                        }
                    });
            }
            if let Ok(mut velocity) = world.get::<&mut Velocity>(entity) {
                ui.label("Velocity");
                live_vector(ui, velocity.0.as_mut(), -1_000.0..=1_000.0);
            }
            if let Ok(mut body) = world.get::<&mut Rigidbody2D>(entity) {
                ui.label(format!("Rigidbody {:?}", body.body_type));
                ui.add(
                    egui::DragValue::new(&mut body.mass)
                        .range(0.01..=1000.0)
                        .clamp_existing_to_range(false)
                        .prefix("Mass "),
                );
                ui.add(
                    egui::DragValue::new(&mut body.gravity_scale)
                        .range(-100.0..=100.0)
                        .clamp_existing_to_range(false)
                        .prefix("Gravity scale "),
                );
            }
        });
        if editable {
            for inspector in &self.runtime_inspectors {
                (inspector.draw)(ui, world, entity);
            }
        }
    }

    pub(super) fn inspector_panel(
        &mut self,
        ui: &mut egui::Ui,
        changed: &mut bool,
        world: &hecs::World,
    ) {
        if let Some(entity) = self.runtime_selected.filter(|_| self.workspace.playing) {
            if world.contains(entity) {
                self.runtime_inspector(ui, world, entity);
                return;
            }
            self.runtime_selected = None;
        }
        ui.horizontal_wrapped(|ui| {
            if ui.button("+ Add Component").clicked() {
                self.open_components(false);
            }
            if ui.button("Unity 2D Reference").clicked() {
                self.open_components(true);
            }
        });
        if let Some(asset) = &self.workspace.selected_asset {
            ui.heading(&asset.name);
            let prefab = !asset.directory && super::prefabs::is_prefab(&asset.path);
            ui.label(if asset.directory {
                "Folder"
            } else if prefab {
                "Prefab"
            } else {
                "Asset"
            });
            ui.label(format!("{} bytes", asset.bytes));
            ui.label(asset.path.display().to_string());
            if prefab {
                if let Some(info) = self
                    .workspace
                    .prefab_preview
                    .as_ref()
                    .filter(|info| info.path == asset.path)
                {
                    ui.label(format!("Root: {}", info.root));
                    ui.label(format!("Objects: {}", info.objects));
                }
                if ui
                    .add_enabled(
                        !self.workspace.playing,
                        egui::Button::new("Instantiate in Scene"),
                    )
                    .clicked()
                {
                    let path = asset.path.clone();
                    match self.instantiate_prefab(&path) {
                        Ok(edit) => *changed |= edit,
                        Err(error) => self.report(Err(error), ""),
                    }
                }
                return;
            }
            if asset.path.extension().is_some_and(|ext| {
                ext.eq_ignore_ascii_case(crate::animation::Animator2D::EXTENSION)
            }) {
                let path = asset.path.clone();
                if ui.button("Edit controller file").clicked() {
                    let result = self.open_script(&path);
                    self.report(result, "Opened animator controller");
                }
                let mut target = None;
                ui.add_enabled_ui(!self.workspace.playing, |ui| {
                    ui.menu_button("Copy controller to sprite", |ui| {
                        for (index, object) in self
                            .document
                            .scene
                            .objects
                            .iter()
                            .enumerate()
                            .filter(|(_, o)| o.kind == crate::scene::ObjectKind::Sprite)
                        {
                            if ui.button(&object.name).clicked() {
                                target = Some(index);
                                ui.close_menu();
                            }
                        }
                    });
                });
                if let Some(index) = target {
                    match crate::animation::Animator2D::load_asset(&path) {
                        Ok(controller) => {
                            *changed |= self.edit_animator(index, Some(controller));
                            self.workspace.selected_asset = None;
                            self.select_only(Some(index));
                            self.show_panel(Panel::Animator);
                        }
                        Err(error) => self.report(Err(error), ""),
                    }
                }
                return;
            }
            if asset
                .path
                .extension()
                .is_some_and(|extension| extension.eq_ignore_ascii_case("rfmaterial"))
            {
                let path = asset.path.clone();
                self.sprite_material_asset(ui, &path);
                return;
            }
            if asset.path.extension().is_some_and(|extension| {
                extension.eq_ignore_ascii_case(crate::physics::PhysicsMaterial2D::EXTENSION)
            }) {
                let path = asset.path.clone();
                self.physics_material_asset(ui, &path);
                return;
            }
            if let Some(image) = &self.workspace.thumbnail {
                ui.separator();
                ui.image((
                    image.id(),
                    egui::vec2(
                        ui.available_width(),
                        ui.available_width() * image.size()[1] as f32 / image.size()[0] as f32,
                    ),
                ));
            }
            ui.small("Source asset");
            return;
        }
        let Some(index) = self
            .selected
            .filter(|&i| i < self.document.scene.objects.len())
        else {
            ui.label("Select a GameObject or asset.");
            return;
        };
        if !self.secondary_selection.is_empty() {
            let mut pivot = self.document.scene.objects[index].clone();
            let original = pivot.transform;
            let selected: Vec<_> = self.selection().collect();
            ui.heading(format!("{} GameObjects", selected.len()));
            let active_mixed = selected
                .iter()
                .any(|&index| self.document.scene.objects[index].active != pivot.active);
            let mut active_changed = false;
            let mut group_changed = false;
            let mut next = self.document.scene.clone();
            ui.add_enabled_ui(!self.workspace.playing, |ui| {
                active_changed = ui
                    .add(
                        egui::Checkbox::new(&mut pivot.active, "Active")
                            .indeterminate(active_mixed),
                    )
                    .changed();
                transform_fields(ui, &mut pivot);
                if ui
                    .add(
                        egui::TextEdit::singleline(&mut pivot.tag)
                            .char_limit(64)
                            .hint_text("Tag for selected objects"),
                    )
                    .changed()
                {
                    for &index in &selected {
                        next.objects[index].tag.clone_from(&pivot.tag);
                    }
                    group_changed = true;
                }
                if selected.iter().all(|&index| {
                    matches!(next.objects[index].kind, crate::scene::ObjectKind::Sprite)
                }) {
                    ui.horizontal(|ui| {
                        ui.label("Sprite tint");
                        if ui
                            .color_edit_button_rgba_unmultiplied(&mut pivot.sprite.tint)
                            .changed()
                        {
                            for &index in &selected {
                                next.objects[index].sprite.tint = pivot.sprite.tint;
                            }
                            group_changed = true;
                        }
                    });
                }
                group_changed |=
                    super::component_editor::multi_components_field(ui, &mut next, &selected);
            });
            if group_changed || active_changed || original != pivot.transform {
                if active_changed {
                    for &index in &selected {
                        next.objects[index].active = pivot.active;
                    }
                }
                next.transform_branches(&self.selection_roots(), original, pivot.transform);
                *changed |= self.apply_edit(next);
            }
            return;
        }
        let mut draft = self.document.scene.objects[index].clone();
        let object = &mut draft;
        if self.workspace.playing {
            ui.colored_label(
                Color32::from_rgb(220, 175, 80),
                "Play Mode — stop to edit the scene",
            );
            self.audio_runtime_controls(ui, world, index);
            if let Some(&entity) = self.preview_entities.get(index) {
                if world
                    .get::<&crate::camera_rig::CameraImpulse2D>(entity)
                    .is_ok()
                    && ui.button("Emit Camera Impulse").clicked()
                {
                    self.report(
                        crate::camera_rig::emit_camera_impulse(world, entity),
                        "Emitted camera impulse",
                    );
                }
                if let Ok(mut playback) = world.get::<&mut crate::video::VideoPlayback2D>(entity) {
                    ui.horizontal_wrapped(|ui| {
                        let id = ui.id().with("video_seek");
                        let mut seconds = ui
                            .data_mut(|data| data.get_temp::<f32>(id))
                            .unwrap_or_default();
                        ui.add(
                            egui::DragValue::new(&mut seconds)
                                .range(0.0..=36000.0)
                                .speed(0.1)
                                .suffix(" s"),
                        );
                        ui.data_mut(|data| data.insert_temp(id, seconds));
                        if ui.button("Play Video from Time").clicked() {
                            playback.play_from(seconds);
                        }
                        if ui.button("Stop Video").clicked() {
                            playback.stop();
                        }
                    });
                }
            }
        }
        if !self.workspace.playing {
            self.rust_script_fields(ui, object);
        }
        let mut duplicate = false;
        let mut delete = false;
        let mut reveal_prefab = None;
        let mut revert_prefab = false;
        let mut refresh_prefab = false;
        let mut update_prefab = false;
        egui::ScrollArea::vertical()
            .id_salt("inspector_properties")
            .show(ui, |ui| {
                ui.add_enabled_ui(!self.workspace.playing, |ui| {
                    ui.horizontal(|ui| {
                        ui.label("◇");
                        ui.text_edit_singleline(&mut object.name);
                    });
                    ui.add(egui::TextEdit::singleline(&mut object.tag).char_limit(64).hint_text("Tag"));
                    if let Some(source) = object.prefab_source {
                        ui.horizontal_wrapped(|ui| {
                            ui.label("Prefab Instance");
                            if ui.small_button("Show Source").clicked() {
                                reveal_prefab = Some(source);
                            }
                            if ui.small_button("Revert Instance")
                                .on_hover_text("Restore the source branch and keep its placement. Undo restores local edits.")
                                .clicked()
                            {
                                revert_prefab = true;
                            }
                            if ui.small_button("Apply to Source...").clicked() {
                                update_prefab = true;
                            }
                            if ui.add_enabled(object.prefab_origin.is_some(), egui::Button::new("Update and Keep Overrides").small()).clicked() {
                                refresh_prefab = true;
                            }
                            if ui.small_button("Unpack").on_hover_text("Remove the prefab link and keep the objects.").clicked() {
                                object.prefab_source = None;
                                object.prefab_origin = None;
                            }
                        });
                    }
                    super::component_editor::installed_components(ui, object);
                    transform_fields(ui, object);
                    self.audio_fields(ui, object);
                    super::object_component_fields::fields(ui, &mut object.components, self.input_maps());
                    if let Some(mut height) = object.camera_height() {
                        if ui
                            .add(
                                egui::DragValue::new(&mut height)
                                    .range(0.1..=150.)
                                    .prefix("Camera height "),
                            )
                            .changed()
                        {
                            object.set_camera_height(Some(height));
                        }
                    }
                    if let Some(pixels_per_unit) = &mut object.pixel_perfect {
                        ui.add(
                            egui::DragValue::new(pixels_per_unit)
                                .range(1..=512)
                                .prefix("Pixel Perfect — pixels per unit "),
                        );
                    }
                    if object.kind == crate::scene::ObjectKind::Sprite {
                        self.sprite_fields(ui, object);
                    }
                    if let Some(grid) = &mut object.grid {
                        egui::CollapsingHeader::new("Grid")
                            .default_open(true)
                            .show(ui, |ui| {
                                ui.label("Cell size");
                                vector2(ui, &mut grid.cell_size, 0.01..=100.);
                                egui::ComboBox::from_label("Cell layout").selected_text(format!("{:?}", grid.layout)).show_ui(ui, |ui| {
                                    for layout in crate::tiles::GridLayout2D::ALL {
                                        ui.selectable_value(&mut grid.layout, layout, format!("{layout:?}"));
                                    }
                                });
                            });
                    }
                    if let Some(tilemap) = &mut object.tilemap {
                        egui::CollapsingHeader::new("Tilemap")
                            .default_open(true)
                            .show(ui, |ui| {
                                ui.label(format!("{} cells", tilemap.cells.len()));
                                let mut custom_anchor=tilemap.tile_anchor.is_some();
                                if ui.checkbox(&mut custom_anchor,"Custom tile anchor").changed() {
                                    tilemap.tile_anchor=custom_anchor.then_some(glam::Vec3::new(0.5,0.5,0.));
                                }
                                if let Some(anchor)=&mut tilemap.tile_anchor {
                                    ui.horizontal(|ui|{
                                        ui.add(egui::DragValue::new(&mut anchor.x).speed(0.01).prefix("X "));
                                        ui.add(egui::DragValue::new(&mut anchor.y).speed(0.01).prefix("Y "));
                                        ui.add(egui::DragValue::new(&mut anchor.z).speed(0.01).prefix("Layer "));
                                    });
                                }
                                let bounds=tilemap.map_bounds();
                                ui.label(format!("Bounds ({}, {})   {} × {}",bounds.position.x,bounds.position.y,bounds.size.x,bounds.size.y));
                                if ui.add_enabled(tilemap.chunks.is_empty(), egui::Button::new("Compress bounds")).clicked() {
                                    let _=tilemap.compress_bounds();
                                }
                                ui.add(egui::DragValue::new(&mut tilemap.shader_user_value).prefix("Shader user value "));
                                if ui.button("Open Tile Palette").clicked() {
                                    self.show_panel(Panel::TilePalette);
                                }
                            });
                    }
                    if let Some(light) = &mut object.light {
                        egui::CollapsingHeader::new("Light 2D")
                            .default_open(true)
                            .show(ui, |ui| {
                                ui.checkbox(&mut light.global, "Global light");
                                let mut settings=object.light_targets.clone().unwrap_or_default();
                                let before=settings.clone();
                                let mut restrict=settings.layers.is_some();
                                if ui.checkbox(&mut restrict,"Restrict sorting layers").changed(){
                                    settings.layers=restrict.then(||[0].into_iter().collect());
                                    settings.project_layers.clear();
                                }
                                if settings.layers.is_some() {
                                    ui.menu_button("Project sorting layers", |ui| {
                                        match crate::sorting_layers::SortingLayers2D::load(self.project_asset_root()) {
                                            Ok(registry) => {
                                                settings.refresh_project_layers(&registry);
                                                for layer in registry.layers() {
                                                    let mut selected = settings.layers.as_ref().is_some_and(|s| s.contains(&layer.value));
                                                    if ui.checkbox(&mut selected, &layer.name).changed() {
                                                        if selected { settings.add_project_layer(&registry,layer.id); }
                                                        else { settings.remove_project_layer(&registry,layer.id); }
                                                    }
                                                }
                                            }
                                            Err(error) => { ui.label(error.to_string()); }
                                        }
                                    });
                                    let key=ui.id().with("receiver_layer");
                                    let mut selected=ui.data(|d|d.get_temp::<i16>(key).unwrap_or_default());
                                    ui.horizontal(|ui|{
                                        ui.add(egui::DragValue::new(&mut selected).prefix("Layer "));
                                        if ui.button("Add").clicked(){settings.add_target_sorting_layer(selected);}
                                        if ui.button("Remove").clicked(){settings.remove_target_sorting_layer(selected);}
                                    });
                                    ui.data_mut(|d|d.insert_temp(key,selected));
                                    if let Some(layers)=&settings.layers {ui.label(format!("Target layers: {layers:?}"));}
                                }
                                if settings.path.is_empty(){
                                    if ui.button("Add light boundary").clicked(){
                                        settings.path=vec![glam::Vec2::new(-1.,-1.),glam::Vec2::new(1.,-1.),glam::Vec2::ONE,glam::Vec2::new(-1.,1.)];
                                    }
                                }else{
                                    let mut freeform = settings.freeform_falloff.is_some();
                                    if ui.checkbox(&mut freeform, "Freeform light").changed() {
                                        settings.freeform_falloff = freeform.then_some(0.5);
                                    }
                                    if let Some(distance) = &mut settings.freeform_falloff {
                                        ui.add(egui::DragValue::new(distance).range(0.0..=10000.).speed(0.05).prefix("Edge falloff "));
                                    }
                                    let mut path=settings.path.clone();
                                    let mut remove=None;
                                    for (i,p) in path.iter_mut().enumerate(){
                                        ui.push_id(i,|ui|{
                                            vector2(ui,p,-10000.0..=10000.0);
                                            if ui.small_button("Remove vertex").clicked(){remove=Some(i);}
                                        });
                                    }
                                    if let Some(i)=remove{path.remove(i);}
                                    if ui.button("Split closing edge").clicked(){
                                        path.push((path[0]+path[path.len()-1])*0.5);
                                    }
                                    if ui.button("Clear boundary").clicked(){path.clear();}
                                    if path!=settings.path{let _=settings.set_shape_path(path);}
                                }
                                if settings!=before{
                                    object.light_targets=(settings.layers.is_some()||!settings.path.is_empty()).then_some(settings);
                                }
                                ui.horizontal(|ui| {
                                    ui.label("Color");
                                    ui.color_edit_button_rgb(&mut light.color);
                                });
                                ui.add(
                                    egui::DragValue::new(&mut light.intensity)
                                        .speed(0.01)
                                        .range(0.0..=16.0)
                                        .prefix("Intensity "),
                                );
                                if !light.global {
                                    ui.add(
                                        egui::DragValue::new(&mut light.radius)
                                            .speed(0.05)
                                            .range(0.01..=500.)
                                            .prefix("Radius "),
                                    );
                                }
                            });
                    }
                    if object.animator.is_some() || object.animation.is_some() {
                        egui::CollapsingHeader::new("Animator").show(ui, |ui| {
                            if let Some(animator) = &object.animator {
                                ui.label(format!("Start: {} · {} clips", animator.start_clip, animator.clips.len()));
                            } else {
                                ui.label("1 clip · Default");
                            }
                            ui.horizontal_wrapped(|ui| {
                                if ui.button("Open Animator").clicked() {
                                    self.show_panel(Panel::Animator);
                                }
                                if ui.button("Edit Frames").clicked() {
                                    self.show_panel(Panel::Animation);
                                }
                                if ui.button("Parameters").clicked() {
                                    self.show_panel(Panel::AnimatorParameter);
                                }
                            });
                        });
                    }
                    self.sprite_library_fields(ui, index, object);
                    self.rigidbody_fields(ui, object);
                    collider_fields(ui, object);
                    rounded_collider_fields(ui, object);
                    path_collider_fields(ui, object);
                    if object.has_collision_geometry() || object.trigger_zone {
                        ui.checkbox(&mut object.trigger_zone, "Is Trigger")
                            .on_hover_text("Use this object's colliders as a trigger zone.");
                    }
                    if let Some(effector) = &mut object.platform_effector {
                        egui::CollapsingHeader::new("Platform Effector 2D")
                            .default_open(true)
                            .show(ui, |ui| {
                                ui.checkbox(&mut effector.one_way, "Use One Way");
                                ui.small("Box and Edge colliders support objects moving down onto their upper side.");
                                if object.collider.is_none() && object.edge_collider.is_none() {
                                    ui.label("Attach a Box or Edge Collider 2D to use this effector.");
                                }
                            });
                    }
                    ui.separator();
                    ui.horizontal(|ui| {
                        duplicate = ui.button("Duplicate").clicked();
                        delete = ui.button("Delete").clicked();
                    });
                });
                if ui.button("Frame Selected   F").clicked() {
                    self.focus_selection();
                }
            });
        if self.document.scene.objects[index] != draft {
            let mut next = self.document.scene.clone();
            let before = next.objects[index].transform;
            next.objects[index] = draft;
            next.move_children(index, before);
            *changed |= self.apply_edit(next);
        }
        if let Some(source) = reveal_prefab {
            if let Err(error) = self.reveal_prefab_source(source) {
                self.report(Err(error), "");
            }
        }
        if revert_prefab {
            match self.revert_prefab_instance(index) {
                Ok(edit) => *changed |= edit,
                Err(error) => self.report(Err(error), ""),
            }
        }
        if refresh_prefab {
            match self.refresh_prefab_instance(index) {
                Ok(edit) => *changed |= edit,
                Err(error) => self.report(Err(error), ""),
            }
        }
        if update_prefab {
            if let Err(error) = self.prepare_prefab_update(index) {
                self.report(Err(error), "");
            }
        }
        if duplicate {
            *changed |= self.duplicate();
        }
        if delete {
            *changed |= self.delete();
        }
    }
}

impl Editor {
    fn rust_script_fields(&mut self, ui: &mut egui::Ui, object: &mut SceneObject) {
        let root = self.project_asset_root();
        let scripts: Vec<_> = self
            .workspace
            .tree
            .values()
            .flatten()
            .filter(|asset| !asset.directory)
            .filter_map(|asset| crate::assets::relative_asset_path(root, &asset.path).ok())
            .filter(|path| crate::scripting::valid_script(path))
            .collect();
        let mut open = None;
        egui::CollapsingHeader::new("Scripts").show(ui, |ui| {
            ui.menu_button("Attach Script", |ui| {
                if scripts.is_empty() {
                    ui.weak("Create a Rust script in Project first.");
                }
                egui::ScrollArea::vertical()
                    .max_height(240.0)
                    .show(ui, |ui| {
                        for script in scripts {
                            if ui
                                .add_enabled(
                                    !object.rust_scripts.contains(&script),
                                    egui::Button::new(&script),
                                )
                                .clicked()
                            {
                                object.rust_scripts.push(script);
                                ui.close_menu();
                            }
                        }
                    });
            });
            object.rust_scripts.retain(|script| {
                ui.horizontal_wrapped(|ui| {
                    ui.label(script);
                    if ui.small_button("Edit").clicked() {
                        open = Some(root.join(script));
                    }
                    !ui.small_button("Remove").clicked()
                })
                .inner
            });
        });
        if let Some(path) = open {
            // Use the same document tabs and unsaved-change handling as Project.
            let result = self.open_script(&path);
            self.report(result, "Opened script");
        }
    }
}

fn transform_fields(ui: &mut egui::Ui, object: &mut SceneObject) {
    egui::CollapsingHeader::new("Transform")
        .default_open(true)
        .show(ui, |ui| {
            ui.label("Position");
            position_fields(ui, &mut object.transform.position);
            let mut angle = object
                .transform
                .rotation
                .to_euler(glam::EulerRot::XYZ)
                .2
                .to_degrees();
            if ui
                .add(
                    egui::DragValue::new(&mut angle)
                        .speed(0.5)
                        .prefix("Rotation Z   ")
                        .suffix("°"),
                )
                .changed()
            {
                object.transform.rotation = Quat::from_rotation_z(angle.to_radians());
            }
            ui.label("Scale");
            live_vector(ui, &mut object.transform.scale.as_mut()[..2], 0.01..=100.0);
        });
    ui.separator();
}

impl Editor {
    fn rigidbody_fields(&self, ui: &mut egui::Ui, object: &mut SceneObject) {
        use crate::components::BodyType2D;
        if let Some(body) = &mut object.body {
            egui::CollapsingHeader::new("Rigidbody 2D")
                .default_open(true)
                .show(ui, |ui| {
                    egui::ComboBox::from_id_salt("body_type")
                        .selected_text(format!("{:?}", body.body_type))
                        .show_ui(ui, |ui| {
                            for mode in [
                                BodyType2D::Static,
                                BodyType2D::Kinematic,
                                BodyType2D::Dynamic,
                            ] {
                                ui.selectable_value(&mut body.body_type, mode, format!("{mode:?}"));
                            }
                        });
                    ui.label("Initial velocity");
                    vector2(ui, &mut body.initial_velocity, -1000.0..=1000.0);
                    ui.add(
                        egui::DragValue::new(&mut body.mass)
                            .range(0.01..=1_000.)
                            .prefix("Mass "),
                    );
                    ui.add(
                        egui::DragValue::new(&mut body.gravity_scale)
                            .range(-100.0..=100.)
                            .prefix("Gravity scale "),
                    );
                });
        }
        if object.has_collision_geometry() || object.body.is_some() {
            egui::CollapsingHeader::new("Collision settings").show(ui, |ui| {
                let mut settings = object.collision_settings.unwrap_or_default();
                ui.add(
                    egui::DragValue::new(&mut settings.layer)
                        .range(0..=31)
                        .prefix("Layer "),
                );
                super::object_component_fields::layer_mask(
                    ui,
                    "Collision mask",
                    &mut settings.mask,
                );
                ui.add(egui::DragValue::new(&mut settings.group_index).prefix("Contact group "))
                    .on_hover_text("Equal positive groups always pass the mask test. Equal negative groups never pass.");
                self.material_reference(
                    ui,
                    "Physics material",
                    "Local coefficients",
                    crate::physics::PhysicsMaterial2D::EXTENSION,
                    &mut object.physics_material,
                );
                ui.add_enabled_ui(object.physics_material.is_empty(), |ui| {
                    ui.add(egui::Slider::new(&mut settings.friction, 0.0..=1.0).text("Friction"));
                    ui.add(
                        egui::Slider::new(&mut settings.restitution, 0.0..=1.0).text("Restitution"),
                    );
                });
                ui.checkbox(
                    &mut settings.follow_rotation,
                    "Rotate primitive colliders with Transform",
                );
                if object.body.is_some() {
                    ui.checkbox(&mut settings.lock_rotation, "Lock Z rotation");
                    ui.add_enabled_ui(!settings.lock_rotation, |ui| {
                        ui.add(
                            egui::DragValue::new(&mut settings.initial_angular_velocity)
                                .range(-1000.0..=1000.0)
                                .prefix("Angular velocity ")
                                .suffix(" rad/s"),
                        );
                        ui.add(
                            egui::DragValue::new(&mut settings.angular_damping)
                                .range(0.0..=100.0)
                                .prefix("Angular damping "),
                        );
                    });
                }
                object.collision_settings = (settings != Default::default()).then_some(settings);
            });
        }
        if let Some(force) = &mut object.force {
            egui::CollapsingHeader::new("Constant Force 2D")
                .default_open(true)
                .show(ui, |ui| {
                    vector2(ui, &mut force.force, -10000.0..=10000.);
                });
        }
    }

    fn material_reference(
        &self,
        ui: &mut egui::Ui,
        label: &str,
        default: &str,
        suffix: &str,
        value: &mut String,
    ) {
        egui::ComboBox::from_label(label)
            .selected_text(if value.is_empty() {
                default
            } else {
                value.as_str()
            })
            .show_ui(ui, |ui| {
                ui.selectable_value(value, String::new(), default);
                let root = self.project_asset_root();
                for asset in self.workspace.tree.values().flatten().filter(|asset| {
                    !asset.directory
                        && asset
                            .path
                            .extension()
                            .is_some_and(|extension| extension.eq_ignore_ascii_case(suffix))
                }) {
                    if let Ok(path) = crate::assets::relative_asset_path(root, &asset.path) {
                        ui.selectable_value(value, path.clone(), path);
                    }
                }
            });
    }

    fn material_fields(
        &self,
        ui: &mut egui::Ui,
        material: &mut crate::render_components::SpriteMaterial2D,
    ) {
        ui.checkbox(&mut material.unlit, "Unlit");
        ui.checkbox(
            &mut material.use_polygon_mesh,
            "Use Polygon Collider as sprite outline",
        );
        self.material_reference(ui, "Normal map", "Flat", "png", &mut material.normal_map);
        self.material_reference(ui, "Shader", "Default", "wgsl", &mut material.shader);
    }

    fn sprite_material_asset(&mut self, ui: &mut egui::Ui, path: &Path) {
        use crate::render_components::SpriteMaterial2D;
        let root = self.project_asset_root().to_owned();
        if ui.small_button("Reload material").clicked() {
            self.workspace.material_editor = None;
            self.workspace.reload_sprite_images = true;
        }
        let material = match self.workspace.material_editor.as_ref() {
            Some((file, material)) if file == path => Ok(material.clone()),
            _ => crate::assets::relative_asset_path(&root, path)
                .and_then(|asset| SpriteMaterial2D::load_asset(&root, &asset)),
        };
        let material = match material {
            Ok(material) => material,
            Err(error) => {
                ui.colored_label(Color32::LIGHT_RED, format!("{error:#}"));
                return;
            }
        };
        let mut edited = material.clone();
        ui.add_enabled_ui(!self.workspace.playing, |ui| {
            self.material_fields(ui, &mut edited)
        });
        if edited != material {
            let result = write_material_asset(&root, path, &edited);
            if result.is_ok() {
                self.workspace.reload_sprite_images = true;
            } else {
                edited = material;
            }
            self.report(result, "Saved shared sprite material");
        }
        self.workspace.material_editor = Some((path.to_owned(), edited));
    }

    fn physics_material_asset(&mut self, ui: &mut egui::Ui, path: &Path) {
        use crate::physics::PhysicsMaterial2D;
        let root = self.project_asset_root().to_owned();
        if ui.small_button("Reload material").clicked() {
            self.workspace.physics_material_editor = None;
            self.workspace.reload_sprite_images = true;
        }
        let mut material = match self.workspace.physics_material_editor.as_ref() {
            Some((file, material)) if file == path => Ok(*material),
            _ => crate::assets::relative_asset_path(&root, path)
                .and_then(|asset| PhysicsMaterial2D::load(&root, &asset)),
        };
        let material = match &mut material {
            Ok(material) => material,
            Err(error) => {
                ui.colored_label(Color32::LIGHT_RED, format!("{error:#}"));
                return;
            }
        };
        let original = *material;
        ui.add_enabled_ui(!self.workspace.playing, |ui| {
            for (label, setting) in [
                ("Friction combine", &mut material.friction_combine),
                ("Bounce combine", &mut material.bounce_combine),
            ] {
                egui::ComboBox::from_label(label)
                    .selected_text(setting.map_or_else(|| "Default".into(), |m| format!("{m:?}")))
                    .show_ui(ui, |ui| {
                        ui.selectable_value(setting, None, "Default");
                        for mode in crate::physics::MaterialCombine2D::ALL {
                            ui.selectable_value(setting, Some(mode), format!("{mode:?}"));
                        }
                    });
            }
            ui.add(egui::Slider::new(&mut material.friction, 0.0..=1.0).text("Friction"));
            ui.add(egui::Slider::new(&mut material.restitution, 0.0..=1.0).text("Restitution"));
        });
        if *material != original {
            let result = write_material_asset(&root, path, material);
            if result.is_ok() {
                self.workspace.reload_sprite_images = true;
            } else {
                *material = original;
            }
            self.report(result, "Saved physics material");
        }
        self.workspace.physics_material_editor = Some((path.to_owned(), *material));
    }

    fn sprite_fields(&mut self, ui: &mut egui::Ui, object: &mut SceneObject) {
        egui::CollapsingHeader::new("Sprite Renderer")
            .default_open(true)
            .show(ui, |ui| {
                self.sprite_image_field(ui, object);
                let mut material = object.material.clone().unwrap_or_default();
                egui::CollapsingHeader::new("Material").show(ui, |ui| {
                    self.material_reference(
                        ui,
                        "Shared material",
                        "Local material",
                        "rfmaterial",
                        &mut material.asset,
                    );
                    if material.asset.is_empty() {
                        self.material_fields(ui, &mut material);
                    } else {
                        ui.weak("Edit the shared material by selecting its file in Project.");
                    }
                });
                object.material = (material != Default::default()).then_some(material);
                ui.label("Size");
                vector2(ui, &mut object.sprite.size, 0.01..=100.0);
                ui.label("Pivot (0–1 from bottom-left)");
                vector2(ui, &mut object.sprite.pivot, 0.0..=1.0);
                let mut sliced = object.sprite.nine_slice.is_some();
                if ui.checkbox(&mut sliced, "Nine-Slice").changed() {
                    object.sprite.nine_slice = sliced.then_some(crate::components::SpriteSlice2D {
                        reference_size: object.sprite.size,
                        borders: [0.0; 4],
                    });
                }
                if let Some(slice) = &mut object.sprite.nine_slice {
                    if ui.small_button("Use current size as reference").clicked() {
                        slice.reference_size = object.sprite.size;
                    }
                    let reference = [
                        slice.reference_size.x,
                        slice.reference_size.x,
                        slice.reference_size.y,
                        slice.reference_size.y,
                    ];
                    for (index, name) in ["Left", "Right", "Bottom", "Top"].into_iter().enumerate()
                    {
                        let available = (reference[index] - slice.borders[index ^ 1]).max(0.0);
                        ui.add(
                            egui::DragValue::new(&mut slice.borders[index])
                                .range(0.0..=available)
                                .prefix(format!("{name} "))
                                .speed(0.01),
                        );
                    }
                }
                let mut tint = object.sprite.tint;
                ui.horizontal(|ui| {
                    ui.label("Color");
                    if ui.color_edit_button_rgba_unmultiplied(&mut tint).changed() {
                        object.sprite.tint = tint;
                    }
                });
                ui.checkbox(&mut object.sprite.flip_x, "Flip X");
                ui.label("Texture UV rectangle");
                for (index, label) in ["U min", "V min", "U max", "V max"].iter().enumerate() {
                    ui.add(
                        egui::DragValue::new(&mut object.sprite.uv[index])
                            .speed(0.005)
                            .range(0.0..=1.0)
                            .prefix(format!("{label}  ")),
                    );
                }
            });
    }
}

fn collider_fields(ui: &mut egui::Ui, object: &mut SceneObject) {
    if let Some(collider) = &mut object.collider {
        ui.separator();
        egui::CollapsingHeader::new("Box Collider 2D")
            .default_open(true)
            .show(ui, |ui| {
                ui.label("Half extents (world units)");
                vector2(ui, &mut collider.half_extents, 0.01..=1000.0);
                if ui.button("Fit to sprite").clicked() {
                    collider.half_extents =
                        object.sprite.size * object.transform.scale.truncate().abs() * 0.5;
                }
                ui.small("Size is in world units. Enable collider rotation in Collision settings.");
            });
    }
}

fn rounded_collider_fields(ui: &mut egui::Ui, object: &mut SceneObject) {
    use crate::components::CapsuleDirection2D;
    if let Some(circle) = &mut object.circle_collider {
        egui::CollapsingHeader::new("Circle Collider 2D")
            .default_open(true)
            .show(ui, |ui| {
                ui.add(
                    egui::DragValue::new(&mut circle.radius)
                        .range(0.01..=1000.0)
                        .prefix("Radius "),
                );
                ui.label("Offset (world units)");
                vector2(ui, &mut circle.offset, -1000.0..=1000.0);
            });
    }
    if let Some(capsule) = &mut object.capsule_collider {
        egui::CollapsingHeader::new("Capsule Collider 2D")
            .default_open(true)
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.selectable_value(
                        &mut capsule.direction,
                        CapsuleDirection2D::Vertical,
                        "Vertical",
                    );
                    ui.selectable_value(
                        &mut capsule.direction,
                        CapsuleDirection2D::Horizontal,
                        "Horizontal",
                    );
                });
                ui.add(
                    egui::DragValue::new(&mut capsule.radius)
                        .range(0.01..=1000.0)
                        .prefix("Radius "),
                );
                let mut length = (capsule.half_segment + capsule.radius) * 2.0;
                if ui
                    .add(
                        egui::DragValue::new(&mut length)
                            .range(capsule.radius * 2.0..=4000.0)
                            .prefix("Total length "),
                    )
                    .changed()
                {
                    capsule.half_segment = (length * 0.5 - capsule.radius).max(0.0);
                }
                ui.label("Offset (world units)");
                vector2(ui, &mut capsule.offset, -1000.0..=1000.0);
            });
    }
}

fn path_collider_fields(ui: &mut egui::Ui, object: &mut SceneObject) {
    if let Some(polygon) = &mut object.polygon_collider {
        egui::CollapsingHeader::new("Polygon Collider 2D")
            .default_open(true)
            .show(ui, |ui| {
                ui.small("Local points in perimeter order. Keep edges from crossing.");
                let mut remove=None;
                if !polygon.no_paths {
                    for (i,path) in std::iter::once(&mut polygon.points).chain(&mut polygon.extra_paths).enumerate() {
                        ui.push_id(i,|ui|{
                            ui.label(format!("Path {}",i+1));
                            collider_points(ui,path,true);
                            if ui.small_button("Remove path").clicked(){remove=Some(i);}
                        });
                    }
                }
                if let Some(i)=remove {
                    if i==0 && polygon.extra_paths.is_empty(){polygon.set_path_count(0);}
                    else if i==0 {polygon.points=polygon.extra_paths.remove(0);}
                    else {polygon.extra_paths.remove(i-1);}
                }
                if ui.button("Add path").clicked(){
                    let p=vec![Vec2::new(-0.25,-0.25),Vec2::new(0.25,-0.25),Vec2::new(0.,0.25)];
                    if polygon.no_paths {polygon.no_paths=false;polygon.points=p;}else{polygon.extra_paths.push(p);}
                }
            });
    }
    if let Some(edge) = &mut object.edge_collider {
        egui::CollapsingHeader::new("Edge Collider 2D")
            .default_open(true)
            .show(ui, |ui| {
                ui.small("Local points in order from one end to the other.");
                ui.add(egui::DragValue::new(&mut edge.radius).prefix("Edge radius ").speed(0.01).range(0.0..=f32::MAX));
                collider_points(ui, &mut edge.points, false);
            });
    }
}

fn collider_points(ui: &mut egui::Ui, points: &mut Vec<Vec2>, closed: bool) {
    let min = if closed { 3 } else { 2 };
    let count = points.len();
    let mut insert_after = None;
    let mut remove = None;
    for (index, point) in points.iter_mut().enumerate() {
        ui.push_id(index, |ui| {
            ui.horizontal_wrapped(|ui| {
                ui.label(format!("{}", index + 1));
                vector2(ui, point, -10_000.0..=10_000.0);
                if ui
                    .add_enabled(
                        !closed || count < crate::components::COLLIDER_POINT_LIMIT,
                        egui::Button::new("+").small(),
                    )
                    .on_hover_text("Insert a point after this one")
                    .clicked()
                {
                    insert_after = Some(index);
                }
                if ui
                    .add_enabled(count > min, egui::Button::new("Remove point").small())
                    .clicked()
                {
                    remove = Some(index);
                }
            });
        });
    }
    if let Some(index) = remove {
        points.remove(index);
    } else if let Some(index) = insert_after {
        let current = points[index];
        let next = if let Some(&next) = points.get(index + 1) {
            current.lerp(next, 0.5)
        } else if closed {
            current.lerp(points[0], 0.5)
        } else {
            current + (current - points[index - 1]) * 0.5
        };
        points.insert(index + 1, next);
    }
}

fn write_material_asset(root: &Path, path: &Path, material: &impl serde::Serialize) -> Result<()> {
    use std::io::Write;
    let root = root.canonicalize()?;
    let target = path.canonicalize()?;
    anyhow::ensure!(
        target.starts_with(&root) && target.is_file(),
        "Choose a material inside Assets"
    );
    let mut file = tempfile::NamedTempFile::new_in(target.parent().unwrap_or(&root))?;
    write!(
        file,
        "{}",
        ron::ser::to_string_pretty(material, Default::default())?
    )?;
    file.persist(target)?;
    Ok(())
}

fn position_fields(ui: &mut egui::Ui, position: &mut Vec3) {
    live_vector(ui, &mut position.as_mut()[..2], -10_000.0..=10_000.0);
    ui.add(
        egui::DragValue::new(&mut position.z)
            .prefix("Layer depth ")
            .range(-10_000.0..=10_000.0)
            .clamp_existing_to_range(false)
            .speed(0.1),
    );
}

fn live_vector(ui: &mut egui::Ui, values: &mut [f32], range: std::ops::RangeInclusive<f32>) {
    ui.horizontal_wrapped(|ui| {
        for (value, axis) in values.iter_mut().zip(["X ", "Y ", "Z "]) {
            ui.add(
                egui::DragValue::new(value)
                    .prefix(axis)
                    .range(range.clone())
                    .clamp_existing_to_range(false)
                    .speed(0.1),
            );
        }
    });
}

#[cfg(test)]
mod runtime_tests {
    use super::*;

    #[test]
    fn runtime_inspector_edits_registered_components_and_respects_network_authority() -> Result<()>
    {
        struct Health(u8);
        let mut world = hecs::World::new();
        let transform = Transform {
            scale: Vec3::new(-1.0, 1.0, 1.0),
            ..Default::default()
        };
        let local = world.spawn((Health(100), transform));
        let remote = world.spawn((Health(100), crate::network::RemoteAuthority2D));
        let mut editor = Editor::new(Scene { objects: vec![] }, "unused.ron");
        editor.register_runtime_inspector::<Health>("Health", |ui, value| {
            ui.label("Author debug callback");
            value.0 = 70;
        });
        let context = egui::Context::default();
        let _ = context.run(Default::default(), |ctx| {
            egui::CentralPanel::default().show(ctx, |ui| {
                editor.runtime_inspector(ui, &world, local);
                editor.runtime_inspector(ui, &world, remote);
            });
        });
        assert_eq!(world.get::<&Health>(local)?.0, 70);
        assert_eq!(world.get::<&Health>(remote)?.0, 100);
        assert_eq!(*world.get::<&Transform>(local)?, transform);
        assert!(!editor.document.dirty());
        Ok(())
    }
}
