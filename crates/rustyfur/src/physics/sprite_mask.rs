use crate::{
    assets::TextureAsset,
    components::{PolygonCollider2D, Sprite},
    object_components::CompoundCollider2D,
};
use anyhow::{ensure, Context};
use glam::Vec2;
use std::collections::BTreeMap;

impl CompoundCollider2D {
    /// Builds filled collision polygons for texels whose alpha exceeds the threshold.
    /// UVs delimit a pixel-aligned atlas region. The output follows the sprite's
    /// size, pivot and horizontal flip in local XY space.
    pub fn from_sprite_alpha(
        sprite: Sprite,
        image: &TextureAsset,
        threshold: u8,
    ) -> anyhow::Result<Self> {
        let grid = sprite.slice_grid();
        ensure!(
            sprite.nine_slice.is_none() || grid.is_some(),
            "Invalid sprite borders"
        );
        ensure!(
            sprite.size.is_finite() && sprite.size.min_element() > 0. && sprite.pivot.is_finite(),
            "Invalid sprite dimensions"
        );
        ensure!(
            sprite.uv.iter().all(|v| (0.0..=1.0).contains(v)),
            "Invalid UV bounds"
        );
        let [u, v, s, t] = sprite.uv;
        let x0 = (u * image.width as f32).round() as u32;
        let x1 = (s * image.width as f32).round() as u32;
        let y0 = (v * image.height as f32).round() as u32;
        let y1 = (t * image.height as f32).round() as u32;
        ensure!(x0 < x1 && y0 < y1, "Empty sprite texture region");
        let mut result = Self::default();
        let mut active = BTreeMap::new();
        let point = |x: u32, y: u32| {
            let x = (x - x0) as f32 / (x1 - x0) as f32;
            let y = (y - y0) as f32 / (y1 - y0) as f32;
            (Vec2::new(if sprite.flip_x { 1. - x } else { x }, 1. - y) - sprite.pivot) * sprite.size
        };
        let mut emit = |(left, right), top, bottom| -> anyhow::Result<()> {
            let (lo, hi) = if let Some([xs, ys, us, vs]) = grid {
                let Some((x0, x1)) = slice_interval(xs, us, left, right, image.width) else {
                    return Ok(());
                };
                let Some((y0, y1)) = slice_interval(ys, vs, top, bottom, image.height) else {
                    return Ok(());
                };
                (Vec2::new(x0, y0), Vec2::new(x1, y1))
            } else {
                let a = point(left, top);
                let b = point(right, bottom);
                (a.min(b), a.max(b))
            };
            let poly = PolygonCollider2D {
                extra_paths: Vec::new(),
                no_paths: false,
                points: vec![lo, Vec2::new(hi.x, lo.y), hi, Vec2::new(lo.x, hi.y)],
            };
            poly.validate()?;
            result.polygons.push(poly);
            Ok(())
        };
        for y in y0..y1 {
            let mut next = BTreeMap::new();
            let mut start = None;
            for x in x0..x1 {
                let solid =
                    image.get_pixel(x, y).context("Incomplete sprite pixels")?[3] > threshold;
                match (start, solid) {
                    (None, true) => start = Some(x),
                    (Some(left), false) => {
                        let run = (left, x);
                        next.insert(run, active.remove(&run).unwrap_or(y));
                        start = None;
                    }
                    _ => {}
                }
            }
            if let Some(left) = start {
                let run = (left, x1);
                next.insert(run, active.remove(&run).unwrap_or(y));
            }
            for (run, top) in active {
                emit(run, top, y)?;
            }
            active = next;
        }
        for (run, top) in active {
            emit(run, top, y1)?;
        }
        Ok(result)
    }
}

/// Invert each visible piece of the renderer's monotone UV mapping.
/// The middle piece can disappear when the sprite is smaller than its borders.
fn slice_interval(
    coords: [f32; 4],
    uv: [f32; 4],
    from: u32,
    to: u32,
    size: u32,
) -> Option<(f32, f32)> {
    let mut lo = f32::INFINITY;
    let mut hi = f32::NEG_INFINITY;
    for i in 0..3 {
        let start = coords[i];
        let end = coords[i + 1];
        if end <= start {
            continue;
        }
        let pixel = |coord: f32| {
            let p = coord * size as f32;
            if (p - p.round()).abs() <= 2. * f32::EPSILON * size as f32 {
                p.round()
            } else {
                p
            }
        };
        let a = pixel(uv[i]);
        let b = pixel(uv[i + 1]);
        let (l, r) = if a == b {
            if a < from as f32 || a >= to as f32 {
                continue;
            }
            (0., 1.)
        } else {
            let u = (from as f32 - a) / (b - a);
            let v = (to as f32 - a) / (b - a);
            (u.min(v).max(0.), u.max(v).min(1.))
        };
        if r <= l {
            continue;
        }
        lo = lo.min(start + (end - start) * l);
        hi = hi.max(start + (end - start) * r);
    }
    (hi > lo).then_some((lo, hi))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        components::Transform,
        physics::{PhysicsFilter2D, PhysicsQuery2D},
    };
    #[test]
    fn sliced_alpha_uses_rendered_borders_and_skips_collapsed_center() -> anyhow::Result<()> {
        use crate::components::SpriteSlice2D;
        let mut sprite = Sprite::solid(Vec2::new(10., 7.), [1.; 4]);
        sprite.pivot = Vec2::ZERO;
        sprite.uv = [0., 0., 1., 1.];
        sprite.nine_slice = Some(SpriteSlice2D {
            reference_size: Vec2::new(5., 3.),
            borders: [1., 2., 1., 1.],
        });
        let mut image = TextureAsset {
            width: 5,
            height: 3,
            rgba: vec![0; 60],
        };
        image.rgba[4 * 6 + 3] = 255;
        for (flip, x0, x1) in [(false, 1., 4.5), (true, 5.5, 9.)] {
            sprite.flip_x = flip;
            let mask = CompoundCollider2D::from_sprite_alpha(sprite, &image, 20)?;
            assert_eq!(mask.polygons.len(), 1);
            let p = &mask.polygons[0].points;
            assert!(p[0].abs_diff_eq(Vec2::new(x0, 1.), 1e-5));
            assert!(p[2].abs_diff_eq(Vec2::new(x1, 6.), 1e-5));
        }
        sprite.size = Vec2::new(1.5, 1.);
        assert!(CompoundCollider2D::from_sprite_alpha(sprite, &image, 20)?
            .polygons
            .is_empty());
        image.rgba[3] = 255;
        let mask = CompoundCollider2D::from_sprite_alpha(sprite, &image, 20)?;
        assert_eq!(mask.polygons.len(), 1);
        assert!(mask.polygons[0].points[0].abs_diff_eq(Vec2::new(1., 0.5), 1e-5));
        Ok(())
    }

    #[test]
    fn cropped_flipped_mask_preserves_holes_and_separate_islands() -> anyhow::Result<()> {
        let alpha = [
            0, 255, 255, 255, 0, 180, 0, 255, 20, 255, 0, 0, 0, 255, 255, 255, 0, 0,
        ];
        let image = TextureAsset {
            width: 6,
            height: 3,
            rgba: alpha.into_iter().flat_map(|a| [0, 0, 0, a]).collect(),
        };
        let mut sprite = Sprite::solid(Vec2::new(5., 3.), [1.; 4]);
        sprite.uv = [1. / 6., 0., 1., 1.];
        sprite.pivot = Vec2::ZERO;
        sprite.flip_x = true;
        let mask = CompoundCollider2D::from_sprite_alpha(sprite, &image, 20)?;
        let mut world = hecs::World::new();
        let e = world.spawn((Transform::default(), mask));
        let q = PhysicsQuery2D::new(&world);
        for y in 0..3 {
            for x in 0..5 {
                let point = Vec2::new(4.5 - x as f32, 2.5 - y as f32);
                assert_eq!(
                    q.overlap_point(point, PhysicsFilter2D::default())
                        .contains(&e),
                    alpha[y * 6 + 1 + x] > 20
                );
            }
        }
        Ok(())
    }
}
