use super::CanvasImage2D;
use glam::Vec2;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum CanvasImageMode {
    #[default]
    Simple,
    Sliced,
    Tiled,
}

impl CanvasImage2D {
    pub fn preferred_size(&self, sprite_pixels: Vec2, reference_pixels_per_unit: f32) -> Vec2 {
        if sprite_pixels.min_element() <= 0. {
            return Vec2::ZERO;
        }
        let [left, right, bottom, top] = self.borders;
        let pixels = match self.mode {
            CanvasImageMode::Simple => sprite_pixels,
            CanvasImageMode::Sliced | CanvasImageMode::Tiled => {
                Vec2::new(left + right, bottom + top)
            }
        };
        pixels / (self.pixels_per_unit / reference_pixels_per_unit)
    }

    /// Build a single mesh so that atlas subregions can tile without sampling adjacent sprites.
    pub(crate) fn mesh(
        &self,
        texture: egui::TextureId,
        area: egui::Rect,
        sprite_pixels: Vec2,
        points_per_pixel: f32,
        tint: egui::Color32,
    ) -> egui::Mesh {
        let [left, right, bottom, top] = self.borders;
        let [u0, v0, u1, v1] = self.uv;
        let tiled = self.mode == CanvasImageMode::Tiled;
        let desired = |length: f32, pixels: f32, borders: f32| {
            let period = (pixels - borders) * points_per_pixel;
            if !tiled || period <= 0. {
                return 1.;
            }
            f64::from(((length - borders * points_per_pixel).max(0.) / period).ceil())
                .clamp(1., 16250.)
        };
        let nx = desired(area.width(), sprite_pixels.x, left + right);
        let ny = desired(area.height(), sprite_pixels.y, bottom + top);
        let bx = usize::from(left > 0.) + usize::from(right > 0.);
        let by = usize::from(bottom > 0.) + usize::from(top > 0.);
        let max_quads = 16250;
        let width_limit = ((max_quads as f64 * (nx + bx as f64) / (ny + by as f64)).sqrt()
            as usize)
            .clamp(bx + 1, max_quads / (by + 1));
        let height_limit = max_quads / width_limit;
        let xs = strips(
            area.width(),
            sprite_pixels.x,
            left,
            right,
            points_per_pixel,
            tiled,
            width_limit - bx,
        );
        let ys = strips(
            area.height(),
            sprite_pixels.y,
            bottom,
            top,
            points_per_pixel,
            tiled,
            height_limit - by,
        );
        let mut mesh = egui::Mesh::with_texture(texture);
        for x in &xs {
            for y in &ys {
                let rect = egui::Rect::from_min_max(
                    area.min + egui::vec2(x.start, area.height() - y.end),
                    area.min + egui::vec2(x.end, area.height() - y.start),
                );
                let uv = egui::Rect::from_min_max(
                    egui::pos2(
                        u0 + (u1 - u0) * x.uv_start,
                        v0 + (v1 - v0) * (1. - y.uv_end),
                    ),
                    egui::pos2(
                        u0 + (u1 - u0) * x.uv_end,
                        v0 + (v1 - v0) * (1. - y.uv_start),
                    ),
                );
                mesh.add_rect_with_uv(rect, uv, tint);
            }
        }
        mesh
    }
}

struct Strip {
    start: f32,
    end: f32,
    uv_start: f32,
    uv_end: f32,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sliced_edges_compress_and_partial_tiles_stay_inside_the_atlas_region() {
        let compressed = strips(3., 12., 2., 4., 1., false, 1000);
        assert_eq!(compressed.len(), 2);
        assert_eq!((compressed[0].end, compressed[1].start), (1., 1.));

        let repeated = strips(21., 12., 2., 4., 1., true, 1000);
        assert_eq!(repeated.len(), 5);
        assert_eq!((repeated[3].start, repeated[3].end), (14., 17.));
        assert!((repeated[3].uv_end - 5. / 12.).abs() < 1e-6);
        assert_eq!(repeated[4].end, 21.);
    }
}

fn strips(
    length: f32,
    pixels: f32,
    leading: f32,
    trailing: f32,
    scale: f32,
    tiled: bool,
    limit: usize,
) -> Vec<Strip> {
    let mut result = Vec::new();
    if length <= 0. || pixels <= 0. || scale <= 0. {
        return result;
    }
    let borders = leading + trailing;
    let uv_scale = if borders > pixels {
        1. / borders
    } else {
        1. / pixels
    };
    let u = leading * uv_scale;
    let v = 1. - trailing * uv_scale;
    let edge_scale = if borders > 0. {
        scale.min(length / borders)
    } else {
        scale
    };
    let a = leading * edge_scale;
    let b = (length - trailing * edge_scale).max(a);
    if a > 0. {
        result.push(Strip {
            start: 0.,
            end: a,
            uv_start: 0.,
            uv_end: u,
        });
    }
    if b > a {
        let width = b - a;
        // Bound mesh allocation when tiny source regions tile over a large canvas.
        let step = if tiled && pixels > borders {
            ((pixels - borders) * scale).max(width / limit as f32)
        } else {
            width
        };
        let count = (width / step).ceil().clamp(1., limit as f32) as usize;
        for i in 0..count {
            let start = a + i as f32 * step;
            let end = if i + 1 == count {
                b
            } else {
                (start + step).min(b)
            };
            if end > start {
                result.push(Strip {
                    start,
                    end,
                    uv_start: u,
                    uv_end: u + (v - u) * ((end - start) / step).min(1.),
                });
            }
        }
    }
    if length > b {
        result.push(Strip {
            start: b,
            end: length,
            uv_start: v,
            uv_end: 1.,
        });
    }
    result
}
