use crate::{
    assets::runtime_sprite::{alpha_contours, RuntimeSprite2D},
    components::PolygonCollider2D,
};
use anyhow::{ensure, Result};
use glam::Vec2;

impl PolygonCollider2D {
    /// Prefer the sprite's authored collision outlines when available.
    pub fn create_from_sprite(
        &mut self,
        sprite: &RuntimeSprite2D,
        detail: f32,
        alpha_tolerance: u8,
        hole_detection: bool,
    ) -> Result<bool> {
        self.create_from_sprite_with_shapes(sprite, detail, alpha_tolerance, hole_detection, true)
    }

    pub fn create_from_sprite_with_shapes(
        &mut self,
        sprite: &RuntimeSprite2D,
        detail: f32,
        alpha_tolerance: u8,
        hole_detection: bool,
        use_physics_shapes: bool,
    ) -> Result<bool> {
        let paths = if use_physics_shapes && sprite.physics_shape_count() > 0 {
            (0..sprite.physics_shape_count())
                .map(|i| sprite.physics_shape(i).unwrap().to_vec())
                .collect::<Vec<_>>()
        } else {
            ensure!(detail.is_finite(), "Invalid outline detail");
            let [x, y, w, h] = sprite.rect;
            let image = &sprite.texture;
            ensure!(
                w > 0 && h > 0 && y <= image.height && h <= image.height - y,
                "Invalid sprite rect"
            );
            let mut mask: Vec<_> = image
                .get_pixels32([x, image.height - y - h], [w, h])?
                .into_iter()
                .map(|pixel| pixel[3] > alpha_tolerance)
                .collect();
            if !hole_detection {
                fill_holes(&mut mask, w as usize, h as usize);
            }
            let size = Vec2::new(w as f32, h as f32);
            let mut loops = alpha_contours(&mask, w, h, size, Vec2::ZERO);
            // Tiny disconnected islands are discarded in pixel space, before
            // pivot and unit conversion. A 1x4 strip and a 2x2 square survive.
            loops.retain(|p| signed_area_twice(p).abs() >= 7.9999);
            for points in &mut loops {
                if points.len() > 4 && !corner_cut(points, detail) && !collapse_diagonals(points) {
                    let tolerance = 0.5 + (1. - detail.clamp(0., 1.)) * 1.5;
                    simplify(points, tolerance);
                }
                for point in points {
                    *point = (*point / size - sprite.sprite.pivot) * sprite.sprite.size;
                }
            }
            loops
        };
        let mut paths = paths.into_iter();
        let Some(points) = paths.next() else {
            self.create_primitive(5)?;
            return Ok(false);
        };
        let candidate = Self {
            points,
            extra_paths: paths.collect(),
            no_paths: false,
        };
        candidate.validate()?;
        *self = candidate;
        Ok(true)
    }
}

/// A six-corner orthogonal island has exactly one inward corner. Work
/// in pixel coordinates before pivot and pixels-per-unit conversion.
fn corner_cut(path: &mut Vec<Vec2>, detail: f32) -> bool {
    if path.len() != 6 || signed_area_twice(path) <= 0. {
        return false;
    }
    let edge = |i: usize| path[(i + 1) % 6] - path[i];
    if (0..6).any(|i| edge(i).x != 0. && edge(i).y != 0.) {
        return false;
    }
    let Some(i) = (0..6).find(|&i| edge((i + 5) % 6).perp_dot(edge(i)) < 0.) else {
        return false;
    };
    let (incoming, outgoing) = (-edge((i + 5) % 6), edge(i));
    let (a, b) = (incoming.length().round(), outgoing.length().round());
    let full = detail >= 1.;
    if thin_inset(path, i, incoming, outgoing, full) {
        return true;
    }
    if full && a >= 3. && b >= 2. {
        path[i] += if a > b {
            incoming.normalize()
        } else {
            outgoing.normalize()
        };
    } else {
        path.remove(i);
    }
    let bottom = (0..path.len())
        .min_by(|&a, &b| {
            path[a]
                .y
                .total_cmp(&path[b].y)
                .then(path[a].x.total_cmp(&path[b].x))
        })
        .unwrap();
    path.rotate_left(bottom);
    if path.len() == 6 {
        path.rotate_right(1);
    }
    true
}

/// Approximate pixel smoothing on a long edge with a one- or two-pixel
/// inset. Work in the local frame of the corner for all four orientations.
fn thin_inset(path: &mut Vec<Vec2>, i: usize, incoming: Vec2, outgoing: Vec2, full: bool) -> bool {
    let width = incoming.length().round();
    let depth = outgoing.length().round();
    if width > 2. || width < 1. || depth < 1. {
        return false;
    }
    let lo = path.iter().copied().reduce(Vec2::min).unwrap();
    let hi = path.iter().copied().reduce(Vec2::max).unwrap();
    let along = (outgoing / depth).round();
    let across = (incoming / width).round();
    let span = (hi - lo).dot(along.abs()).round();
    if span < 12. || span - depth < 2. {
        return false;
    }
    // When the two runs are balanced the midpoint of a one-pixel step
    // falls on the diagonal, even at maximum detail.
    let centered = width == 1. && (2. * depth - span - 1.).abs() <= 1.;
    let threshold = if width == 1. {
        0.235 * span + 1.65
    } else {
        0.2 * span + 2. - (span - 46.).max(0.) * 0.019
    };
    if !centered && (full || depth <= threshold) {
        return false;
    }
    let outside = path[i] + incoming + outgoing;
    let mut corners = vec![lo, Vec2::new(hi.x, lo.y), hi, Vec2::new(lo.x, hi.y)];
    let Some(idx) = corners.iter().position(|v| v.abs_diff_eq(outside, 0.001)) else {
        return false;
    };
    if centered {
        corners[idx] = path[i] + outgoing;
    } else if width == 2. {
        // For short runs retain a bevel instead of extending a full rectangle.
        let remaining = span - depth;
        let min_run = if span >= 66. {
            14.
        } else {
            13. + ((37. - span) / 6.).ceil().clamp(0., 2.)
        };
        if span < 30.
            || depth < 11f32.max((12. - (span - 32.) * 0.45).round())
            || remaining < min_run
        {
            // Pixel-space approximation calibrated on the Unity bevel sweep.
            // The short-run term scales with the span. The reciprocal
            // correction decays for large masks. Both lengths are >= 2.
            let short_run = if remaining < min_run {
                span * (0.09221 + 0.6284 / (remaining + 1.2762).sqrt()) - 0.554
                    + (1.7341 * remaining - 3.588) / span
                    + 1.904 / remaining
            } else {
                0.
            };
            let bevel = (2. + span * 0.195 + 0.005 * (remaining - depth).max(0.))
                .max(short_run)
                .round()
                .min(depth);
            corners[idx] = outside - across;
            corners.insert(idx, outside - along * bevel);
        }
    }
    if centered || idx == 2 || (idx == 0 && corners.len() == 5) {
        corners.rotate_left(1);
    }
    *path = corners;
    true
}

/// A staircase is safe to replace only if every corner of the original
/// run stays within one pixel of its supporting edge. Follow the input
/// loop in order so an inward slit cannot pass the test on a nearby edge.
pub(crate) fn smooth_pixel_hull(points: &mut Vec<Vec2>) -> bool {
    if points.len() < 8 || signed_area_twice(points) <= 0. {
        return false;
    }
    let mut hull = super::paths::convex_hull(points.clone());
    if hull.len() < 3 || hull.len() >= points.len() {
        return false;
    }
    let Some(mut i) = points.iter().position(|p| *p == hull[0]) else {
        return false;
    };
    let mut walked = 0;
    for (&a, &b) in hull.iter().zip(hull.iter().cycle().skip(1)) {
        let edge = b - a;
        let mut last = 0.;
        while points[i] != b {
            if walked >= points.len() {
                return false;
            }
            let delta = points[i] - a;
            let progress = delta.dot(edge);
            if progress < last
                || progress > edge.length_squared()
                || edge.perp_dot(delta).abs() > edge.length() + 0.0001
            {
                return false;
            }
            last = progress;
            i = (i + 1) % points.len();
            walked += 1;
        }
    }
    if walked != points.len() {
        return false;
    }
    let start = (0..hull.len())
        .max_by(|&a, &b| {
            hull[a]
                .y
                .total_cmp(&hull[b].y)
                .then(hull[b].x.total_cmp(&hull[a].x))
        })
        .unwrap();
    hull.rotate_left(start);
    *points = hull;
    true
}

fn signed_area_twice(points: &[Vec2]) -> f64 {
    points
        .iter()
        .zip(points.iter().cycle().skip(1))
        .map(|(a, b)| a.as_dvec2().perp_dot(b.as_dvec2()))
        .sum()
}

/// A diagonal in a binary image is a staircase. When the hull joins only
/// adjacent or diagonally adjacent pixel corners, preserve its one-pixel
/// end caps instead of losing them to length-based simplification.
fn collapse_diagonals(points: &mut Vec<Vec2>) -> bool {
    if points.len() < 8 {
        return false;
    }
    let mut hull = super::paths::convex_hull(points.clone());
    if hull.len() < 3 {
        return false;
    }
    let mut steps = 0.;
    for (&a, &b) in hull.iter().zip(hull.iter().cycle().skip(1)) {
        let d = (b - a).abs();
        if d.min_element() < 1e-4 {
            continue;
        }
        if (d.x - d.y).abs() > 1e-4 {
            return false;
        }
        steps += d.x;
    }
    let area = signed_area_twice(points);
    if steps < 2. || (signed_area_twice(&hull) - area.abs() - steps as f64).abs() > 0.001 {
        return false;
    }
    if area < 0. {
        hull.reverse();
    }
    let start = (0..hull.len())
        .max_by(|&a, &b| {
            hull[a]
                .y
                .total_cmp(&hull[b].y)
                .then(hull[b].x.total_cmp(&hull[a].x))
        })
        .unwrap();
    hull.rotate_left(start);
    *points = hull;
    true
}

// Mark transparent pixels reachable from the outside. Filling the complement
// also removes redundant nested islands when holes are disabled.
fn fill_holes(mask: &mut [bool], w: usize, h: usize) {
    let mut exterior = vec![false; mask.len()];
    let mut stack = Vec::new();
    let mut visit = |i: usize, stack: &mut Vec<usize>| {
        if !mask[i] && !exterior[i] {
            exterior[i] = true;
            stack.push(i);
        }
    };
    for x in 0..w {
        visit(x, &mut stack);
        visit(x + (h - 1) * w, &mut stack);
    }
    for y in 0..h {
        visit(y * w, &mut stack);
        visit(y * w + w - 1, &mut stack);
    }
    while let Some(i) = stack.pop() {
        if i % w != 0 {
            visit(i - 1, &mut stack);
        }
        if i % w != w - 1 {
            visit(i + 1, &mut stack);
        }
        if i >= w {
            visit(i - w, &mut stack);
        }
        if i + w < mask.len() {
            visit(i + w, &mut stack);
        }
    }
    for (pixel, outside) in mask.iter_mut().zip(exterior) {
        *pixel = !outside;
    }
}

// Closed Douglas-Peucker pass in pixel coordinates. Split at the farthest
// vertex before walking the two arcs, and keep the original if it degenerates.
fn simplify(points: &mut Vec<Vec2>, tolerance: f32) {
    let n = points.len();
    let split = (1..n)
        .max_by(|&a, &b| {
            points[0]
                .distance_squared(points[a])
                .total_cmp(&points[0].distance_squared(points[b]))
        })
        .unwrap();
    let mut keep = vec![false; n];
    keep[0] = true;
    keep[split] = true;
    let mut stack = vec![(0, split), (split, n)];
    while let Some((a, b)) = stack.pop() {
        let start = points[a];
        let delta = points[b % n] - start;
        let mut max = tolerance * tolerance;
        let mut far = None;
        for i in a + 1..b {
            let p = points[i] - start;
            let t = (p.dot(delta) / delta.length_squared()).clamp(0., 1.);
            let d = p.distance_squared(delta * t);
            if d > max {
                max = d;
                far = Some(i);
            }
        }
        if let Some(i) = far {
            keep[i] = true;
            stack.extend([(a, i), (i, b)]);
        }
    }
    let reduced: Vec<_> = points
        .iter()
        .copied()
        .zip(keep)
        .filter_map(|(p, yes)| yes.then_some(p))
        .collect();
    if crate::polygon::decompose(&reduced).is_some() {
        *points = reduced;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::assets::{runtime_sprite::SpriteCreate2D, TextureAsset};
    fn sprite(circle: bool) -> Result<RuntimeSprite2D> {
        let mut image = TextureAsset {
            width: 36,
            height: 38,
            rgba: vec![0; 36 * 38 * 4],
        };
        for y in 0i32..32 {
            for x in 0i32..32 {
                let inside = if circle {
                    (x - 16).pow(2) + (y - 16).pow(2) < 180
                } else {
                    (2..30).contains(&x)
                        && (2..30).contains(&y)
                        && !((9..23).contains(&x) && (9..23).contains(&y))
                };
                if inside {
                    image.set_pixel((x + 1) as u32, (38 - 2 - 1 - y) as u32, [0, 0, 0, 200])?;
                }
            }
        }
        let mut settings = SpriteCreate2D::new([1, 2, 32, 32], Vec2::new(0.25, 0.5));
        settings.pixels_per_unit = 1.;
        RuntimeSprite2D::create(image.into(), settings)
    }
    #[test]
    fn sprite_paths_use_holes_pivot_strict_alpha_and_fallback() -> Result<()> {
        let mut s = sprite(false)?;
        let mut c = PolygonCollider2D::default();
        for detail in [0., 0.5, 1.] {
            for holes in [true, false] {
                assert!(c.create_from_sprite(&s, detail, 20, holes)?);
                assert_eq!(c.path_count(), if holes { 2 } else { 1 });
                assert_eq!(
                    c.points,
                    vec![
                        Vec2::new(22., -14.),
                        Vec2::new(22., 14.),
                        Vec2::new(-6., 14.),
                        Vec2::new(-6., -14.)
                    ]
                );
                assert!(!c.create_from_sprite(&s, detail, 200, holes)?);
                assert_eq!(c.path_count(), 1);
                assert_eq!(c.points.len(), 5);
                assert_eq!(c.points[0], Vec2::Y);
            }
        }
        let triangle = vec![Vec2::NEG_X, Vec2::X, Vec2::Y];
        s.override_physics_shapes(vec![triangle.clone()])?;
        assert!(c.create_from_sprite_with_shapes(&s, 0., 255, false, true)?);
        assert_eq!(c.points, triangle);
        assert!(c.create_from_sprite_with_shapes(&s, 0., 20, true, false)?);
        assert_eq!(c.path_count(), 2);
        Ok(())
    }
    #[test]
    fn higher_detail_keeps_more_round_boundary_vertices() -> Result<()> {
        let s = sprite(true)?;
        let mut c = PolygonCollider2D::default();
        assert!(c.create_from_sprite(&s, 0., 20, true)?);
        let coarse = c.total_point_count();
        assert!(c.create_from_sprite(&s, 1., 20, true)?);
        assert!(c.total_point_count() > coarse);
        Ok(())
    }

    #[test]
    fn rectangular_sprite_corner_detail_matches_unity() {
        let mut matched = 0;
        let original = include_str!("testdata/unity_sprite_notches.txt");
        let extra = include_str!("testdata/unity_thin_notches.txt");
        assert_eq!(original.lines().count(), 610);
        assert_eq!(extra.lines().count(), 3456);
        let bevels = include_str!("testdata/unity_bevels.txt");
        assert_eq!(bevels.lines().count(), 1440);
        let wide = include_str!("testdata/unity_bevels_wide.txt");
        assert_eq!(wide.lines().count(), 1670);
        for (index, row) in original
            .lines()
            .chain(extra.lines())
            .chain(bevels.lines())
            .chain(wide.lines())
            .enumerate()
        {
            let mut values = row.split_whitespace();
            let [l, b, r, t, x, y, g, detail]: [f32; 8] =
                std::array::from_fn(|_| values.next().unwrap().parse().unwrap());
            let mut path = match g as usize {
                0 => [(l, b), (r, b), (r, y), (x, y), (x, t), (l, t)],
                1 => [(l, b), (r, b), (r, t), (x, t), (x, y), (l, y)],
                2 => [(l, b), (x, b), (x, y), (r, y), (r, t), (l, t)],
                _ => [(x, b), (r, b), (r, t), (l, t), (l, y), (x, y)],
            }
            .into_iter()
            .map(|(x, y)| Vec2::new(x, y))
            .collect::<Vec<_>>();
            path.rotate_left(2);
            assert!(corner_cut(&mut path, detail));
            let expected: Vec<_> = values
                .map(|s| {
                    let (x, y) = s.split_once(',').unwrap();
                    Vec2::new(x.parse().unwrap(), y.parse().unwrap())
                })
                .collect();
            if path == expected {
                matched += 1;
            } else {
                assert!(index >= 4066, "notch differs {row}: {path:?}");
                assert_eq!(path.len(), expected.len(), "{row}");
                let error: f32 = path
                    .iter()
                    .zip(&expected)
                    .map(|(p, q)| p.distance(*q))
                    .sum();
                assert!(error <= 1., "{row}: {error} pixels");
            }
        }
        println!("notches {matched}");
        assert!(matched >= 7159);
    }

    #[test]
    fn small_islands_and_diagonal_end_caps_match_unity() -> Result<()> {
        for row in include_str!("testdata/sprite_outlines.tsv").lines() {
            let mut fields = row.split_whitespace();
            let mode = fields.next().unwrap().parse::<i32>()?;
            let detail = fields.next().unwrap().parse::<f32>()?;
            let ok = fields.next() == Some("True");
            let mut image = TextureAsset {
                width: 64,
                height: 64,
                rgba: vec![0; 64 * 64 * 4],
            };
            for x in 0..64i32 {
                for y in 0..64i32 {
                    let dx = x - 32;
                    let dy = y - 32;
                    let on = if mode < 0 {
                        dx.abs() + dy.abs() <= 16
                    } else {
                        (0..=mode % 6).contains(&dx) && (0..=mode / 6).contains(&dy)
                    };
                    if on {
                        image.set_pixel(x as u32, (63 - y) as u32, [255; 4])?;
                    }
                }
            }
            let mut settings = SpriteCreate2D::new([0, 0, 64, 64], Vec2::ZERO);
            settings.pixels_per_unit = 1.;
            settings.mesh_type = crate::assets::runtime_sprite::SpriteMeshType2D::FullRect;
            let sprite = RuntimeSprite2D::create(image.into(), settings)?;
            let mut c = PolygonCollider2D::default();
            assert_eq!(
                c.create_from_sprite_with_shapes(&sprite, detail, 0, true, false)?,
                ok,
                "{row}"
            );
            let expected = fields
                .map(|s| {
                    let (x, y) = s.split_once(',').unwrap();
                    Vec2::new(x.parse().unwrap(), y.parse().unwrap())
                })
                .collect::<Vec<_>>();
            assert_eq!(c.points.len(), expected.len(), "{row} {:?}", c.points);
            assert!(
                c.points
                    .iter()
                    .zip(expected)
                    .all(|(p, v)| p.abs_diff_eq(v, 1e-5)),
                "{row} {:?}",
                c.points
            );
        }
        Ok(())
    }
}
