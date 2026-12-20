use super::*;
use glam::Vec3;

#[derive(Clone, Copy)]
struct Section {
    distance: f32,
    sides: [Vec3; 2],
}

/// Keep the original miter, interpolated height and depth at every sample.
/// The base renderer emits six vertices per quad, sometimes already split
/// at a texture seam. Both halves represent the same continuous strip.
fn sampled_sections(vertices: &[Vec3]) -> Vec<Section> {
    let mut sections = Vec::with_capacity(vertices.len() / 6 + 1);
    let mut distance = 0.;
    let first = [vertices[0], vertices[5]];
    sections.push(Section {
        distance,
        sides: first,
    });
    let mut previous = (first[0] + first[1]).truncate() * 0.5;
    for quad in vertices.chunks_exact(6) {
        let sides = [quad[1], quad[2]];
        let center = (sides[0] + sides[1]).truncate() * 0.5;
        let length = center.distance(previous);
        if length > 1e-7 {
            distance += length;
            sections.push(Section { distance, sides });
            previous = center;
        }
    }
    sections
}

fn emit_span(
    out: &mut SpriteShapeMesh2D,
    start: usize,
    sections: &[Section],
    interval: [f32; 2],
    uv: [f32; 4],
    color: [u8; 4],
) -> Result<()> {
    let [x, y] = interval;
    let [u0, v0, u1, v1] = uv;
    if y - x <= 1e-7 {
        return Ok(());
    }
    let first = sections
        .partition_point(|p| p.distance <= x)
        .saturating_sub(1);
    for pair in sections[first..].windows(2) {
        let (a, b) = (pair[0], pair[1]);
        if a.distance >= y {
            break;
        }
        let lo = x.max(a.distance);
        let hi = y.min(b.distance);
        if hi <= lo {
            continue;
        }
        ensure!(
            out.positions.len() - start + 6 <= u16::MAX as usize,
            "Too many vertices in sprite shape edge"
        );
        for (d, side, v) in [
            (lo, 0, v1),
            (hi, 0, v1),
            (hi, 1, v0),
            (lo, 0, v1),
            (hi, 1, v0),
            (lo, 1, v0),
        ] {
            let f = (d - a.distance) / (b.distance - a.distance);
            let u = u0 + (u1 - u0) * ((d - x) / (y - x));
            out.indices.push((out.positions.len() - start) as u16);
            out.positions.push(a.sides[side].lerp(b.sides[side], f));
            out.uv.push(Vec2::new(u, v));
            out.colors.push(color);
        }
    }
    Ok(())
}

/// Rebuild strips after the corner footprints have been chosen.
/// Every cap is emitted once, even when the middle of the sprite repeats.
pub(super) fn trim(
    mesh: &mut SpriteShapeMesh2D,
    source: &Spline2D,
    style: SpriteShapeStyle2D,
    profile: &SpriteShapeProfile2D,
    cuts: &[f32],
    adaptive: bool,
) -> Result<()> {
    let count = source.point_count();
    let mut out = SpriteShapeMesh2D::default();
    out.layout = mesh.layout;
    let mut offset = 0;
    for (n, &seg) in mesh.segments.iter().enumerate() {
        let end = offset + seg.vertex_count;
        let range = offset..end;
        offset = end;
        let Some(i) = usize::try_from(seg.geometry_index - 1)
            .ok()
            .filter(|i| *i < count)
        else {
            copy_section(mesh, &mut out, n, range);
            continue;
        };
        let j = (i + 1) % count;
        let sprite = usize::try_from(seg.sprite_index)
            .ok()
            .filter(|&s| s < profile.sprites.len());
        let Some(slot) = sprite else {
            copy_section(mesh, &mut out, n, range);
            // Corner sprites share the texture table, but they are never edge fallbacks.
            out.segments.last_mut().unwrap().sprite_index = -2; // -1 is reserved for fill.
            *out.textured.last_mut().unwrap() = false;
            continue;
        };
        let a = source.node(i).unwrap();
        let b = source.node(j).unwrap();
        let caps = if profile.use_sprite_borders {
            profile.edge_borders.get(slot).copied().unwrap_or_default()
        } else {
            Vec2::ZERO
        };
        if cuts[i] == 0. && cuts[j] == 0. && caps == Vec2::ZERO && !adaptive {
            copy_section(mesh, &mut out, n, range);
            continue;
        }
        let sections = if a.mode == TangentMode2D::Linear && b.mode == TangentMode2D::Linear {
            let delta = source.points[j] - source.points[i];
            let length = delta.length();
            let span = length - cuts[i] - cuts[j];
            if span <= 1e-6 {
                continue;
            }
            let dir = delta / length;
            let left = source.points[i] + dir * cuts[i];
            let right = source.points[j] - dir * cuts[j];
            let normal = dir.perp() * style.width * 0.5;
            let side_a = if cuts[i] > 0. {
                normal * a.height
            } else {
                (mesh.positions[range.start + 5] - mesh.positions[range.start]).truncate() * 0.5
            };
            let side_b = if cuts[j] > 0. {
                normal * b.height
            } else {
                (mesh.positions[range.end - 4] - mesh.positions[range.end - 5]).truncate() * 0.5
            };

            vec![
                Section {
                    distance: 0.,
                    sides: [
                        (left - side_a).extend(a.depth),
                        (left + side_a).extend(a.depth),
                    ],
                },
                Section {
                    distance: span,
                    sides: [
                        (right - side_b).extend(b.depth),
                        (right + side_b).extend(b.depth),
                    ],
                },
            ]
        } else {
            sampled_sections(&mesh.positions[range.clone()])
        };
        let span = sections.last().unwrap().distance;
        if span <= 1e-6 {
            continue;
        }
        let pixels = profile.sprites[slot]
            .image_arc()
            .map_or(1., |image| image.width.max(1) as f32);
        ensure!(
            caps.is_finite() && caps.min_element() >= 0. && caps.element_sum() < pixels,
            "Invalid edge sprite borders"
        );
        let uv_caps = caps / pixels;
        let mut widths = uv_caps * style.edge_repeat;
        if widths.element_sum() > span {
            widths *= span / widths.element_sum();
        }
        let middle = (span - widths.element_sum()).max(0.);
        let pitch = (1. - uv_caps.element_sum()) * style.edge_repeat;
        let repeats = if adaptive {
            (middle / pitch).floor().max(1.)
        } else {
            (middle / pitch).ceil().max(1.)
        };
        ensure!(repeats <= 10920., "Too many repeated sprites in one edge");
        let step = if adaptive { middle / repeats } else { pitch };
        let [u0, v0, u1, v1] = source
            .edge_sprites
            .get(slot)
            .copied()
            .or(style.edge_uv)
            .unwrap_or([0., 0., 1., 1.]);
        let start = out.positions.len();
        let mut quad = |x: f32, y: f32, u: f32, v: f32| {
            emit_span(
                &mut out,
                start,
                &sections,
                [x, y],
                [u0 + (u1 - u0) * u, v0, u0 + (u1 - u0) * v, v1],
                mesh.colors[range.start],
            )
        };
        quad(0., widths.x, 0., uv_caps.x)?;
        if middle > 1e-7 {
            for k in 0..repeats as usize {
                let x = k as f32 * step;
                let y = ((k + 1) as f32 * step).min(middle);
                let u = uv_caps.x + (1. - uv_caps.element_sum()) * ((y - x) / step).clamp(0., 1.);
                quad(widths.x + x, widths.x + y, uv_caps.x, u)?;
            }
        }
        quad(span - widths.y, span, 1. - uv_caps.y, 1.)?;
        let size = out.positions.len() - start;
        out.segments.push(ShapeSegment2D {
            vertex_count: size,
            index_count: size,
            ..seg
        });
        out.textured.push(mesh.textured[n]);
    }
    out.count = out.positions.len();
    *mesh = out;
    Ok(())
}
fn copy_section(
    mesh: &SpriteShapeMesh2D,
    out: &mut SpriteShapeMesh2D,
    n: usize,
    r: std::ops::Range<usize>,
) {
    out.positions.extend_from_slice(&mesh.positions[r.clone()]);
    out.indices.extend_from_slice(&mesh.indices[r.clone()]);
    out.uv.extend_from_slice(&mesh.uv[r.clone()]);
    out.colors.extend_from_slice(&mesh.colors[r]);
    out.segments.push(mesh.segments[n]);
    out.textured.push(mesh.textured[n]);
}
