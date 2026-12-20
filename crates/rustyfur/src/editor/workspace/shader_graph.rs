use super::*;
use crate::project_data::{self, ProjectAsset};
use serde::{Deserialize, Serialize};
use std::io::Write;

#[derive(Clone, Serialize, Deserialize)]
enum Node {
    Texture,
    Color([f32; 4]),
    Multiply { a: usize, b: usize },
    Invert(usize),
    Grayscale(usize),
}

#[derive(Serialize, Deserialize)]
struct Graph {
    nodes: Vec<Node>,
    output: usize,
}

impl Default for Graph {
    fn default() -> Self {
        Self {
            nodes: vec![Node::Texture],
            output: 0,
        }
    }
}

impl ProjectAsset for Graph {
    const FILE_NAME: &'static str = "sprite_graph.rfshader";

    fn validate(&self) -> Result<()> {
        anyhow::ensure!(
            (1..=64).contains(&self.nodes.len()) && self.output < self.nodes.len(),
            "Invalid Shader Graph output"
        );
        for (index, node) in self.nodes.iter().enumerate() {
            let valid = match node {
                Node::Texture => true,
                Node::Color(rgba) => rgba.iter().all(|channel| (0.0..=1.0).contains(channel)),
                Node::Multiply { a, b } => *a < index && *b < index,
                Node::Invert(input) | Node::Grayscale(input) => *input < index,
            };
            anyhow::ensure!(valid, "Invalid input for shader node {}", index);
        }
        Ok(())
    }
}

impl Graph {
    fn wgsl(&self) -> String {
        let mut source = String::from("fn sprite_graph(texel: vec4<f32>) -> vec4<f32> {\n");
        for (index, node) in self.nodes.iter().enumerate() {
            let expression = match node {
                Node::Texture => "texel".into(),
                Node::Color([r, g, b, a]) => format!("vec4<f32>({r:.8}, {g:.8}, {b:.8}, {a:.8})"),
                Node::Multiply { a, b } => format!("n{a} * n{b}"),
                Node::Invert(input) => format!("vec4<f32>(vec3<f32>(1.0) - n{input}.rgb, n{input}.a)"),
                Node::Grayscale(input) => format!("vec4<f32>(vec3<f32>(dot(n{input}.rgb, vec3<f32>(0.2126, 0.7152, 0.0722))), n{input}.a)"),
            };
            source.push_str(&format!("    let n{index} = {expression};\n"));
        }
        source.push_str(&format!("    return n{};\n}}\n", self.output));
        source
    }

    fn bake(&self, path: &Path) -> Result<image::RgbaImage> {
        self.validate()?;
        let reader = image::ImageReader::open(path)?.with_guessed_format()?;
        let (width, height) = image::ImageReader::open(path)?
            .with_guessed_format()?
            .into_dimensions()?;
        anyhow::ensure!(
            width <= 2048 && height <= 2048,
            "Shader Graph baking supports images up to 2048 × 2048"
        );
        let mut image = reader.decode()?.into_rgba8();
        let mut outputs = Vec::<[f32; 4]>::with_capacity(self.nodes.len());
        for pixel in image.pixels_mut() {
            let source = pixel.0.map(|channel| f32::from(channel) / 255.0);
            outputs.clear();
            for node in &self.nodes {
                let output = match node {
                    Node::Texture => source,
                    Node::Color(rgba) => *rgba,
                    Node::Multiply { a, b } => {
                        std::array::from_fn(|channel| outputs[*a][channel] * outputs[*b][channel])
                    }
                    Node::Invert(input) => {
                        let [r, g, b, a] = outputs[*input];
                        [1.0 - r, 1.0 - g, 1.0 - b, a]
                    }
                    Node::Grayscale(input) => {
                        let [r, g, b, a] = outputs[*input];
                        let luma = r * 0.2126 + g * 0.7152 + b * 0.0722;
                        [luma, luma, luma, a]
                    }
                };
                outputs.push(output);
            }
            pixel.0 =
                outputs[self.output].map(|channel| (channel.clamp(0.0, 1.0) * 255.0).round() as u8);
        }
        Ok(image)
    }
}

#[derive(Default)]
pub(super) struct ShaderGraph {
    root: Option<PathBuf>,
    graph: Graph,
    preview: Option<egui::TextureHandle>,
    name: String,
}

impl Editor {
    pub(super) fn shader_graph_panel(&mut self, ui: &mut egui::Ui) {
        let root = self.project_asset_root().to_owned();
        if self.workspace.shader_graph.root.as_ref() != Some(&root) {
            match project_data::load(&root) {
                Ok(graph) => self.workspace.shader_graph.graph = graph,
                Err(error) => {
                    self.workspace.shader_graph.graph = Graph::default();
                    self.report(Err(error), "");
                }
            }
            self.workspace.shader_graph.root = Some(root.clone());
            self.workspace.shader_graph.preview = None;
        }
        let path = self
            .workspace
            .selected_asset
            .as_ref()
            .filter(|asset| !asset.directory && super::sprite_assets::is_png(&asset.path))
            .map(|asset| asset.path.clone())
            .unwrap_or_else(|| root.join("atlas.png"));
        ui.label(format!("Texture input: {}", path.display()));
        let state = &mut self.workspace.shader_graph;
        let graph = &mut state.graph;
        ui.horizontal_wrapped(|ui| {
            let limit = graph.nodes.len() < 64;
            for (name, node) in [
                ("Color", Node::Color([1.0; 4])),
                ("Multiply", Node::Multiply { a: 0, b: 0 }),
                ("Invert", Node::Invert(0)),
                ("Grayscale", Node::Grayscale(0)),
            ] {
                if ui
                    .add_enabled(limit, egui::Button::new(format!("Add {name}")))
                    .clicked()
                {
                    graph.output = graph.nodes.len();
                    graph.nodes.push(node);
                }
            }
            if ui
                .add_enabled(graph.nodes.len() > 1, egui::Button::new("Remove Last"))
                .clicked()
            {
                graph.nodes.pop();
                graph.output = graph.output.min(graph.nodes.len() - 1);
            }
        });
        let mut result = None;
        egui::ScrollArea::vertical().show(ui, |ui| {
            for (index, node) in graph.nodes.iter_mut().enumerate() {
                ui.push_id(index, |ui| {
                    ui.horizontal_wrapped(|ui| {
                        ui.radio_value(&mut graph.output, index, format!("Output · {index}"));
                        let input = |ui: &mut egui::Ui, input: &mut usize, name: &str| {
                            ui.add(
                                egui::DragValue::new(input)
                                    .range(0..=index.saturating_sub(1))
                                    .prefix(name),
                            );
                        };
                        match node {
                            Node::Texture => {
                                ui.label("Texture");
                            }
                            Node::Color(rgba) => {
                                ui.label("Color");
                                ui.color_edit_button_rgba_unmultiplied(rgba);
                            }
                            Node::Multiply { a, b } => {
                                ui.label("Multiply");
                                input(ui, a, "A ");
                                input(ui, b, "B ");
                            }
                            Node::Invert(source) => {
                                ui.label("Invert");
                                input(ui, source, "Input ");
                            }
                            Node::Grayscale(source) => {
                                ui.label("Grayscale");
                                input(ui, source, "Input ");
                            }
                        }
                    })
                });
            }
            ui.horizontal_wrapped(|ui| {
                if ui.button("Save Graph").clicked() {
                    result = Some(project_data::save(&root, graph));
                }
                if ui.button("Refresh Preview").clicked() {
                    match graph.bake(&path) {
                        Ok(image) => {
                            let preview = image::imageops::thumbnail(&image, 500, 360);
                            let size = [preview.width() as usize, preview.height() as usize];
                            state.preview = Some(ui.ctx().load_texture(
                                "shader_preview",
                                egui::ColorImage::from_rgba_unmultiplied(size, preview.as_raw()),
                                egui::TextureOptions::NEAREST,
                            ));
                        }
                        Err(error) => result = Some(Err(error)),
                    }
                }
            });
            ui.add(egui::TextEdit::singleline(&mut state.name).hint_text("New asset name"));
            ui.horizontal_wrapped(|ui| {
                for (label, extension) in
                    [("Export WGSL Function", "wgsl"), ("Bake Sprite PNG", "png")]
                {
                    if ui.button(label).clicked() {
                        result = Some(write_export(&root, &state.name, extension, graph, &path));
                    }
                }
            });
            if let Some(preview) = &state.preview {
                ui.image((preview.id(), preview.size_vec2()));
            }
        });
        if let Some(result) = result {
            if result.is_ok() {
                if let Some(directory) = self.workspace.asset_dir.clone() {
                    if let Err(error) = self.workspace.refresh_assets(&directory) {
                        self.workspace.log(true, format!("{error:#}"));
                    }
                }
            }
            self.report(result, "Saved Shader Graph asset");
        }
    }
}

fn write_export(
    root: &Path,
    name: &str,
    extension: &str,
    graph: &Graph,
    input: &Path,
) -> Result<()> {
    let name = name.trim();
    anyhow::ensure!(
        crate::assets::valid_asset_path(name) && !name.contains('/'),
        "Enter an asset name"
    );
    graph.validate()?;
    let destination = root.join(name).with_extension(extension);
    let mut temp = tempfile::NamedTempFile::new_in(root)?;
    if extension == "wgsl" {
        temp.write_all(graph.wgsl().as_bytes())?;
    } else {
        image::DynamicImage::ImageRgba8(graph.bake(input)?)
            .write_to(&mut temp, image::ImageFormat::Png)?;
    }
    temp.persist_noclobber(destination)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn linked_graph_bakes_the_expected_pixel_and_exports_wgsl() -> Result<()> {
        let root = tempfile::tempdir()?;
        let path = root.path().join("source.png");
        image::RgbaImage::from_pixel(1, 1, image::Rgba([100, 50, 10, 200])).save(&path)?;
        let graph = Graph {
            nodes: vec![
                Node::Texture,
                Node::Color([0.5, 1.0, 1.0, 0.5]),
                Node::Multiply { a: 0, b: 1 },
                Node::Invert(2),
            ],
            output: 3,
        };
        assert_eq!(graph.bake(&path)?.get_pixel(0, 0).0, [205, 205, 245, 100]);
        write_export(root.path(), "paint", "wgsl", &graph, &path)?;
        assert!(
            std::fs::read_to_string(root.path().join("paint.wgsl"))?.contains("let n2 = n0 * n1;")
        );
        let invalid = Graph {
            nodes: vec![Node::Invert(0)],
            output: 0,
        };
        assert!(invalid.validate().is_err());
        Ok(())
    }
}
