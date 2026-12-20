use super::animation_editor::controller;
use super::*;
use crate::animation::{
    AnimationPlayer2D, Animator2D, AnimatorCondition2D, AnimatorParameter2D,
    AnimatorParameterKind2D, AnimatorTest2D, AnimatorTransition2D,
};

impl Editor {
    pub(super) fn animator_parameter_panel(
        &mut self,
        ui: &mut egui::Ui,
        changed: &mut bool,
        world: &hecs::World,
    ) {
        let Some(index) = self
            .selected
            .filter(|_| self.workspace.selected_asset.is_none())
        else {
            ui.label("Select a sprite with an Animator.");
            return;
        };
        let Some(object) = self.document.scene.objects.get(index) else {
            return;
        };
        ui.strong(&object.name);
        if self.workspace.playing {
            if let Some(entity) = self.preview_entities.get(index).copied() {
                self.live_animator_parameters(ui, world, entity);
            }
            return;
        }
        let Some(mut animator) = controller(object) else {
            ui.label("Add an Animator and a clip to the selected sprite.");
            return;
        };
        let before = animator.clone();

        ui.horizontal_wrapped(|ui| {
            if ui.button("Add Bool").clicked() {
                add_parameter(
                    &mut animator,
                    "Bool",
                    AnimatorParameterKind2D::Bool { default: false },
                );
            }
            if ui.button("Add Trigger").clicked() {
                add_parameter(&mut animator, "Trigger", AnimatorParameterKind2D::Trigger);
            }
            if ui.button("Add Float").clicked() {
                add_parameter(
                    &mut animator,
                    "Float",
                    AnimatorParameterKind2D::Float { default: 0.0 },
                );
            }
            if ui.button("Add Integer").clicked() {
                add_parameter(
                    &mut animator,
                    "Integer",
                    AnimatorParameterKind2D::Integer { default: 0 },
                );
            }
        });
        if animator.parameters.is_empty() {
            ui.label("Add parameters to use them in Animator transitions.");
        }
        let mut remove = None;
        for i in 0..animator.parameters.len() {
            let parameter = &mut animator.parameters[i];
            let rename_id = ui
                .id()
                .with(("rename_parameter", index, parameter.name.as_str()));
            let mut name = ui
                .data_mut(|data| data.get_temp::<String>(rename_id))
                .unwrap_or_else(|| parameter.name.clone());
            let rename = ui
                .push_id(i, |ui| {
                    ui.horizontal_wrapped(|ui| {
                        ui.add(egui::TextEdit::singleline(&mut name).desired_width(110.0));
                        match &mut parameter.kind {
                            AnimatorParameterKind2D::Bool { default } => {
                                ui.checkbox(default, "Default");
                            }
                            AnimatorParameterKind2D::Trigger => {
                                ui.label("Trigger");
                            }
                            AnimatorParameterKind2D::Float { default } => {
                                ui.add(egui::DragValue::new(default).prefix("Default ").speed(0.1));
                            }
                            AnimatorParameterKind2D::Integer { default } => {
                                ui.add(egui::DragValue::new(default).prefix("Default "));
                            }
                        }
                        if ui
                            .small_button("Remove")
                            .on_hover_text("Remove this parameter and the transitions that use it.")
                            .clicked()
                        {
                            remove = Some(i);
                        }
                        ui.small_button("Rename").clicked()
                    })
                    .inner
                })
                .inner;
            ui.data_mut(|data| data.insert_temp(rename_id, name.clone()));
            if rename {
                if let Err(error) = animator.rename_parameter(i, &name) {
                    self.report(Err(error), "");
                }
            }
        }
        if let Some(index) = remove {
            animator.remove_parameter(index);
        }
        if before != animator {
            *changed |= self.edit_animator(index, Some(animator));
        }
    }

    fn live_animator_parameters(
        &mut self,
        ui: &mut egui::Ui,
        world: &hecs::World,
        entity: hecs::Entity,
    ) {
        let (Ok(animator), Ok(mut player)) = (
            world.get::<&Animator2D>(entity),
            world.get::<&mut AnimationPlayer2D>(entity),
        ) else {
            ui.label("The selected object has no active Animator.");
            return;
        };
        ui.label(format!("Current clip: {}", player.current_clip(&animator)));
        for (i, parameter) in animator.parameters.iter().enumerate() {
            ui.push_id(i, |ui| {
                let mut value = player
                    .parameter_value(&animator, &parameter.name)
                    .unwrap_or(false);
                let result = match parameter.kind {
                    AnimatorParameterKind2D::Bool { .. } => {
                        if ui.checkbox(&mut value, &parameter.name).changed() {
                            player.set_bool(&animator, &parameter.name, value)
                        } else {
                            Ok(())
                        }
                    }
                    AnimatorParameterKind2D::Trigger => {
                        ui.horizontal_wrapped(|ui| {
                            ui.label(&parameter.name);
                            if value && ui.small_button("Reset").clicked() {
                                player.set_trigger(&animator, &parameter.name, false)
                            } else if ui.small_button("Fire").clicked() {
                                player.set_trigger(&animator, &parameter.name, true)
                            } else {
                                if value {
                                    ui.weak("Pending");
                                }
                                Ok(())
                            }
                        })
                        .inner
                    }
                    AnimatorParameterKind2D::Float { .. } => {
                        let mut value = player
                            .parameter_number(&animator, &parameter.name)
                            .unwrap_or_default() as f32;
                        if ui
                            .add(
                                egui::DragValue::new(&mut value)
                                    .prefix(format!("{} ", parameter.name))
                                    .speed(0.1),
                            )
                            .changed()
                        {
                            player.set_float(&animator, &parameter.name, value)
                        } else {
                            Ok(())
                        }
                    }
                    AnimatorParameterKind2D::Integer { .. } => {
                        let mut value = player
                            .parameter_number(&animator, &parameter.name)
                            .unwrap_or_default() as i32;
                        if ui
                            .add(
                                egui::DragValue::new(&mut value)
                                    .prefix(format!("{} ", parameter.name)),
                            )
                            .changed()
                        {
                            player.set_integer(&animator, &parameter.name, value)
                        } else {
                            Ok(())
                        }
                    }
                };
                if let Err(error) = result {
                    self.report(Err(error), "");
                }
            });
        }
    }
}

fn add_parameter(animator: &mut Animator2D, prefix: &str, kind: AnimatorParameterKind2D) {
    let mut number = 1;
    let name = loop {
        let name = format!("{prefix} {number}");
        if animator.parameter_index(&name).is_none() {
            break name;
        }
        number += 1;
    };
    animator.parameters.push(AnimatorParameter2D { name, kind });
}

pub(super) fn transition_fields(
    ui: &mut egui::Ui,
    clips: &[crate::animation::AnimationClip2D],
    parameters: &[AnimatorParameter2D],
    graph: &mut Vec<AnimatorTransition2D>,
    clip: usize,
) {
    let source = &clips[clip].name;
    let targets: Vec<_> = clips
        .iter()
        .filter(|entry| entry.name != *source)
        .map(|entry| &entry.name)
        .collect();
    egui::CollapsingHeader::new("Transitions")
        .default_open(true)
        .show(ui, |ui| {
            if let (Some(target), Some(parameter)) = (targets.first(), parameters.first()) {
                if ui.button("Add transition").clicked() {
                    graph.push(AnimatorTransition2D {
                        from: source.clone(),
                        to: (*target).clone(),
                        conditions: vec![initial_condition(parameter)],
                    });
                }
            } else {
                ui.weak("Transitions need another clip and at least one parameter.");
            }

            let outgoing: Vec<_> = graph
                .iter()
                .enumerate()
                .filter_map(|(index, rule)| (rule.from == *source).then_some(index))
                .collect();
            let mut remove = None;
            let mut swap = None;
            for (priority, &index) in outgoing.iter().enumerate() {
                let rule = &mut graph[index];
                ui.push_id(index, |ui| {
                    ui.horizontal_wrapped(|ui| {
                        egui::ComboBox::from_id_salt("target")
                            .selected_text(&rule.to)
                            .show_ui(ui, |ui| {
                                for name in &targets {
                                    ui.selectable_value(&mut rule.to, (*name).clone(), *name);
                                }
                            });
                        if ui
                            .add_enabled(priority > 0, egui::Button::new("↑").small())
                            .on_hover_text("Increase priority")
                            .clicked()
                        {
                            swap = Some((index, outgoing[priority - 1]));
                        }
                        if ui
                            .add_enabled(
                                priority + 1 < outgoing.len(),
                                egui::Button::new("↓").small(),
                            )
                            .on_hover_text("Decrease priority")
                            .clicked()
                        {
                            swap = Some((index, outgoing[priority + 1]));
                        }
                        if ui.small_button("Remove transition").clicked() {
                            remove = Some(index);
                        }
                    });
                    condition_fields(ui, &mut rule.conditions, parameters);
                    ui.separator();
                });
            }
            if let Some(index) = remove {
                graph.remove(index);
            } else if let Some((a, b)) = swap {
                graph.swap(a, b);
            }
        });
}

fn initial_condition(parameter: &AnimatorParameter2D) -> AnimatorCondition2D {
    AnimatorCondition2D {
        parameter: parameter.name.clone(),
        test: AnimatorTest2D::for_parameter(parameter.kind),
    }
}

fn condition_fields(
    ui: &mut egui::Ui,
    conditions: &mut Vec<AnimatorCondition2D>,
    parameters: &[AnimatorParameter2D],
) {
    let count = conditions.len();
    let mut remove = None;
    for (index, condition) in conditions.iter_mut().enumerate() {
        ui.push_id(index, |ui| {
            ui.horizontal_wrapped(|ui| {
                egui::ComboBox::from_id_salt("parameter")
                    .selected_text(&condition.parameter)
                    .show_ui(ui, |ui| {
                        for option in parameters {
                            if ui
                                .selectable_label(option.name == condition.parameter, &option.name)
                                .clicked()
                                && option.name != condition.parameter
                            {
                                *condition = initial_condition(option);
                            }
                        }
                    });
                match condition.test {
                    AnimatorTest2D::Triggered => {
                        ui.label("Fired");
                    }
                    AnimatorTest2D::IsTrue | AnimatorTest2D::IsFalse => {
                        ui.selectable_value(&mut condition.test, AnimatorTest2D::IsTrue, "True");
                        ui.selectable_value(&mut condition.test, AnimatorTest2D::IsFalse, "False");
                    }
                    AnimatorTest2D::Greater(mut number)
                    | AnimatorTest2D::Less(mut number)
                    | AnimatorTest2D::Equals(mut number) => {
                        ui.selectable_value(
                            &mut condition.test,
                            AnimatorTest2D::Greater(number),
                            ">",
                        );
                        ui.selectable_value(&mut condition.test, AnimatorTest2D::Less(number), "<");
                        ui.selectable_value(
                            &mut condition.test,
                            AnimatorTest2D::Equals(number),
                            "=",
                        );
                        let is_integer = parameters.iter().any(|parameter| {
                            parameter.name == condition.parameter
                                && matches!(parameter.kind, AnimatorParameterKind2D::Integer { .. })
                        });
                        if is_integer {
                            let mut integer = number as i32;
                            ui.add(egui::DragValue::new(&mut integer));
                            number = f64::from(integer);
                        } else {
                            let mut float = number as f32;
                            ui.add(egui::DragValue::new(&mut float).speed(0.1));
                            number = f64::from(float);
                        }
                        condition.test = match condition.test {
                            AnimatorTest2D::Less(_) => AnimatorTest2D::Less(number),
                            AnimatorTest2D::Equals(_) => AnimatorTest2D::Equals(number),
                            _ => AnimatorTest2D::Greater(number),
                        };
                    }
                }
                if ui
                    .add_enabled(count > 1, egui::Button::new("Remove condition").small())
                    .clicked()
                {
                    remove = Some(index);
                }
            });
        });
    }
    if let Some(index) = remove {
        conditions.remove(index);
    }
    if let Some(parameter) = parameters.first() {
        if ui.small_button("Add condition").clicked() {
            conditions.push(initial_condition(parameter));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{animation::AnimationClip2D, components::Animation};

    #[test]
    fn parameter_panel_creates_a_trigger_and_can_fire_it_in_play_mode() {
        let mut editor = Editor::new(Scene { objects: vec![] }, "unused.ron");
        editor.add_rectangle();
        let mut animator = Animator2D::from_clip(Animation::new(vec![[0.0; 4]], 0.125).unwrap());
        animator.clips.push(AnimationClip2D {
            sprite_curve_cleared: false,
            properties: vec![],
            name: "Attack".into(),
            animation: Animation::new(vec![[0.5; 4]], 0.125).unwrap(),
            playback: Default::default(),
            on_complete: None,
            events: vec![],
            bones: vec![],
            blend: None,
        });
        assert!(editor.edit_animator(0, Some(animator)));
        let ctx = egui::Context::default();
        let frame = |editor: &mut Editor, world: &hecs::World, events| {
            ctx.run(
                egui::RawInput {
                    screen_rect: Some(Rect::from_min_size(Pos2::ZERO, egui::vec2(640.0, 480.0))),
                    events,
                    ..Default::default()
                },
                |ctx| {
                    egui::CentralPanel::default().show(ctx, |ui| {
                        editor.animator_parameter_panel(ui, &mut false, world);
                    });
                },
            )
        };
        let click = |editor: &mut Editor, world: &hecs::World, label: &str| {
            frame(editor, world, vec![]);
            let output = frame(editor, world, vec![]);
            let pos = output
                .shapes
                .iter()
                .find_map(|shape| {
                    if let egui::epaint::Shape::Text(text) = &shape.shape {
                        if text.galley.job.text == label {
                            return Some(text.visual_bounding_rect().center());
                        }
                    }
                    None
                })
                .unwrap_or_else(|| panic!("Button {label} missing"));
            let button = |pressed| egui::Event::PointerButton {
                pos,
                pressed,
                button: egui::PointerButton::Primary,
                modifiers: egui::Modifiers::NONE,
            };
            frame(
                editor,
                world,
                vec![egui::Event::PointerMoved(pos), button(true)],
            );
            frame(editor, world, vec![button(false)]);
        };
        let mut world = hecs::World::new();
        click(&mut editor, &world, "Add Trigger");
        let mut animator = editor.document.scene.objects[0].animator.clone().unwrap();
        assert_eq!(animator.parameters.len(), 1);
        animator.transitions.push(AnimatorTransition2D {
            from: "Default".into(),
            to: "Attack".into(),
            conditions: vec![initial_condition(&animator.parameters[0])],
        });
        assert!(editor.edit_animator(0, Some(animator)));
        editor.rebuild(&mut world);
        editor.workspace.playing = true;
        click(&mut editor, &world, "Fire");
        let entity = editor.preview_entities[0];
        crate::animation::update_animators(&mut world, 0.125);
        assert_eq!(world.get::<&Sprite>(entity).unwrap().uv, [0.5; 4]);
    }
}
