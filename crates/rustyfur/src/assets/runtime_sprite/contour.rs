//! Generate the tight mesh and fallback physics from the same padded
//! pixel contours. Pixel-space coordinates keep narrow features independent
//! of the atlas dimensions and pixels per unit.
use super::{alpha_contours, expand_outline, Vec2};
use tess2_rust::{ElementType, Tessellator, WindingRule};

pub(super) fn outlines(mask: Vec<bool>, w: u32, h: u32, padding: usize) -> Vec<Vec<Vec2>> {
    let expanded = expand_outline(mask, w as usize, h as usize, padding);
    let mut paths = alpha_contours(&expanded, w, h, Vec2::new(w as f32, h as f32), Vec2::ZERO);
    for path in &mut paths {
        for p in path.iter_mut() {
            *p = p.round();
        }
    }
    // A single transparent texel left after dilation does not form a
    // physics hole. A positive one-texel island is still drawable.
    paths.retain(|p| {
        let area: f64 = p
            .iter()
            .zip(p.iter().cycle().skip(1))
            .map(|(a, b)| a.as_dvec2().perp_dot(b.as_dvec2()))
            .sum();
        area > 0. || area < -2.
    });
    // Never bridge separate islands or close an interior loop. For one
    // nearly convex island the supporting edges replace pixel staircases
    // without cutting into an opaque pixel.
    if paths.len() == 1 {
        crate::physics::smooth_pixel_hull(&mut paths[0]);
    } else {
        if padding == 2 {
            for path in &mut paths {
                if let Some(strip) = super::strip::padded_island(path) {
                    *path = strip;
                }
            }
        }
        // Physics shapes follow the bottom-up pixel scan, then X on ties.
        paths.sort_by_cached_key(|path| path.iter().map(|p| (p.y as u32, p.x as u32)).min());
    }
    paths
}

pub(super) fn mesh(paths: &[Vec<Vec2>], size: Vec2) -> Option<Vec<Vec<Vec2>>> {
    if paths.is_empty() {
        return None;
    }
    let mut tess = Tessellator::new();
    for p in paths {
        let coords: Vec<_> = p.iter().flat_map(|v| [v.x as f64, v.y as f64]).collect();
        tess.add_contour(2, &coords);
    }
    if !tess.tessellate(WindingRule::Odd, ElementType::Polygons, 3, 2, None) {
        return None;
    }
    let coords = tess.vertices();
    let mut output = Vec::with_capacity(tess.element_count());
    let mut area = 0f64;
    for tri in tess.elements().chunks_exact(3) {
        let vertex = |i: usize| {
            let at = (tri[i] as usize).checked_mul(2)?;
            Some(Vec2::new(
                *coords.get(at)? as f32,
                *coords.get(at + 1)? as f32,
            ))
        };
        let [a, b, c] = [vertex(0)?, vertex(1)?, vertex(2)?];
        let cross = (b - a).as_dvec2().perp_dot((c - a).as_dvec2());
        if cross == 0. {
            continue;
        }
        area += cross.abs();
        let mut face = vec![a / size, b / size, c / size];
        if cross < 0. {
            face.swap(1, 2);
        }
        output.push(face);
    }
    let expected: f64 = paths
        .iter()
        .map(|p| {
            p.iter()
                .zip(p.iter().cycle().skip(1))
                .map(|(a, b)| a.as_dvec2().perp_dot(b.as_dvec2()))
                .sum::<f64>()
        })
        .sum();
    (expected > 0. && (area - expected).abs() < 0.001).then_some(output)
}
#[cfg(test)]
mod tests {
    use super::super::{RuntimeSprite2D, SpriteCreate2D, TextureAsset};
    use super::*;

    fn covers(faces: &[Vec<Vec2>], p: Vec2) -> bool {
        faces.iter().any(|face| {
            face.iter()
                .zip(face.iter().cycle().skip(1))
                .all(|(&a, &b)| (b - a).perp_dot(p - a) >= -1e-7)
        })
    }

    #[test]
    fn player_silhouettes_match_extents_and_holes_and_retain_all_opaque_pixels(
    ) -> anyhow::Result<()> {
        let mut exact = 0;
        let mut total = 0;
        for line in include_str!("unity_contours.txt").lines() {
            let (mode, data) = line.split_once(' ').unwrap();
            let mode = mode.parse::<i32>()?;
            let r = 5 + 4 * (mode % 6);
            let mut tex = TextureAsset {
                width: 64,
                height: 64,
                rgba: vec![0; 64 * 64 * 4],
            };
            let mut pixels = vec![];
            for x in 0i32..64 {
                for y in 0i32..64 {
                    let (dx, dy) = (x - 32, y - 32);
                    let d = dx * dx + dy * dy;
                    let on = match mode / 6 {
                        0 => d <= r * r,
                        1 => dx.abs() + dy.abs() <= r,
                        2 => dx * dx + 4 * dy * dy <= r * r,
                        3 => d <= r * r && d > r * r / 4,
                        4 => dx.abs() <= r && dy.abs() <= r,
                        _ => dx.abs() <= r && dy.abs() <= r && (dx < 0 || dy < 0),
                    };
                    if on {
                        tex.set_pixel(x as u32, (63 - y) as u32, [255; 4])?;
                        pixels.push(Vec2::new(x as f32 + 0.5, y as f32 + 0.5) / 64.);
                    }
                }
            }
            let mut cfg = SpriteCreate2D::new([0, 0, 64, 64], Vec2::ZERO);
            cfg.pixels_per_unit = 1.;
            cfg.fallback_physics = true;
            let sprite = RuntimeSprite2D::create(tex.into(), cfg)?;
            let faces = sprite.geometry.as_ref().unwrap();
            for p in pixels {
                assert!(covers(faces, p), "{line} {p}");
            }
            let mut paths = data.split(" / ");
            let outer: Vec<_> = paths
                .next()
                .unwrap()
                .split_whitespace()
                .map(|s| {
                    let (x, y) = s.split_once(',').unwrap();
                    Vec2::new(x.parse().unwrap(), y.parse().unwrap())
                })
                .collect();
            let holes = paths.count();
            assert_eq!(sprite.physics_shape_count(), 1 + holes, "{line}");
            if mode / 6 == 3 {
                assert_eq!(covers(faces, Vec2::splat(32.5 / 64.)), holes == 0);
            }
            let path = sprite.physics_shape(0).unwrap();
            let bounds = |p: &[Vec2]| {
                (
                    p.iter().copied().reduce(Vec2::min),
                    p.iter().copied().reduce(Vec2::max),
                )
            };
            assert_eq!(bounds(&outer), bounds(path), "{line}");
            let verts: Vec<_> = faces.iter().flatten().map(|v| *v * 64.).collect();
            assert_eq!(bounds(&outer), bounds(&verts), "{line}");
            exact += usize::from(path == outer);
            total += 1;
        }
        assert_eq!(total, 36);
        println!("sprite contour extents {total} exact outer {exact}");
        Ok(())
    }
}
