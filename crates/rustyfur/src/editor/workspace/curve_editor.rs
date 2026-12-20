use crate::animation::{CurveInterpolation2D, CurveKey2D, sample_curve};

pub(super) fn fields(ui: &mut egui::Ui, key: &mut CurveKey2D) {
    use CurveInterpolation2D::*;
    egui::ComboBox::from_id_salt(ui.next_auto_id())
        .selected_text(format!("{:?}", key.interpolation))
        .show_ui(ui, |ui| {
            for mode in [Linear, Smooth, Step, Cubic, ClampedAuto] {
                ui.selectable_value(&mut key.interpolation, mode, format!("{mode:?}"));
            }
        });
    // The preceding segment controls whether this key's incoming slope is used.
    ui.add(
        egui::DragValue::new(&mut key.in_tangent)
            .prefix("In ")
            .speed(0.1),
    )
    .on_hover_text("Incoming slope of the preceding Cubic segment, in units per second");
    tangent_weight(ui, "In weight", &mut key.in_weight);
    if key.interpolation == Cubic {
        tangent_weight(ui, "Out weight", &mut key.out_weight);
        ui.add(
            egui::DragValue::new(&mut key.out_tangent)
                .prefix("Out ")
                .speed(0.1),
        )
        .on_hover_text("Outgoing slope in units per second");
    }
}

fn tangent_weight(ui: &mut egui::Ui, label: &str, weight: &mut Option<f32>) {
    let mut enabled = weight.is_some();
    if ui.checkbox(&mut enabled, label).changed() {
        *weight = enabled.then_some(1.0 / 3.0);
    }
    if let Some(value) = weight {
        ui.add(egui::DragValue::new(value).speed(0.01).range(0.0..=1.0));
    }
}
pub(super) fn preview(ui: &mut egui::Ui, keys: &[CurveKey2D]) {
    let (Some(first), Some(last)) = (keys.first(), keys.last()) else {
        return;
    };
    if first.seconds >= last.seconds {
        return;
    }
    let (rect, _) =
        ui.allocate_exact_size(egui::vec2(ui.available_width(), 64.0), egui::Sense::hover());
    if !ui.is_rect_visible(rect) {
        return;
    }
    let values: Vec<_> = (0..=128)
        .map(|i| {
            let t = i as f64 / 128.0;
            let seconds =
                (f64::from(first.seconds) * (1.0 - t) + f64::from(last.seconds) * t) as f32;
            f64::from(sample_curve(keys, seconds).unwrap_or(first.value))
        })
        .collect();
    let min = values.iter().copied().fold(f64::INFINITY, f64::min);
    let max = values.iter().copied().fold(f64::NEG_INFINITY, f64::max);
    ui.painter()
        .rect_filled(rect, 2.0, ui.visuals().extreme_bg_color);
    let plot = rect.shrink(3.0);
    let points = values
        .iter()
        .enumerate()
        .map(|(i, value)| {
            let height = if max > min {
                ((value - min) / (max - min)) as f32
            } else {
                0.5
            };
            egui::pos2(
                plot.left() + plot.width() * i as f32 / 128.0,
                plot.bottom() - height * plot.height(),
            )
        })
        .collect();
    ui.painter().add(egui::Shape::line(
        points,
        egui::Stroke::new(1.5_f32, ui.visuals().hyperlink_color),
    ));
}

pub(super) fn lifetime(ui: &mut egui::Ui, label: &str, keys: &mut Vec<CurveKey2D>, end_value: f32) {
    ui.collapsing(label, |ui| {
        if keys.is_empty() {
            if ui.button("Enable curve").clicked() {
                keys.extend([
                    CurveKey2D {
                        value: 1.0,
                        ..Default::default()
                    },
                    CurveKey2D {
                        seconds: 1.0,
                        value: end_value,
                        ..Default::default()
                    },
                ]);
            }
            return;
        }
        ui.horizontal(|ui| {
            if ui.button("Add key").clicked() {
                let (left, right) = keys
                    .windows(2)
                    .max_by(|a, b| {
                        (a[1].seconds - a[0].seconds).total_cmp(&(b[1].seconds - b[0].seconds))
                    })
                    .map_or((0.0, 1.0), |pair| (pair[0].seconds, pair[1].seconds));
                let seconds = (left + right) * 0.5;
                let value = sample_curve(keys, seconds).unwrap_or(keys[0].value);
                keys.push(CurveKey2D {
                    seconds,
                    value,
                    ..Default::default()
                });
            }
            if ui.button("Reset curve").clicked() {
                keys.clear();
            }
        });
        keys.retain_mut(|key| {
            ui.horizontal_wrapped(|ui| {
                ui.add(
                    egui::DragValue::new(&mut key.seconds)
                        .range(0.0..=1.0)
                        .speed(0.005)
                        .prefix("Age "),
                );
                ui.add(
                    egui::DragValue::new(&mut key.value)
                        .speed(0.01)
                        .prefix("Value "),
                );
                fields(ui, key);
                !ui.small_button("Remove").clicked()
            })
            .inner
        });
        keys.sort_by(|a, b| a.seconds.total_cmp(&b.seconds));
        preview(ui, keys);
    });
}
