use super::*;
use crate::{
    project_data,
    rig2d::{Bone, Rig},
};
#[cfg(test)]
use crate::{project_data::ProjectAsset, rig2d::Weight};

#[derive(Default)]
pub(super) struct SkinningEditor {
    root: Option<PathBuf>,
    rig: Rig,
    selected_bone: usize,
    selected_vertex: usize,
    texture: Option<egui::TextureHandle>,
    texture_path: Option<PathBuf>,
}

impl Editor {
    pub(super) fn skinning_panel(&mut self, ui: &mut egui::Ui) {
        let root = self.project_asset_root().to_owned();
        if self.workspace.skinning.root.as_ref() != Some(&root) {
            let rig = project_data::load(&root).unwrap_or_else(|error| {
                self.report(Err(error), "");
                Rig::default()
            });
            self.workspace.skinning = SkinningEditor {
                root: Some(root.clone()),
                rig,
                ..Default::default()
            };
        }
        let path = self
            .workspace
            .selected_asset
            .as_ref()
            .filter(|asset| !asset.directory && super::sprite_assets::is_png(&asset.path))
            .map(|asset| asset.path.clone())
            .unwrap_or_else(|| root.join("atlas.png"));
        let state = &mut self.workspace.skinning;
        let mut result = None;
        if state.texture_path.as_ref() != Some(&path) {
            state.texture_path = Some(path.clone());
            state.texture = None;
            match image::open(&path) {
                Ok(image) => {
                    let image = image.thumbnail(512, 512).to_rgba8();
                    let size = [image.width() as usize, image.height() as usize];
                    state.texture = Some(ui.ctx().load_texture(
                        "skinning_source",
                        egui::ColorImage::from_rgba_unmultiplied(size, image.as_raw()),
                        egui::TextureOptions::LINEAR,
                    ));
                }
                Err(error) => result = Some(Err(error.into())),
            }
        }
        ui.horizontal_wrapped(|ui| {
            if ui
                .add_enabled(
                    state.rig.bones.len() <= usize::from(u16::MAX),
                    egui::Button::new("Add Child Bone"),
                )
                .clicked()
            {
                let parent = state.selected_bone;
                let rest = state.rig.bones[parent].rest + Vec2::new(0.15, 0.0);
                state.selected_bone = state.rig.bones.len();
                if !state.rig.inverse_bind.is_empty() {
                    state
                        .rig
                        .inverse_bind
                        .push(glam::Affine2::from_translation(-rest));
                }
                state.rig.bones.push(Bone {
                    name: format!("Bone {}", state.selected_bone),
                    parent: Some(parent),
                    rest,
                    translation: Vec2::ZERO,
                    rotation: 0.0,
                });
            }
            if ui.button("Reset Pose").clicked() {
                for bone in &mut state.rig.bones {
                    bone.rotation = 0.0;
                    bone.translation = Vec2::ZERO;
                }
            }
            if ui.button("Save Rig").clicked() {
                result = Some(project_data::save(&root, &state.rig));
            }
            if ui.button("Reload Rig").clicked() {
                result = Some(project_data::load(&root).map(|rig| {
                    state.rig = rig;
                    state.selected_bone = 0;
                    state.selected_vertex = 0;
                }));
            }
        });
        egui::ComboBox::from_label("Bone")
            .selected_text(&state.rig.bones[state.selected_bone].name)
            .show_ui(ui, |ui| {
                for (i, bone) in state.rig.bones.iter().enumerate() {
                    ui.selectable_value(&mut state.selected_bone, i, &bone.name);
                }
            });
        let bone = &mut state.rig.bones[state.selected_bone];
        ui.text_edit_singleline(&mut bone.name);
        ui.horizontal_wrapped(|ui| {
            for (value, name) in [
                (&mut bone.rest.x, "Rest X "),
                (&mut bone.rest.y, "Rest Y "),
                (&mut bone.translation.x, "Move X "),
                (&mut bone.translation.y, "Move Y "),
            ] {
                ui.add(
                    egui::DragValue::new(value)
                        .range(-2.0..=2.0)
                        .speed(0.01)
                        .prefix(name),
                );
            }
            ui.add(egui::Slider::new(&mut bone.rotation, -180.0..=180.0).text("Rotate"));
        });
        if state.rig.vertex_count() == 0 {
            ui.label("The mesh has no vertices.");
        } else if let Some(mesh) = &mut state.rig.mesh {
            let vertex = &mut mesh.vertices[state.selected_vertex];
            ui.label(format!("Vertex {}", state.selected_vertex));
            for slot in 0..4 {
                ui.horizontal(|ui| {
                    ui.add(
                        egui::DragValue::new(&mut vertex.bones[slot])
                            .range(0..=(state.rig.bones.len()-1) as u16)
                            .prefix("Bone "),
                    );
                    let old = vertex.weights[slot];
                    ui.add(egui::Slider::new(&mut vertex.weights[slot], 0.0..=1.0).text("Weight"));
                    if vertex.weights.iter().all(|w| *w == 0.) {
                        vertex.weights[slot] = old;
                    }
                });
            }
        } else {
            let weight = &mut state.rig.weights[state.selected_vertex];
            ui.horizontal_wrapped(|ui| {
                ui.label(format!("Vertex {}", state.selected_vertex));
                let range = 0..=state.rig.bones.len() - 1;
                ui.add(
                    egui::DragValue::new(&mut weight.first)
                        .range(range.clone())
                        .prefix("Bone A "),
                );
                ui.add(
                    egui::DragValue::new(&mut weight.second)
                        .range(range)
                        .prefix("Bone B "),
                );
                ui.add(egui::Slider::new(&mut weight.blend, 0.0..=1.0).text("Weight B"));
            });
        }
        let transforms = state.rig.transforms();
        let skin_matrices = state.rig.skin_matrices();
        let width = ui.available_width().clamp(80.0, 380.0);
        let (area, _) = ui.allocate_exact_size(egui::vec2(width, width), Sense::hover());
        let plot = area.shrink(width * 0.12);
        let screen = |position: Vec2| plot.lerp_inside(egui::vec2(position.x, position.y));
        let painter = ui.painter().with_clip_rect(area);
        painter.rect_filled(area, 0.0, Color32::from_gray(28));
        let mut mesh = egui::Mesh::with_texture(
            state
                .texture
                .as_ref()
                .map_or(egui::TextureId::default(), |texture| texture.id()),
        );
        for index in 0..state.rig.vertex_count() {
            let point = state.rig.vertex_uv(index);
            mesh.vertices.push(egui::epaint::Vertex {
                pos: screen(state.rig.vertex(index, &skin_matrices)),
                uv: egui::pos2(point.x, point.y),
                color: Color32::WHITE,
            });
        }
        state
            .rig
            .for_each_triangle(|indices| mesh.indices.extend(indices.map(|i| i as u32)));
        painter.add(egui::Shape::mesh(mesh));
        for (index, bone) in state.rig.bones.iter().enumerate() {
            let joint = screen(transforms[index].transform_point2(bone.rest));
            if let Some(parent) = bone.parent {
                let from =
                    screen(transforms[parent].transform_point2(state.rig.bones[parent].rest));
                painter.line_segment([from, joint], Stroke::new(2.0_f32, Color32::GOLD));
            }
            painter.circle_filled(joint, 4.0, Color32::GOLD);
        }
        for index in 0..state.rig.vertex_count() {
            let point = screen(state.rig.vertex(index, &skin_matrices));
            let color = if state.selected_vertex == index {
                Color32::LIGHT_BLUE
            } else {
                Color32::WHITE
            };
            painter.circle_filled(point, 3.0, color);
            let pick = Rect::from_center_size(point, egui::vec2(14.0, 14.0)).intersect(area);
            if ui
                .interact(pick, ui.id().with(("skin_vertex", index)), Sense::click())
                .clicked()
            {
                state.selected_vertex = index;
            }
        }
        if let Some(result) = result {
            self.report(result, "Updated sprite rig asset");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn skinning_blends_weights_and_inherits_the_parent_pose() -> Result<()> {
        let mut rig = Rig::default();
        rig.bones[0].translation = Vec2::new(0.1, 0.0);
        rig.bones.push(Bone {
            name: "Child".into(),
            parent: Some(0),
            rest: Vec2::ZERO,
            translation: Vec2::new(0.0, 0.4),
            rotation: 0.0,
        });
        rig.weights[0] = Weight {
            first: 0,
            second: 1,
            blend: 0.5,
        };
        rig.validate()?;
        assert!(rig
            .vertex(0, &rig.transforms())
            .abs_diff_eq(Vec2::new(0.1, 0.2), 0.0001));
        Ok(())
    }
}
