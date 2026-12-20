use super::*;
use ab_glyph::{point, Font, FontArc, PxScale, ScaleFont};
use serde::Serialize;

const SPREAD: i32 = 8;
const ATLAS_WIDTH: u32 = 512;

#[derive(Serialize)]
struct GlyphMetrics {
    character: char,
    rect: [u32; 4],
    offset: [i32; 2],
    advance: f32,
}

#[derive(Serialize)]
struct AtlasMetrics {
    pixel_size: u32,
    ascent: f32,
    descent: f32,
    distance_field: bool,
    spread: i32,
    glyphs: Vec<GlyphMetrics>,
}

struct FontAtlas {
    pixels: image::GrayImage,
    metrics: AtlasMetrics,
    preview: egui::TextureHandle,
}

struct FontForm {
    characters: String,
    size: u32,
    name: String,
    atlas: Option<FontAtlas>,
}

impl Default for FontForm {
    fn default() -> Self {
        Self {
            characters: (' '..='~').collect(),
            size: 32,
            name: String::new(),
            atlas: None,
        }
    }
}

#[derive(Default)]
pub(super) struct FontTools {
    bitmap: FontForm,
    distance: FontForm,
}

impl Editor {
    pub(super) fn font_asset_creator(&mut self, ui: &mut egui::Ui, distance: bool) {
        let root = self.project_asset_root().to_owned();
        let font_path = self
            .workspace
            .selected_asset
            .as_ref()
            .filter(|asset| {
                asset.path.extension().is_some_and(|extension| {
                    extension.eq_ignore_ascii_case("ttf") || extension.eq_ignore_ascii_case("otf")
                })
            })
            .map(|asset| asset.path.clone());
        let form = if distance {
            &mut self.workspace.font_tools.distance
        } else {
            &mut self.workspace.font_tools.bitmap
        };
        ui.label(font_path.as_ref().map_or_else(
            || "Bundled font. Select a TTF or OTF in Project to use your own.".into(),
            |path| path.display().to_string(),
        ));
        ui.add(egui::Slider::new(&mut form.size, 12..=64).text("Pixel size"));
        ui.label("Characters");
        ui.text_edit_multiline(&mut form.characters);
        let mut result = None;
        if ui.button("Generate Atlas").clicked() {
            match make_atlas(
                ui.ctx(),
                font_path.as_deref(),
                &form.characters,
                form.size,
                distance,
            ) {
                Ok(atlas) => form.atlas = Some(atlas),
                Err(error) => result = Some(Err(error)),
            }
        }
        ui.horizontal_wrapped(|ui| {
            ui.add(egui::TextEdit::singleline(&mut form.name).hint_text("New asset folder"));
            if ui
                .add_enabled(form.atlas.is_some(), egui::Button::new("Save Atlas"))
                .clicked()
            {
                if let Some(atlas) = &form.atlas {
                    result = Some(save_atlas(&root, form.name.trim(), atlas));
                }
            }
        });
        if let Some(atlas) = &form.atlas {
            ui.label(format!(
                "{} glyphs · {} × {}",
                atlas.metrics.glyphs.len(),
                atlas.pixels.width(),
                atlas.pixels.height()
            ));
            egui::ScrollArea::both().show(ui, |ui| {
                ui.image((atlas.preview.id(), atlas.preview.size_vec2()));
            });
        }
        if let Some(result) = result {
            if result.is_ok() {
                if let Some(directory) = self.workspace.asset_dir.clone() {
                    if let Err(error) = self.workspace.refresh_assets(&directory) {
                        self.workspace.log(true, format!("{error:#}"));
                    }
                }
            }
            self.report(result, "Saved font atlas");
        }
    }
}

fn save_atlas(root: &Path, name: &str, atlas: &FontAtlas) -> Result<()> {
    anyhow::ensure!(
        crate::assets::valid_asset_path(name) && !name.contains('/'),
        "Enter a folder name inside Assets"
    );
    let target = root.join(name);
    anyhow::ensure!(
        !target.exists(),
        "An asset folder with that name already exists"
    );
    let stage = tempfile::tempdir_in(root)?;
    atlas.pixels.save(stage.path().join("glyphs.png"))?;
    let metadata = ron::ser::to_string_pretty(&atlas.metrics, Default::default())?;
    std::fs::write(stage.path().join("glyphs.rffont"), metadata)?;
    std::fs::rename(stage.path(), target)?;
    Ok(())
}

fn make_atlas(
    ctx: &egui::Context,
    path: Option<&Path>,
    text: &str,
    size: u32,
    distance: bool,
) -> Result<FontAtlas> {
    let bytes = if let Some(path) = path {
        anyhow::ensure!(
            std::fs::metadata(path)?.len() <= 32 * 1024 * 1024,
            "Font exceeds 32 MiB"
        );
        std::fs::read(path)?
    } else {
        let fonts = egui::FontDefinitions::default();
        fonts.font_data[&fonts.families[&egui::FontFamily::Proportional][0]]
            .font
            .to_vec()
    };
    let font = FontArc::try_from_vec(bytes)?;
    let scaled = font.as_scaled(PxScale::from(size as f32));
    let mut unique = std::collections::HashSet::new();
    let characters: Vec<_> = text
        .chars()
        .filter(|&character| !character.is_control() && unique.insert(character))
        .take(257)
        .collect();
    anyhow::ensure!(
        (1..=256).contains(&characters.len()),
        "Enter between 1 and 256 unique characters"
    );
    let padding = if distance { SPREAD as u32 + 1 } else { 1 };
    let mut items = Vec::new();
    let (mut x, mut y, mut row) = (0, 0, 0);
    for character in characters {
        let id = scaled.glyph_id(character);
        if id.0 == 0 {
            continue;
        }
        let mut metrics = GlyphMetrics {
            character,
            rect: [0; 4],
            offset: [0; 2],
            advance: scaled.h_advance(id),
        };
        let outline = font.outline_glyph(id.with_scale_and_position(size as f32, point(0.0, 0.0)));
        let Some(outline) = outline else {
            items.push((metrics, image::GrayImage::new(0, 0)));
            continue;
        };
        let bounds = outline.px_bounds();
        let width = bounds.width() as u32 + 2 * padding;
        let height = bounds.height() as u32 + 2 * padding;
        anyhow::ensure!(
            width <= ATLAS_WIDTH && height <= 1024,
            "Font glyph is too large"
        );
        if x + width > ATLAS_WIDTH {
            x = 0;
            y += row;
            row = 0;
        }
        anyhow::ensure!(y + height <= 4096, "Atlas exceeds 4096 pixels in height");
        let mut tile = image::GrayImage::new(width, height);
        outline.draw(|gx, gy, alpha| {
            tile.put_pixel(
                gx + padding,
                gy + padding,
                image::Luma([(alpha * 255.0) as u8]),
            )
        });
        if distance {
            make_distance_field(&mut tile);
        }
        metrics.rect = [x, y, width, height];
        metrics.offset = [
            bounds.min.x as i32 - padding as i32,
            bounds.min.y as i32 - padding as i32,
        ];
        items.push((metrics, tile));
        x += width;
        row = row.max(height);
    }
    anyhow::ensure!(
        !items.is_empty(),
        "The font has none of the requested characters"
    );
    let mut pixels = image::GrayImage::new(ATLAS_WIDTH, (y + row).max(1));
    let glyphs = items
        .into_iter()
        .map(|(metrics, tile)| {
            image::imageops::replace(
                &mut pixels,
                &tile,
                i64::from(metrics.rect[0]),
                i64::from(metrics.rect[1]),
            );
            metrics
        })
        .collect();
    let preview = ctx.load_texture(
        "font_atlas",
        egui::ColorImage::from_gray(
            [pixels.width() as usize, pixels.height() as usize],
            pixels.as_raw(),
        ),
        egui::TextureOptions::LINEAR,
    );
    let metrics = AtlasMetrics {
        pixel_size: size,
        ascent: scaled.ascent(),
        descent: scaled.descent(),
        distance_field: distance,
        spread: if distance { SPREAD } else { 0 },
        glyphs,
    };
    Ok(FontAtlas {
        pixels,
        metrics,
        preview,
    })
}

fn make_distance_field(image: &mut image::GrayImage) {
    let (width, height) = (image.width() as usize, image.height() as usize);
    let inside: Vec<_> = image.as_raw().iter().map(|&alpha| alpha >= 128).collect();
    let transform = |target: bool| {
        let mut distances: Vec<_> = inside
            .iter()
            .map(|&solid| {
                if solid == target {
                    0.0_f32
                } else {
                    SPREAD as f32
                }
            })
            .collect();
        let mut relax = |x: usize, y: usize, neighbors: &[(isize, isize, f32)]| {
            let i = y * width + x;
            for &(dx, dy, cost) in neighbors {
                if let (Some(nx), Some(ny)) = (x.checked_add_signed(dx), y.checked_add_signed(dy)) {
                    if nx < width && ny < height {
                        distances[i] = distances[i].min(distances[ny * width + nx] + cost);
                    }
                }
            }
        };
        let diagonal = std::f32::consts::SQRT_2;
        for y in 0..height {
            for x in 0..width {
                relax(
                    x,
                    y,
                    &[
                        (-1, 0, 1.0),
                        (0, -1, 1.0),
                        (-1, -1, diagonal),
                        (1, -1, diagonal),
                    ],
                );
            }
        }
        for y in (0..height).rev() {
            for x in (0..width).rev() {
                relax(
                    x,
                    y,
                    &[
                        (1, 0, 1.0),
                        (0, 1, 1.0),
                        (1, 1, diagonal),
                        (-1, 1, diagonal),
                    ],
                );
            }
        }
        distances
    };
    let to_inside = transform(true);
    let to_outside = transform(false);
    for (pixel, (inside, outside)) in image
        .as_mut()
        .iter_mut()
        .zip(to_inside.into_iter().zip(to_outside))
    {
        *pixel = ((0.5 + (outside - inside) / (2.0 * SPREAD as f32)) * 255.0).round() as u8;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn creates_and_saves_bitmap_and_signed_distance_atlases() -> Result<()> {
        let root = tempfile::tempdir()?;
        for (name, distance) in [("Bitmap", false), ("Distance", true)] {
            let atlas = make_atlas(&egui::Context::default(), None, "AaA ", 28, distance)?;
            assert_eq!(atlas.metrics.glyphs.len(), 3);
            assert_eq!(atlas.metrics.distance_field, distance);
            assert!(atlas.pixels.as_raw().iter().any(|&pixel| pixel > 128));
            save_atlas(root.path(), name, &atlas)?;
            assert!(root.path().join(name).join("glyphs.rffont").is_file());
            assert!(root.path().join(name).join("glyphs.png").is_file());
        }
        Ok(())
    }
}
