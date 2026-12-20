use super::*;
use crate::{
    logic2d::{ScriptAction, ScriptMachine2D, ScriptTrigger, StateMachine2D, VariableTable2D},
    native_audio_events::AudioBank2D,
};

pub(super) fn scripts(ui: &mut egui::Ui, script: &mut ScriptMachine2D) {
    let mut removed = None;
    for (index, rule) in script.0.iter_mut().enumerate() {
        ui.push_id(index, |ui| {
            egui::ComboBox::from_label("Trigger")
                .selected_text(format!("{:?}", rule.trigger))
                .show_ui(ui, |ui| {
                    for trigger in [
                        ScriptTrigger::Start,
                        ScriptTrigger::Update,
                        ScriptTrigger::Action,
                    ] {
                        ui.selectable_value(&mut rule.trigger, trigger, format!("{trigger:?}"));
                    }
                });
            if rule.trigger == ScriptTrigger::Action {
                ui.add(egui::TextEdit::singleline(&mut rule.input).hint_text("Input Action"));
            }
            egui::ComboBox::from_label("Action")
                .selected_text(action_name(&rule.action))
                .show_ui(ui, |ui| {
                    let palette = [
                        ScriptAction::SetVariable {
                            name: "score".into(),
                            value: 0.0,
                            shared: false,
                        },
                        ScriptAction::AddVariable {
                            name: "score".into(),
                            value: 1.0,
                            shared: false,
                        },
                        ScriptAction::Move {
                            units_per_second: Vec2::X,
                        },
                        ScriptAction::Velocity(Vec2::X),
                        ScriptAction::PlayClip(String::new()),
                        ScriptAction::AnimatorTrigger(String::new()),
                        ScriptAction::PlayAudio,
                    ];
                    for action in palette {
                        if ui
                            .selectable_label(
                                action_name(&rule.action) == action_name(&action),
                                action_name(&action),
                            )
                            .clicked()
                        {
                            rule.action = action;
                        }
                    }
                });
            match &mut rule.action {
                ScriptAction::SetVariable {
                    name,
                    value,
                    shared,
                }
                | ScriptAction::AddVariable {
                    name,
                    value,
                    shared,
                } => {
                    ui.text_edit_singleline(name);
                    ui.add(egui::DragValue::new(value).speed(0.1).prefix("Value "));
                    ui.checkbox(shared, "Scene variable");
                }
                ScriptAction::Move { units_per_second }
                | ScriptAction::Velocity(units_per_second) => {
                    ui.horizontal(|ui| {
                        ui.add(
                            egui::DragValue::new(&mut units_per_second.x)
                                .speed(0.1)
                                .prefix("X "),
                        );
                        ui.add(
                            egui::DragValue::new(&mut units_per_second.y)
                                .speed(0.1)
                                .prefix("Y "),
                        );
                    });
                }
                ScriptAction::PlayClip(clip) | ScriptAction::AnimatorTrigger(clip) => {
                    ui.add(egui::TextEdit::singleline(clip).hint_text("Animator clip or trigger"));
                }
                ScriptAction::PlayAudio => {}
            }
            if ui.small_button("Remove Rule").clicked() {
                removed = Some(index);
            }
            ui.separator();
        });
    }
    if let Some(index) = removed {
        script.0.remove(index);
    }
    if ui.button("Add Rule").clicked() {
        script.0.push(Default::default());
    }
}

fn action_name(action: &ScriptAction) -> &'static str {
    match action {
        ScriptAction::SetVariable { .. } => "Set Variable",
        ScriptAction::AddVariable { .. } => "Add Variable",
        ScriptAction::Move { .. } => "Move",
        ScriptAction::Velocity(_) => "Set Velocity",
        ScriptAction::PlayClip(_) => "Play Clip",
        ScriptAction::AnimatorTrigger(_) => "Animator Trigger",
        ScriptAction::PlayAudio => "Play Audio",
    }
}

pub(super) fn variables(ui: &mut egui::Ui, table: &mut VariableTable2D) {
    let id = ui.id().with("variable");
    let mut key = ui
        .data_mut(|data| data.get_temp::<String>(id))
        .unwrap_or_default();
    ui.horizontal(|ui| {
        ui.add(egui::TextEdit::singleline(&mut key).hint_text("Name"));
        let trimmed = key.trim();
        if ui
            .add_enabled(!trimmed.is_empty(), egui::Button::new("Add Variable"))
            .clicked()
        {
            table.0.entry(trimmed.to_owned()).or_default();
            key.clear();
        }
    });
    ui.data_mut(|data| data.insert_temp(id, key));
    table.0.retain(|key, value| {
        ui.push_id(key, |ui| {
            ui.horizontal(|ui| {
                ui.label(key);
                ui.add(egui::DragValue::new(value).speed(0.1));
                !ui.small_button("Remove").clicked()
            })
            .inner
        })
        .inner
    });
}

pub(super) fn states(ui: &mut egui::Ui, machine: &mut StateMachine2D) {
    ui.add(egui::TextEdit::singleline(&mut machine.initial).hint_text("Initial state"));
    let mut removed = None;
    for (index, state) in machine.states.iter_mut().enumerate() {
        ui.push_id(index, |ui| {
            ui.add(egui::TextEdit::singleline(&mut state.name).hint_text("State name"));
            ui.add(egui::TextEdit::singleline(&mut state.clip).hint_text("Clip on entry"));
            ui.add(
                egui::TextEdit::singleline(&mut state.watch).hint_text("Variable for transition"),
            );
            ui.checkbox(&mut state.shared, "Scene variable");
            ui.add(
                egui::DragValue::new(&mut state.threshold)
                    .speed(0.1)
                    .prefix("At least "),
            );
            ui.add(egui::TextEdit::singleline(&mut state.next).hint_text("Next state"));
            if ui.small_button("Remove State").clicked() {
                removed = Some(index);
            }
            ui.separator();
        });
    }
    if let Some(index) = removed {
        machine.states.remove(index);
    }
    if ui.button("Add State").clicked() {
        let mut number = machine.states.len() + 1;
        while machine
            .states
            .iter()
            .any(|state| state.name == format!("State {number}"))
        {
            number += 1;
        }
        machine.states.push(crate::logic2d::State2D {
            name: format!("State {number}"),
            ..Default::default()
        });
    }
}

pub(super) fn audio_bank(ui: &mut egui::Ui, bank: &mut AudioBank2D) {
    let mut remove = None;
    for (index, event) in bank.0.iter_mut().enumerate() {
        ui.push_id(index, |ui| {
            ui.add(egui::TextEdit::singleline(&mut event.name).hint_text("Event name"));
            ui.add(
                egui::TextEdit::singleline(&mut event.clip).hint_text("WAV, OGG or MP3 in Assets"),
            );
            ui.add(egui::Slider::new(&mut event.volume, 0.0..=1.0).text("Volume"));
            ui.checkbox(&mut event.looping, "Loop");
            if ui.small_button("Remove Event").clicked() {
                remove = Some(index);
            }
            ui.separator();
        });
    }
    if let Some(index) = remove {
        bank.0.remove(index);
    }
    if ui.button("Add Audio Event").clicked() {
        let mut number = bank.0.len() + 1;
        while bank
            .0
            .iter()
            .any(|event| event.name == format!("Event {number}"))
        {
            number += 1;
        }
        bank.0.push(crate::native_audio_events::AudioEvent2D {
            name: format!("Event {number}"),
            ..Default::default()
        });
    }
}
