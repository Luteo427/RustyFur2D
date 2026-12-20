use glam::Vec2;

/// A padded one-texel-wide island has two bevels at each end. A point
/// has one shared end cap. Ignore clipped borders and disconnected runs.
pub(super) fn strip(mask: &[bool], width: u32, height: u32) -> Option<Vec<Vec2>> {
    let w = width as usize;
    let first = mask.iter().position(|v| *v)?;
    let last = mask.iter().rposition(|v| *v)?;
    if first % w != last % w && first / w != last / w {
        return None;
    }
    let x = (first % w) as u32;
    let y = height - 1 - (last / w) as u32;
    let r = (last % w) as u32 + 1;
    let t = height - (first / w) as u32;
    if x < 2 || y < 2 || width - r < 2 || height - t < 2 {
        return None;
    }
    if mask[first..=last].iter().filter(|v| **v).count() != ((r - x) * (t - y)) as usize {
        return None;
    }
    let size = Vec2::new(width as f32, height as f32);
    Some(vertices(x, y, r, t).into_iter().map(|p| p / size).collect())
}

/// Only replace islands with all four uncut two-pixel staircases. Testing
/// every corner keeps nearby slits and incomplete strips out of this path.
pub(super) fn padded_island(path: &[Vec2]) -> Option<Vec<Vec2>> {
    if path.len() != 20 {
        return None;
    }
    let lo = path.iter().copied().reduce(Vec2::min)?;
    let hi = path.iter().copied().reduce(Vec2::max)?;
    let size = hi - lo;
    if size.min_element() != 5. {
        return None;
    }
    // Around each bounding-box corner the distance to the two closest
    // borders alternates between two and three on the dilated boundary.
    for p in path {
        let d = (*p - lo).min(hi - *p);
        if d.max_element() > 2. || !(2.0..=3.0).contains(&(d.x + d.y)) {
            return None;
        }
    }
    let area: f64 = path
        .iter()
        .zip(path.iter().cycle().skip(1))
        .map(|(a, b)| a.as_dvec2().perp_dot(b.as_dvec2()))
        .sum();
    if area != 2. * (size.x as f64 * size.y as f64 - 12.) {
        return None;
    }
    Some(vertices(
        lo.x as u32 + 2,
        lo.y as u32 + 2,
        hi.x as u32 - 2,
        hi.y as u32 - 2,
    ))
}

fn vertices(x: u32, y: u32, r: u32, t: u32) -> Vec<Vec2> {
    let vertices = if r - x == 1 && t - y == 1 {
        vec![
            (x, y - 2),
            (r + 2, y - 1),
            (r + 2, t + 1),
            (x, t + 2),
            (x - 2, t),
        ]
    } else if r - x == 1 {
        vec![
            (x - 2, y),
            (x, y - 2),
            (r + 2, y - 1),
            (r + 2, t),
            (r, t + 2),
            (x - 2, t + 1),
        ]
    } else {
        vec![
            (x - 2, t),
            (x - 1, y - 2),
            (r, y - 2),
            (r + 2, y),
            (r + 1, t + 2),
            (x, t + 2),
        ]
    };
    vertices
        .into_iter()
        .map(|(x, y)| Vec2::new(x as f32, y as f32))
        .collect()
}

#[test]
fn separate_strip_islands_keep_caps_mesh_and_scan_order() -> anyhow::Result<()> {
    use super::{RuntimeSprite2D, SpriteCreate2D, TextureAsset};
    let mut rows = include_str!("unity_strip_islands.txt").lines();
    for mode in 0..=8u32 {
        let origins = if mode == 8 {
            [(9, 8), (23, 38), (40, 38), (42, 8)]
        } else {
            [(9, 39), (23, 13), (40, 38), (42, 8)]
        };
        let (w, h) = match mode {
            8 => (1, 1),
            n if n % 2 == 0 => (1, n + 1),
            n => (n, 1),
        };
        let mut image = TextureAsset {
            width: 64,
            height: 64,
            rgba: vec![0; 64 * 64 * 4],
        };
        for (x, y) in origins {
            for i in x..x + w {
                for j in y..y + h {
                    image.set_pixel(i, 63 - j, [255; 4])?;
                }
            }
        }
        let mut cfg = SpriteCreate2D::new([0, 0, 64, 64], Vec2::ZERO);
        cfg.fallback_physics = true;
        cfg.pixels_per_unit = 1.;
        let sprite = RuntimeSprite2D::create(image.into(), cfg)?;
        assert_eq!(sprite.physics_shape_count(), 4);
        let mesh = sprite.geometry.as_ref().unwrap();
        let mut expected_vertices = vec![];
        for index in 0..4 {
            let mut row = rows.next().unwrap().split_whitespace();
            assert_eq!(row.next().unwrap().parse::<u32>()?, u32::from(mode == 8));
            assert_eq!(row.next().unwrap().parse::<u32>()?, mode % 8);
            assert_eq!(row.next().unwrap().parse::<usize>()?, index);
            let mut expected = vec![];
            for pair in row {
                let (x, y) = pair.split_once(',').unwrap();
                expected.push(Vec2::new(x.parse()?, y.parse()?));
            }
            assert_eq!(sprite.physics_shape(index).unwrap(), expected);
            expected_vertices.extend(expected);
        }
        assert!(mesh
            .iter()
            .flatten()
            .all(|p| expected_vertices.contains(&(*p * 64.))));
        assert!(expected_vertices
            .iter()
            .all(|p| mesh.iter().flatten().any(|q| *q * 64. == *p)));
    }
    assert!(rows.next().is_none());
    Ok(())
}

#[test]
fn thin_island_mesh_and_fallback_outline() -> anyhow::Result<()> {
    use super::{RuntimeSprite2D, SpriteCreate2D, TextureAsset};
    for line in include_str!("../../physics/testdata/unity_sprite_strips.txt").lines() {
        let mut words = line.split_whitespace();
        let width: u32 = words.next().unwrap().parse()?;
        let height: u32 = words.next().unwrap().parse()?;
        let expected = words
            .map(|s| {
                let (x, y) = s.split_once(',').unwrap();
                Vec2::new(x.parse().unwrap(), y.parse().unwrap())
            })
            .collect::<Vec<_>>();
        let mut image = TextureAsset {
            width: 64,
            height: 64,
            rgba: vec![0; 64 * 64 * 4],
        };
        for x in 10..10 + width {
            for y in 10..10 + height {
                image.set_pixel(x, 63 - y, [255; 4])?;
            }
        }
        let mut cfg = SpriteCreate2D::new([0, 0, 64, 64], Vec2::ZERO);
        cfg.fallback_physics = true;
        cfg.pixels_per_unit = 1.;
        let sprite = RuntimeSprite2D::create(image.into(), cfg)?;
        assert_eq!(sprite.physics_shape(0).unwrap(), expected);
        let mesh = sprite.geometry.unwrap();
        assert_eq!(mesh.len(), 1);
        assert_eq!(
            mesh[0].iter().map(|v| *v * 64.).collect::<Vec<_>>(),
            expected
        );
    }
    Ok(())
}
