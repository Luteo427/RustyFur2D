use crate::project_data::{DirectionComposite2D, DirectionMode2D, InputGuid, MapBindingLayout2D};

pub(super) fn edit(
    ui: &mut egui::Ui,
    action: InputGuid,
    layouts: &[MapBindingLayout2D],
    groups: &mut Vec<DirectionComposite2D>,
) {
    ui.collapsing("2D Vector bindings", |ui| {
        if ui.button("Add 2D Vector").clicked() {
            let mut id = [0u8; 16];
            match getrandom::fill(&mut id) {
                Ok(()) => groups.push(DirectionComposite2D {
                    id: InputGuid(id),
                    action,
                    mode: Default::default(),
                    up: vec![],
                    down: vec![],
                    left: vec![],
                    right: vec![],
                }),
                Err(err) => {
                    ui.label(format!("Could not create binding ID: {err}"));
                }
            }
        }
        let mut owners: std::collections::BTreeMap<_, _> = groups
            .iter()
            .flat_map(|g| g.parts().into_iter().flatten().map(move |id| (*id, g.id)))
            .collect();
        groups.retain_mut(|group| {
            if group.action != action {
                return true;
            }
            ui.push_id(group.id, |ui| {
                egui::ComboBox::from_label("Mode")
                    .selected_text(format!("{:?}", group.mode))
                    .show_ui(ui, |ui| {
                        for mode in [
                            DirectionMode2D::DigitalNormalized,
                            DirectionMode2D::Digital,
                            DirectionMode2D::Analog,
                        ] {
                            ui.selectable_value(&mut group.mode, mode, format!("{mode:?}"));
                        }
                    });
                for binding in layouts
                    .iter()
                    .flat_map(|map| &map.bindings)
                    .filter(|b| b.action == action)
                {
                    if owners.get(&binding.id).is_some_and(|id| *id != group.id) {
                        continue;
                    }
                    let mut index = group
                        .parts()
                        .iter()
                        .position(|part| part.contains(&binding.id))
                        .map_or(0, |i| i + 1);
                    let previous = index;
                    let choices = ["Direct", "Up", "Down", "Left", "Right"];
                    ui.push_id(binding.id, |ui| {
                        egui::ComboBox::from_label(&binding.path)
                            .selected_text(choices[index])
                            .show_ui(ui, |ui| {
                                for (i, label) in choices.iter().enumerate() {
                                    ui.selectable_value(&mut index, i, *label);
                                }
                            });
                    });
                    if index != previous {
                        owners.remove(&binding.id);
                        for (i, part) in [
                            &mut group.up,
                            &mut group.down,
                            &mut group.left,
                            &mut group.right,
                        ]
                        .into_iter()
                        .enumerate()
                        {
                            part.retain(|id| *id != binding.id);
                            if i + 1 == index {
                                part.push(binding.id);
                                owners.insert(binding.id, group.id);
                            }
                        }
                    }
                }
                !ui.small_button("Remove 2D Vector").clicked()
            })
            .inner
        });
    });
}
