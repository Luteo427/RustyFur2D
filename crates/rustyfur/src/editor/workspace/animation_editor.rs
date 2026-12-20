use super::*;
use crate::{
    animation::{
        AnimationClip2D, AnimationEvent2D, AnimationEventOccurrence2D, AnimationPlayer2D,
        Animator2D, Playback2D,
    },
    components::Animation,
    scene::ObjectKind,
};

pub(super) fn controller(object: &SceneObject) -> Option<Animator2D> {
    object
        .animator
        .clone()
        .or_else(|| object.animation.clone().map(Animator2D::from_clip))
}

fn initial_clip(uv: [f32; 4]) -> Animation {
    Animation::new(vec![uv], 0.12).expect("Valid animation frame interval")
}

impl Editor {
    /// Resolve editor-owned sprites and sample the current skin pose without
    /// advancing animation time or changing unrelated gameplay entities.
    pub fn on_preview_update(&mut self, world: &mut hecs::World) {
        use crate::sprite_library::SpriteResolver2D;
        self.preview_vertices.clear();
        if self.workspace.playing {return;}
        let registered: std::collections::HashSet<_> = self.preview_entities.iter().copied()
            .filter(|&e|world.entity(e).is_ok_and(|v|!v.has::<crate::motion::InactiveSceneObject>()))
            .collect();
        for &e in &self.preview_entities {
            if registered.contains(&e) && world.entity(e).is_ok_and(|v|v.has::<SpriteResolver2D>()) {
                SpriteResolver2D::resolve(world,e);
            }
        }
        crate::rig2d::update_ik_filtered(world,|e|registered.contains(&e));
        for e in registered {
            if crate::rig2d::has_current_deformed_vertices(world,e) {
                if let Ok(vertices)=crate::rig2d::deformed_skin_positions(world,e) {
                    self.preview_vertices.insert(e,vertices);
                }
            }
        }
    }

    pub fn preview_skin_positions(&self, object:usize) -> Option<&[glam::Vec3]> {
        self.preview_vertices.get(self.preview_entities.get(object)?).map(Vec::as_slice)
    }

    pub fn record_animation_event(
        &mut self,
        entity: hecs::Entity,
        name: Option<&str>,
        event: &AnimationEventOccurrence2D,
    ) {
        let label = name.map_or_else(|| format!("{entity:?}"), str::to_owned);
        let payload = if event.event.payload.is_empty() {
            String::new()
        } else {
            format!(" ({})", event.event.payload)
        };
        if self.workspace.animation_events.len() == 64 {
            self.workspace.animation_events.pop_front();
        }
        self.workspace.animation_events.push_back(format!(
            "{label} · {} · Frame {} · {}{payload}",
            event.clip,
            event.event.frame + 1,
            event.event.name,
        ));
    }

    fn animation_event_history(&mut self, ui: &mut egui::Ui) {
        egui::CollapsingHeader::new("Recent animation events")
            .default_open(true)
            .show(ui, |ui| {
                if self.workspace.animation_events.is_empty() {
                    ui.label("Frame events appear here in Play Mode.");
                    return;
                }
                if ui.small_button("Clear events").clicked() {
                    self.workspace.animation_events.clear();
                }
                egui::ScrollArea::vertical()
                    .id_salt("animation_event_history")
                    .max_height(150.0)
                    .show(ui, |ui| {
                        for event in self.workspace.animation_events.iter().rev() {
                            ui.label(event);
                        }
                    });
            });
    }

    pub(super) fn clip_panel(
        &mut self,
        ui: &mut egui::Ui,
        changed: &mut bool,
        world: &hecs::World,
        frames: bool,
    ) {
        self.animation_preview_requested = !self.workspace.playing;
        if frames && (self.workspace.playing || !self.workspace.animation_events.is_empty()) {
            self.animation_event_history(ui);
        }
        let Some(index) = self
            .selected
            .filter(|_| self.workspace.selected_asset.is_none())
        else {
            ui.label("Select a sprite in Hierarchy.");
            return;
        };
        let object = &self.document.scene.objects[index];
        if object.kind != ObjectKind::Sprite {
            ui.label("Select a sprite to edit its animation.");
            return;
        }
        ui.strong(&object.name);
        if self.workspace.playing {
            if let Some(entity) = self.preview_entities.get(index) {
                if let (Ok(animator), Ok(player)) = (
                    world.get::<&Animator2D>(*entity),
                    world.get::<&AnimationPlayer2D>(*entity),
                ) {
                    ui.label(format!("Current clip: {}", player.current_clip(&animator)));
                    if player.is_finished() {
                        ui.label("Holding last frame");
                    }
                }
            }
            ui.weak("Stop Play Mode to edit clips.");
            return;
        }
        let uv = object.sprite.uv;
        let previous = controller(object);
        let Some(mut animator) = previous.clone() else {
            if ui.button("Create animation clip").clicked() {
                *changed |=
                    self.edit_animator(index, Some(Animator2D::from_clip(initial_clip(uv))));
            }
            return;
        };

        let mut selected = self.animation_clip(index, &animator);
        egui::ComboBox::from_id_salt(("animation_clip", frames))
            .selected_text(&animator.clips[selected].name)
            .show_ui(ui, |ui| {
                for (i, clip) in animator.clips.iter().enumerate() {
                    ui.selectable_value(&mut selected, i, &clip.name);
                }
            });

        if frames {
            ui.horizontal(|ui| {
                ui.selectable_value(&mut self.workspace.show_animation_events, false, "Frames");
                ui.selectable_value(&mut self.workspace.show_animation_events, true, "Events");
            });
            if self.workspace.show_animation_events {
                let clip_name = animator.clips[selected].name.clone();
                ui.push_id((index, clip_name), |ui| {
                    event_fields(ui, &mut animator.clips[selected]);
                });
            } else {
                frame_fields(ui, &mut animator.clips[selected], uv);
            }
        } else {
            ui.horizontal_wrapped(|ui| {
                if ui.button("New clip").clicked() {
                    let mut number = animator.clips.len() + 1;
                    while animator.clip_index(&format!("Clip {number}")).is_some() {
                        number += 1;
                    }
                    animator.clips.push(AnimationClip2D {
                        sprite_curve_cleared: false,
                        properties: vec![],
                        name: format!("Clip {number}"),
                        animation: initial_clip(uv),
                        playback: Playback2D::Loop,
                        on_complete: None,
                        events: vec![],
                        bones: vec![],
                        blend: None,
                    });
                    selected = animator.clips.len() - 1;
                }
                if ui
                    .add_enabled(animator.clips.len() > 1, egui::Button::new("Remove clip"))
                    .clicked()
                {
                    animator.remove_clip(selected);
                    selected = selected.min(animator.clips.len() - 1);
                }
                if ui.button("Edit frames").clicked() {
                    self.show_panel(Panel::Animation);
                }
                if ui.button("Parameters").clicked() {
                    self.show_panel(Panel::AnimatorParameter);
                }
            });

            let name = animator.clips[selected].name.clone();
            let rename_id = ui.id().with(("rename_clip", index, &name));
            let mut rename = ui
                .data_mut(|data| data.get_temp::<String>(rename_id))
                .unwrap_or(name);
            let rename_clicked = ui
                .horizontal(|ui| {
                    ui.add(egui::TextEdit::singleline(&mut rename).desired_width(125.0));
                    ui.button("Rename clip").clicked()
                })
                .inner;
            ui.data_mut(|data| data.insert_temp(rename_id, rename.clone()));
            if rename_clicked {
                if let Err(error) = animator.rename_clip(selected, &rename) {
                    self.report(Err(error), "");
                }
            }

            animator_fields(ui, &mut animator, selected);
            edit_state_tag(ui, &mut animator.state_tags, &animator.clips[selected].name);
            edit_state_speed(ui, &mut animator.state_speeds, &animator.clips[selected].name, &animator.parameters);
            super::animation_parameters::transition_fields(
                ui,
                &animator.clips,
                &animator.parameters,
                &mut animator.transitions,
                selected,
            );
            blend_tree_fields(ui, &mut animator, selected);
            animation_layers(ui, &mut animator, selected);
            bone_track_fields(ui, &mut animator.clips[selected]);
            if ui.button("Remove animator").clicked() {
                self.workspace.animation_selection = None;
                *changed |= self.edit_animator(index, None);
                return;
            }
        }

        self.workspace.animation_selection = Some((index, animator.clips[selected].name.clone()));
        if previous.as_ref() != Some(&animator) {
            *changed |= self.edit_animator(index, Some(animator));
        }
    }

    pub(super) fn append_animation_frame(&mut self, index: usize, uv: [f32; 4]) -> bool {
        let object = &self.document.scene.objects[index];
        let mut animator = controller(object)
            .unwrap_or_else(|| Animator2D::from_clip(initial_clip(object.sprite.uv)));
        let selected = self.animation_clip(index, &animator);
        animator.clips[selected].sprite_curve_cleared = false;
        animator.clips[selected].animation.push_frame(uv);
        self.edit_animator(index, Some(animator))
    }

    fn animation_clip(&self, index: usize, animator: &Animator2D) -> usize {
        self.workspace
            .animation_selection
            .as_ref()
            .filter(|(object, _)| *object == index)
            .and_then(|(_, name)| animator.clip_index(name))
            .or_else(|| animator.clip_index(&animator.start_clip))
            .unwrap_or(0)
    }

    pub(super) fn edit_animator(&mut self, index: usize, animator: Option<Animator2D>) -> bool {
        let mut next = self.document.scene.clone();
        next.objects[index].animation = None;
        next.objects[index].animator = animator;
        self.apply_edit(next)
    }
}

fn edit_state_tag(ui: &mut egui::Ui, tags: &mut std::collections::BTreeMap<String, String>, state: &str) {
    let mut tag = tags.get(state).cloned().unwrap_or_default();
    ui.horizontal(|ui| {
        ui.label(format!("Tag for {state}"));
        if ui.text_edit_singleline(&mut tag).changed() {
            if tag.is_empty() {
                tags.remove(state);
            } else {
                tags.insert(state.to_owned(), tag);
            }
        }
    });
}

fn edit_state_speed(
    ui: &mut egui::Ui,
    settings: &mut std::collections::BTreeMap<String, crate::animation::StateSpeed2D>,
    state: &str,
    parameters: &[crate::animation::AnimatorParameter2D],
) {
    use crate::animation::AnimatorParameterKind2D;
    let mut value = settings.get(state).cloned().unwrap_or_default();
    ui.horizontal(|ui| {
        ui.label("Speed");
        ui.add(egui::DragValue::new(&mut value.speed).speed(0.01));
        egui::ComboBox::from_label("Multiplier")
            .selected_text(value.parameter.as_deref().unwrap_or("None"))
            .show_ui(ui, |ui| {
                ui.selectable_value(&mut value.parameter, None, "None");
                for parameter in parameters {
                    if matches!(parameter.kind, AnimatorParameterKind2D::Float { .. }) {
                        ui.selectable_value(&mut value.parameter, Some(parameter.name.clone()), &parameter.name);
                    }
                }
            });
    });
    if value == Default::default() {
        settings.remove(state);
    } else {
        settings.insert(state.to_owned(), value);
    }
}

fn animation_layers(ui: &mut egui::Ui, animator: &mut Animator2D, selected: usize) {
    ui.collapsing("Animation layers", |ui| {
        if ui.small_button("Add layer").clicked() {
            let mut n = 1;
            while animator
                .layers
                .iter()
                .any(|l| l.name == format!("Layer {n}"))
            {
                n += 1;
            }
            animator.layers.push(crate::animation::AnimationLayer2D {
                transitions: vec![],
                sprite_frames: false,
                name: format!("Layer {n}"),
                clip: animator.start_clip.clone(),
                weight: 1.0,
                additive: false,
                state_speeds: Default::default(),
                state_tags: Default::default(),
                extended_bone_mask: Default::default(),
                bone_mask: 255,
            });
        }
        let mut move_up = None;
        let mut remove = None;
        for (index, layer) in animator.layers.iter_mut().enumerate() {
            ui.push_id(index, |ui| {
                ui.text_edit_singleline(&mut layer.name);
                egui::ComboBox::from_label("Clip")
                    .selected_text(&layer.clip)
                    .show_ui(ui, |ui| {
                        for clip in &animator.clips {
                            ui.selectable_value(&mut layer.clip, clip.name.clone(), &clip.name);
                        }
                    });
                edit_state_tag(ui, &mut layer.state_tags, &animator.clips[selected].name);
                edit_state_speed(ui, &mut layer.state_speeds, &animator.clips[selected].name, &animator.parameters);
                ui.label(format!(
                    "Transitions from {}",
                    animator.clips[selected].name
                ));
                super::animation_parameters::transition_fields(
                    ui,
                    &animator.clips,
                    &animator.parameters,
                    &mut layer.transitions,
                    selected,
                );
                ui.add(egui::Slider::new(&mut layer.weight, 0.0..=1.0).text("Weight"));
                ui.checkbox(&mut layer.additive, "Additive");
                ui.add_enabled_ui(!layer.additive, |ui| {
                    ui.checkbox(&mut layer.sprite_frames, "Override sprite frame")
                        .on_hover_text("Use this layer's clip at weight 0.5 or above");
                });
                ui.horizontal_wrapped(|ui| {
                    ui.label("Bones");
                    let indices:std::collections::BTreeSet<u16>=(0..8)
                        .chain(animator.clips.iter().flat_map(|clip|&clip.bones).filter_map(|track|u16::try_from(track.bone).ok()))
                        .chain(layer.extended_bone_mask.keys().copied()).collect();
                    for i in indices {
                        let mut on = layer.includes_bone(usize::from(i));
                        if ui.toggle_value(&mut on, i.to_string()).changed() {
                            layer.set_bone_included(i,on);
                        }
                    }
                });
                if ui
                    .add_enabled(index > 0, egui::Button::new("Move up"))
                    .clicked()
                {
                    move_up = Some(index);
                }
                if ui.small_button("Remove layer").clicked() {
                    remove = Some(index);
                }
            });
        }
        if let Some(i) = remove {
            animator.layers.remove(i);
        } else if let Some(i) = move_up {
            animator.layers.swap(i, i - 1);
        }
    });
}

fn blend_tree_fields(ui: &mut egui::Ui, animator: &mut Animator2D, selected: usize) {
    use crate::animation::{AnimatorParameterKind2D, BlendPoint2D, BlendTree2D};
    let parameters: Vec<_> = animator
        .parameters
        .iter()
        .filter(|parameter| {
            matches!(
                parameter.kind,
                AnimatorParameterKind2D::Float { .. } | AnimatorParameterKind2D::Integer { .. }
            )
        })
        .map(|parameter| parameter.name.clone())
        .collect();
    let names: Vec<_> = animator
        .clips
        .iter()
        .map(|clip| clip.name.clone())
        .collect();
    let current = &mut animator.clips[selected];
    egui::CollapsingHeader::new("Blend Tree").show(ui, |ui| {
        let mut enable = current.blend.is_some();
        if ui
            .add_enabled(
                !parameters.is_empty() && names.len() > 1,
                egui::Checkbox::new(&mut enable, "Blend sprites by numeric parameter"),
            )
            .changed()
        {
            let second = names
                .iter()
                .find(|name| **name != current.name)
                .unwrap_or(&current.name)
                .clone();
            current.blend = enable.then(|| BlendTree2D {
                plane: None,
                parameter: parameters[0].clone(),
                points: vec![
                    BlendPoint2D {
                        y: 0.0,
                        value: 0.0,
                        clip: current.name.clone(),
                    },
                    BlendPoint2D {
                        y: 0.0,
                        value: 1.0,
                        clip: second,
                    },
                ],
            });
        }
        let Some(tree) = &mut current.blend else {
            return;
        };
        egui::ComboBox::from_label("Blend parameter")
            .selected_text(&tree.parameter)
            .show_ui(ui, |ui| {
                for parameter in &parameters {
                    ui.selectable_value(&mut tree.parameter, parameter.clone(), parameter);
                }
            });
        let mut planar = tree.plane.is_some();
        if ui
            .add_enabled(
                parameters.len() > 1,
                egui::Checkbox::new(&mut planar, "2D Cartesian"),
            )
            .changed()
        {
            if planar {
                let y = parameters
                    .iter()
                    .find(|name| **name != tree.parameter)
                    .unwrap()
                    .clone();
                let mut third = tree.points[0].clone();
                third.y += 1.0;
                let third_index = tree.points.len();
                tree.points.push(third);
                tree.plane = Some(crate::animation::BlendPlane2D {
                    parameter_y: y,
                    triangles: vec![[0, 1, third_index]],
                });
            } else {
                tree.plane = None;
                tree.points.sort_by(|a, b| a.value.total_cmp(&b.value));
                tree.points.dedup_by(|a, b| a.value == b.value);
            }
        }
        if let Some(plane) = &mut tree.plane {
            egui::ComboBox::from_label("Y parameter")
                .selected_text(&plane.parameter_y)
                .show_ui(ui, |ui| {
                    for p in parameters.iter().filter(|p| **p != tree.parameter) {
                        ui.selectable_value(&mut plane.parameter_y, p.clone(), p);
                    }
                });
            let max = tree.points.len() - 1;
            let can_remove = plane.triangles.len() > 1;
            plane.triangles.retain_mut(|triangle| {
                ui.horizontal(|ui| {
                    ui.label("Triangle");
                    for i in triangle {
                        ui.add(egui::DragValue::new(i).range(0..=max));
                    }
                    !(can_remove && ui.small_button("Remove triangle").clicked())
                })
                .inner
            });
            if ui.small_button("Add triangle").clicked() {
                plane.triangles.push(plane.triangles[0]);
            }
        }
        if ui.small_button("Add blend point").clicked() {
            let end = tree.points.last().map_or(0.0, |point| point.value);
            tree.points.push(BlendPoint2D {
                y: 0.0,
                value: end + 1.0,
                clip: current.name.clone(),
            });
        }
        let count = tree.points.len();
        let mut remove = None;
        for (index, point) in tree.points.iter_mut().enumerate() {
            ui.push_id(index, |ui| {
                ui.horizontal_wrapped(|ui| {
                    ui.add(
                        egui::DragValue::new(&mut point.value)
                            .range(-1_000_000.0..=1_000_000.0)
                            .speed(0.01),
                    );
                    if tree.plane.is_some() {
                        ui.label(format!("Point {index} Y"));
                        ui.add(
                            egui::DragValue::new(&mut point.y)
                                .range(-1_000_000.0..=1_000_000.0)
                                .speed(0.01),
                        );
                    }
                    egui::ComboBox::from_id_salt("blend_clip")
                        .selected_text(&point.clip)
                        .show_ui(ui, |ui| {
                            for name in &names {
                                ui.selectable_value(&mut point.clip, name.clone(), name);
                            }
                        });
                    if ui
                        .add_enabled(
                            count > 2
                                && tree.plane.as_ref().is_none_or(|p| {
                                    !p.triangles.iter().any(|tri| tri.contains(&index))
                                }),
                            egui::Button::new("Remove").small(),
                        )
                        .clicked()
                    {
                        remove = Some(index);
                    }
                })
            });
        }
        if let Some(index) = remove {
            tree.points.remove(index);
            if let Some(plane) = &mut tree.plane {
                for i in plane.triangles.iter_mut().flatten() {
                    if *i > index {
                        *i -= 1;
                    }
                }
            }
        }
        if tree.plane.is_none() {
            tree.points.sort_by(|a, b| a.value.total_cmp(&b.value));
        }
    });
}

fn bone_track_fields(ui: &mut egui::Ui, clip: &mut AnimationClip2D) {
    use crate::animation::{BoneKey2D, BoneProperty2D, BoneTrack2D};
    egui::CollapsingHeader::new("Sprite Skin bone tracks").show(ui, |ui| {
        if ui.small_button("Add Bone Track").clicked() {
            clip.bones.push(BoneTrack2D {
                bone: 0,
                property: BoneProperty2D::Rotation,
                keys: vec![BoneKey2D {
                    seconds: 0.0,
                    value: 0.0,
                    ..Default::default()
                }],
            });
        }
        let mut index = 0;
        clip.bones.retain_mut(|track| {
            index += 1;
            ui.push_id(index, |ui| {
                let keep = ui
                    .horizontal_wrapped(|ui| {
                        ui.add(
                            egui::DragValue::new(&mut track.bone)
                                .range(0..=usize::from(u16::MAX))
                                .prefix("Bone index "),
                        );
                        egui::ComboBox::from_id_salt("bone_property")
                            .selected_text(format!("{:?}", track.property))
                            .show_ui(ui, |ui| {
                                for property in [
                                    BoneProperty2D::Rotation,
                                    BoneProperty2D::TranslationX,
                                    BoneProperty2D::TranslationY,
                                ] {
                                    ui.selectable_value(
                                        &mut track.property,
                                        property,
                                        format!("{property:?}"),
                                    );
                                }
                            });
                        if ui.small_button("Add Key").clicked() {
                            let mut key = track.keys.last().copied().unwrap_or(BoneKey2D {
                                seconds: 0.0,
                                value: 0.0,
                                ..Default::default()
                            });
                            key.seconds += 0.25;
                            track.keys.push(key);
                        }
                        !ui.small_button("Remove Track").clicked()
                    })
                    .inner;
                let mut key_index = 0;
                track.keys.retain_mut(|key| {
                    key_index += 1;
                    ui.push_id(key_index, |ui| {
                        ui.horizontal_wrapped(|ui| {
                            ui.add(
                                egui::DragValue::new(&mut key.seconds)
                                    .range(0.0..=3600.0)
                                    .suffix(" s")
                                    .speed(0.01),
                            );
                            ui.add(
                                egui::DragValue::new(&mut key.value)
                                    .range(-3600.0..=3600.0)
                                    .speed(0.025),
                            );
                            super::curve_editor::fields(ui, key);
                            !ui.small_button("×").clicked()
                        })
                        .inner
                    })
                    .inner
                });
                track.keys.sort_by(|a, b| a.seconds.total_cmp(&b.seconds));
                super::curve_editor::preview(ui, &track.keys);
                keep
            })
            .inner
        });
    });
}

fn animator_fields(ui: &mut egui::Ui, animator: &mut Animator2D, selected: usize) {
    let options: Vec<_> = animator
        .clips
        .iter()
        .map(|clip| clip.name.clone())
        .collect();
    ui.horizontal_wrapped(|ui| {
        ui.label("Start clip");
        egui::ComboBox::from_id_salt("animator_start_clip")
            .selected_text(&animator.start_clip)
            .show_ui(ui, |ui| {
                for name in &options {
                    ui.selectable_value(&mut animator.start_clip, name.clone(), name);
                }
            });
    });
    let clip = &mut animator.clips[selected];
    ui.horizontal(|ui| {
        ui.selectable_value(&mut clip.playback, Playback2D::Loop, "Loop");
        ui.selectable_value(&mut clip.playback, Playback2D::Once, "Once");
    });
    if clip.playback == Playback2D::Once {
        ui.horizontal_wrapped(|ui| {
            ui.label("On complete");
            egui::ComboBox::from_id_salt("animator_on_complete")
                .selected_text(clip.on_complete.as_deref().unwrap_or("Hold last frame"))
                .show_ui(ui, |ui| {
                    ui.selectable_value(&mut clip.on_complete, None, "Hold last frame");
                    for name in &options {
                        ui.selectable_value(&mut clip.on_complete, Some(name.clone()), name);
                    }
                });
        });
    }
    ui.label(format!(
        "{} frames / {:.2} s",
        clip.animation.frames.len(),
        clip.animation.frames.len() as f64 * f64::from(clip.animation.frame_seconds)
    ));
}

fn frame_fields(ui: &mut egui::Ui, clip: &mut AnimationClip2D, uv: [f32; 4]) {
    let mut enabled = !clip.sprite_curve_cleared;
    if ui.checkbox(&mut enabled, "Animate sprite frames").changed() {
        clip.sprite_curve_cleared = !enabled;
    }
    let animation = &mut clip.animation;
    ui.add(
        egui::DragValue::new(&mut animation.frame_seconds)
            .speed(0.01)
            .range(0.01..=60.0)
            .clamp_existing_to_range(false)
            .prefix("Seconds per frame "),
    );
    if ui.button("Add frame").clicked() {
        animation.push_frame(uv);
    }
    let mut remove = None;
    let mut swap = None;
    let count = animation.frames.len();
    egui::ScrollArea::vertical().show(ui, |ui| {
        for (index, frame) in animation.frames.iter_mut().enumerate() {
            ui.push_id(index, |ui| {
                ui.horizontal_wrapped(|ui| {
                    ui.label(format!("Frame {}", index + 1));
                    for (value, prefix) in frame
                        .iter_mut()
                        .zip(["U min ", "V min ", "U max ", "V max "])
                    {
                        ui.add(
                            egui::DragValue::new(value)
                                .speed(0.01)
                                .range(0.0..=1.0)
                                .prefix(prefix),
                        );
                    }
                    if ui
                        .add_enabled(index > 0, egui::Button::new("↑").small())
                        .clicked()
                    {
                        swap = Some((index, index - 1));
                    }
                    if ui
                        .add_enabled(index + 1 < count, egui::Button::new("↓").small())
                        .clicked()
                    {
                        swap = Some((index, index + 1));
                    }
                    if ui
                        .add_enabled(count > 1, egui::Button::new("Remove").small())
                        .clicked()
                    {
                        remove = Some(index);
                    }
                });
            });
        }
    });
    if let Some(index) = remove {
        clip.remove_frame(index);
    } else if let Some((a, b)) = swap {
        clip.swap_frames(a, b);
    }
}

fn event_fields(ui: &mut egui::Ui, clip: &mut AnimationClip2D) {
    let frames = clip.animation.frames.len();
    if ui.button("Add event").clicked() {
        clip.events.push(AnimationEvent2D {
            seconds: None,
            parameters: Default::default(),
            frame: 0,
            name: "Event".into(),
            payload: String::new(),
        });
    }
    let mut remove = None;
    egui::ScrollArea::vertical()
        .id_salt("animation_event_fields")
        .show(ui, |ui| {
            for (i, event) in clip.events.iter_mut().enumerate() {
                ui.push_id(i, |ui| {
                    ui.horizontal_wrapped(|ui| {
                        let mut timed = event.seconds.is_some();
                        if ui.checkbox(&mut timed, "Use seconds").changed() {
                            if let Some(time) = event.seconds {
                                event.frame = ((time / clip.animation.frame_seconds).round() as usize).min(frames - 1);
                            }
                            event.seconds = timed.then_some(event.frame as f32 * clip.animation.frame_seconds);
                        }
                        let mut frame = event.frame.saturating_add(1);
                        if let Some(time) = &mut event.seconds {
                            ui.add(egui::DragValue::new(time).speed(0.01).range(0.0..=f32::MAX).prefix("Time (s) "));
                        } else if ui
                            .add(
                                egui::DragValue::new(&mut frame)
                                    .range(1..=frames)
                                    .prefix("Frame "),
                            )
                            .changed()
                        {
                            event.frame = frame - 1;
                        }
                        let name_id = ui.id().with(("event_name", &event.name, event.frame));
                        let mut name = ui
                            .data_mut(|data| data.get_temp::<String>(name_id))
                            .unwrap_or_else(|| event.name.clone());
                        if ui
                            .add(
                                egui::TextEdit::singleline(&mut name)
                                    .hint_text("Event name")
                                    .desired_width(115.0),
                            )
                            .changed()
                        {
                            if !name.trim().is_empty() {
                                event.name = name.trim().to_owned();
                            }
                            ui.data_mut(|data| data.insert_temp(name_id, name));
                        }
                        ui.add(
                            egui::TextEdit::singleline(&mut event.payload)
                                .hint_text("Payload")
                                .desired_width(105.0),
                        );
                        ui.add(egui::DragValue::new(&mut event.parameters.integer).prefix("Int "));
                        ui.add(egui::DragValue::new(&mut event.parameters.float).prefix("Float "));
                        if ui.small_button("Remove event").clicked() {
                            remove = Some(i);
                        }
                    });
                });
            }
        });
    if let Some(index) = remove {
        clip.events.remove(index);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn preview_resolves_live_labels_and_samples_only_registered_skins() -> Result<()> {
        use crate::sprite_library::{SpriteLibrary2D, SpriteResolver2D};
        use crate::rig2d::{Rig, SkinAsset2D, SkinnedSprite2D};
        let dir = tempfile::tempdir()?;
        let skin = SkinAsset2D::default();
        std::fs::write(dir.path().join(&skin.asset), ron::to_string(&Rig::default())?)?;
        let mut editor = Editor::new(Scene {objects:vec![]}, dir.path().join("preview.ron"));
        let mut world = hecs::World::new();
        editor.add_rectangle();
        editor.rebuild(&mut world);
        let e = editor.preview_entities[0];
        crate::rig2d::attach_skin(&mut world,e,dir.path(),&[crate::object_components::ObjectComponent::SpriteSkin(skin)])?;
        let uv=[0.,0.,0.25,1.];
        let mut library=SpriteLibrary2D::default();
        library.add_category_label("Hat","Red",uv);
        let resolver=SpriteResolver2D{category:"Hat".into(),label:"Red".into()};
        let mut untouched = *world.get::<&crate::components::Sprite>(e)?;
        untouched.uv=[0.,0.,1.,1.];
        let outside=world.spawn((untouched,library.clone(),resolver.clone()));
        world.insert(e,(library,resolver))?;
        editor.on_preview_update(&mut world);
        assert_eq!(world.get::<&crate::components::Sprite>(e)?.uv,uv);
        assert_eq!(world.get::<&crate::components::Sprite>(outside)?.uv,untouched.uv);
        let before=editor.preview_skin_positions(0).unwrap().to_vec();
        world.get::<&mut SkinnedSprite2D>(e)?.pose.bones[0].translation.x+=0.1;
        editor.on_preview_update(&mut world);
        assert_ne!(before,editor.preview_skin_positions(0).unwrap());
        editor.workspace.playing=true;
        editor.on_preview_update(&mut world);
        assert!(editor.preview_skin_positions(0).is_none());
        Ok(())
    }

    #[test]
    fn animation_panel_adds_a_marker_and_displays_it_when_played() {
        let mut editor = Editor::new(Scene { objects: vec![] }, "unused.ron");
        editor.add_rectangle();
        assert!(editor.edit_animator(0, Some(Animator2D::from_clip(initial_clip([0.0; 4])))));
        editor.workspace.show_animation_events = true;
        let ctx = egui::Context::default();
        let mut world = hecs::World::new();
        let frame = |editor: &mut Editor, world: &hecs::World, events| {
            ctx.run(
                egui::RawInput {
                    screen_rect: Some(Rect::from_min_size(Pos2::ZERO, egui::vec2(640.0, 480.0))),
                    events,
                    ..Default::default()
                },
                |ctx| {
                    egui::CentralPanel::default().show(ctx, |ui| {
                        editor.clip_panel(ui, &mut false, world, true);
                    });
                },
            )
        };

        frame(&mut editor, &world, vec![]);
        let output = frame(&mut editor, &world, vec![]);
        let pos = output
            .shapes
            .iter()
            .find_map(|shape| {
                if let egui::epaint::Shape::Text(text) = &shape.shape {
                    if text.galley.job.text == "Add event" {
                        return Some(text.visual_bounding_rect().center());
                    }
                }
                None
            })
            .expect("Add event button");
        let button = |pressed| egui::Event::PointerButton {
            pos,
            pressed,
            button: egui::PointerButton::Primary,
            modifiers: egui::Modifiers::NONE,
        };
        frame(
            &mut editor,
            &world,
            vec![egui::Event::PointerMoved(pos), button(true)],
        );
        frame(&mut editor, &world, vec![button(false)]);
        let marker = &editor.document.scene.objects[0]
            .animator
            .as_ref()
            .unwrap()
            .clips[0]
            .events[0];
        assert_eq!(marker.frame, 0);
        editor.rebuild(&mut world);
        editor.workspace.playing = true;
        crate::animation::update_animators_with_events(&mut world, 0.01, |actor, name, event| {
            editor.record_animation_event(actor, name, event);
        });
        let output = frame(&mut editor, &world, vec![]);
        assert!(output.shapes.iter().any(|shape| {
            matches!(&shape.shape, egui::epaint::Shape::Text(text) if text.galley.job.text.contains("Default · Frame 1 · Event"))
        }));
    }

    #[test]
    fn editing_a_legacy_clip_promotes_only_the_edited_object_and_supports_undo() {
        let mut editor = Editor::new(Scene { objects: vec![] }, "unused.ron");
        editor.add_rectangle();
        editor.add_rectangle();
        editor.selected = Some(0);
        let legacy = Animation::new(vec![[0.0; 4]], 0.125).unwrap();
        editor.document.scene.objects[0].animation = Some(legacy.clone());
        editor.document.scene.objects[1].animation = Some(legacy.clone());

        let ctx = egui::Context::default();
        let world = hecs::World::new();
        let mut changed = false;
        let _ = ctx.run(egui::RawInput::default(), |ctx| {
            egui::CentralPanel::default().show(ctx, |ui| {
                editor.clip_panel(ui, &mut changed, &world, false);
            });
        });
        assert!(!changed);
        assert_eq!(
            editor.document.scene.objects[0].animation.as_ref(),
            Some(&legacy)
        );
        assert!(editor.append_animation_frame(0, [1.0; 4]));
        let edited = &editor.document.scene.objects[0];
        assert!(edited.animation.is_none());
        let animator = edited.animator.as_ref().unwrap();
        assert_eq!(animator.start_clip, "Default");
        assert_eq!(animator.clips[0].animation.frames, vec![[0.0; 4], [1.0; 4]]);
        assert!(editor.document.scene.objects[1].animator.is_none());
        assert!(editor.document.undo());
        assert_eq!(
            editor.document.scene.objects[0].animation.as_ref(),
            Some(&legacy)
        );
    }

    #[test]
    fn selected_clip_receives_sprite_editor_frame_and_round_trips_with_prefab() -> Result<()> {
        let project = tempfile::tempdir()?;
        let mut editor = Editor::new(Scene { objects: vec![] }, project.path().join("stage.ron"));
        editor.add_rectangle();
        let mut animator = Animator2D::from_clip(initial_clip([0.0; 4]));
        animator.clips.push(AnimationClip2D {
            sprite_curve_cleared: false,
            properties: vec![],
            name: "Walk".into(),
            animation: initial_clip([0.25; 4]),
            playback: Playback2D::Loop,
            on_complete: None,
            events: vec![],
            bones: vec![],
            blend: None,
        });
        animator.start_clip = "Walk".into();
        assert!(editor.edit_animator(0, Some(animator)));
        editor.workspace.animation_selection = Some((0, "Walk".into()));
        assert!(editor.append_animation_frame(0, [0.5; 4]));
        let prefab = crate::prefab::PrefabAsset::capture(&editor.document.scene, 0)?;
        let path = project.path().join("Actor.prefab");
        prefab.save_new(&path)?;
        let instance = crate::prefab::PrefabAsset::load(path)?.instantiate_at(Vec2::ZERO);
        let mut world = hecs::World::new();
        let entities = instance.spawn(&mut world);
        let animator = world.get::<&Animator2D>(entities[0])?;
        assert_eq!(animator.clips[0].animation.frames.len(), 1);
        assert_eq!(
            animator.clips[1].animation.frames,
            vec![[0.25; 4], [0.5; 4]]
        );
        assert_eq!(world.get::<&Sprite>(entities[0])?.uv, [0.25; 4]);
        assert_eq!(
            world
                .get::<&AnimationPlayer2D>(entities[0])?
                .current_clip(&animator),
            "Walk"
        );
        Ok(())
    }
}
