use super::controller::*;
#[path = "edge_trim.rs"]
mod edge_trim;
use super::{
    mesh::{ShapeSegment2D, SpriteShapeMesh2D},
    Spline2D, SpriteShapeStyle2D, TangentMode2D,
};
use crate::components::Transform;
use anyhow::{ensure, Result};
use glam::Vec2;

/// Angles run clockwise from the positive Y axis, with inclusive endpoints.
#[derive(Clone, Debug, PartialEq)]
pub struct SpriteAngleRange2D {
    pub start: f32,
    pub end: f32,
    pub order: i32,
    pub sprite_indices: Vec<usize>,
}

fn slope(direction: Vec2) -> f32 {
    if direction.x == 0. && direction.y < 0. {
        -180.
    } else {
        direction.x.atan2(direction.y).to_degrees()
    }
}
fn corner_slot(incoming: Vec2, outgoing: Vec2, threshold: f32) -> Option<usize> {
    let angle = outgoing
        .perp_dot(-incoming)
        .atan2(outgoing.dot(-incoming))
        .to_degrees();
    if (angle.abs() - 90.).abs() > threshold {
        return None;
    }
    let s = slope(incoming);
    let (outer, inner) = if s > -135. && s < -35. {
        (2, 4)
    } else if s > 35. && s < 135. {
        (1, 7)
    } else if s > -35. && s < 35. {
        (0, 5)
    } else {
        (3, 6)
    };
    Some(if angle > 0. { inner } else { outer })
}
/// Displace the fill boundary along the average left normal, leaving
/// the textured edge and the original control points untouched.
pub(crate) fn offset_fill(points: Vec<Vec2>, offset: f32) -> Vec<Vec2> {
    if offset == 0. || points.len() < 3 {
        return points;
    }
    let n = points.len();
    let mut corners = Vec::new();
    for (i, &p) in points.iter().enumerate() {
        let a = (p - points[(i + n - 1) % n]).normalize_or_zero();
        let b = (points[(i + 1) % n] - p).normalize_or_zero();
        if a.dot(b) > 0. && a.perp_dot(b).abs() < 1e-6 {
            continue;
        }
        corners.push(p + (a + b).perp().normalize_or_zero() * offset);
    }
    corners
}

impl SpriteShapeSettings2D {
    pub fn generate(
        &self,
        path: &Spline2D,
        mut style: SpriteShapeStyle2D,
        transform: Transform,
    ) -> Result<SpriteShapeMesh2D> {
        let params = self.resolve(path, transform);
        let steps = params.spline_detail.max(1) as usize;
        ensure!(
            path.valid() && path.point_count().saturating_mul(steps) <= 1_048_576,
            "Invalid spline or excessive sample count"
        );
        let Some(profile) = self.profile.as_ref() else {
            return crate::renderer::bake_spline_detail(path, style, steps);
        };
        let mut source = path.clone();
        let count = path.point_count();
        let mut ranges: Vec<_> = profile
            .ranges
            .iter()
            .filter(|r| !r.sprite_indices.is_empty())
            .collect();
        ranges.sort_by_key(|r| r.order);
        for range in &ranges {
            ensure!(
                range.start.is_finite()
                    && range.end.is_finite()
                    && range
                        .sprite_indices
                        .iter()
                        .all(|i| *i < profile.sprites.len()),
                "Invalid sprite angle range"
            );
        }
        let mut previous = 0;
        for i in 0..if path.closed { count } else { count - 1 } {
            let mut node = path.node(i).unwrap();
            let angle = slope(path.points[(i + 1) % count] - path.points[i]);
            if let Some(range) = ranges
                .iter()
                .find(|r| (angle - r.start).rem_euclid(360.) <= r.end - r.start)
            {
                let index = usize::try_from(node.sprite_index).unwrap_or(0);
                node.sprite_index = *range
                    .sprite_indices
                    .get(index)
                    .unwrap_or(&range.sprite_indices[0]) as i32;
            } else if !ranges.is_empty() {
                node.sprite_index = previous;
            }
            previous = node.sprite_index;
            source.set_node(i, node)?;
        }
        if !profile.sprites.is_empty() && style.edge_uv.is_none() {
            style.edge_uv = Some([0., 0., 1., 1.]);
        }
        if profile.fill_texture.is_some() && style.fill_uv.is_none() {
            style.fill_uv = Some([0., 0., 1., 1.]);
        }
        let mut mesh =
            crate::renderer::bake_spline_with_offset(&source, style, steps, params.border_pivot)?;
        let mut cuts = vec![0.; count];
        let mut corners = Vec::new();
        for i in 0..count {
            if !path.closed && (i == 0 || i + 1 == count) {
                continue;
            }
            let prev = (i + count - 1) % count;
            let next = (i + 1) % count;
            let node = path.node(i).unwrap();
            if !node.corner
                || [prev, i, next].iter().any(|&j| {
                    let v = path.node(j).unwrap();
                    v.mode != TangentMode2D::Linear || v.height != node.height
                })
            {
                continue;
            }
            let center = path.points[i];
            let incoming = center - path.points[prev];
            let outgoing = path.points[next] - center;
            let Some(slot) = corner_slot(incoming, outgoing, params.angle_threshold) else {
                continue;
            };
            if profile
                .corner_sprites
                .get(slot)
                .and_then(|s| s.image_arc())
                .is_none()
                || profile.sprites.is_empty()
            {
                continue;
            }
            let radius = (node.height * style.width).abs() * 0.5;
            let u = incoming.normalize_or_zero();
            let v = outgoing.normalize_or_zero();
            let turn = u.perp_dot(v);
            if radius <= 0. || turn.abs() < 1e-5 {
                continue;
            }
            let trim = radius * turn.abs() / (1. + u.dot(v));
            if incoming.length() < trim + cuts[prev] || outgoing.length() < trim + cuts[next] {
                continue;
            }
            cuts[i] = trim;
            let side = turn.signum();
            let inner = center - u * trim + u.perp() * radius * side;
            let outer = center * 2. - inner;
            let begin = center - u * trim - u.perp() * radius * side;
            let end = center + v * trim - v.perp() * radius * side;
            let corners_xy = if side > 0. {
                [begin, outer, end, inner]
            } else {
                [inner, end, outer, begin]
            };
            let quarter = (u.y.atan2(u.x) / std::f32::consts::FRAC_PI_2).round() as i32;
            corners.push((i, slot, node.depth, corners_xy, quarter));
        }
        edge_trim::trim(
            &mut mesh,
            &source,
            style,
            profile,
            &cuts,
            params.adaptive_uv,
        )?;
        for (i, slot, depth, corners_xy, quarter) in corners {
            let uv = [Vec2::Y, Vec2::ONE, Vec2::X, Vec2::ZERO];
            for (index, k) in [0, 1, 2, 0, 2, 3].into_iter().enumerate() {
                let point = uv[(k as i32 + quarter).rem_euclid(4) as usize];
                mesh.positions.push(corners_xy[k].extend(depth));
                mesh.uv.push(point);
                mesh.colors
                    .push(style.color.map(|f| (255. * f.clamp(0., 1.)).round() as u8));
                mesh.indices.push(index as u16);
            }
            mesh.count += 6;
            mesh.textured.push(true);
            mesh.segments.push(ShapeSegment2D {
                geometry_index: i as i32 + 1,
                vertex_count: 6,
                index_count: 6,
                sprite_index: (profile.sprites.len() + slot) as i32,
            });
        }
        if let Some(image) = profile.fill_texture.as_ref().and_then(|t| t.image_arc()) {
            if let Some(fill) = mesh
                .segments
                .first()
                .filter(|s| s.geometry_index == 0 && s.sprite_index == -1)
            {
                let dims = Vec2::new(image.width as f32, image.height as f32).max(Vec2::ONE);
                let [min, max] = mesh.bounds();
                let extent = (max - min).truncate().max(Vec2::splat(1e-6));
                for i in 0..fill.vertex_count {
                    let p = mesh.positions[i];
                    let unit = if params.stretch_uv {
                        (p - min).truncate() / extent
                    } else {
                        params.transform.transform_point3(p).truncate() / dims
                    };
                    mesh.uv[i] = unit * params.fill_scale as f32;
                }
            }
        }
        let mut textures = profile.sprites.clone();
        textures.extend_from_slice(&profile.corner_sprites);
        mesh.bind_textures(profile.fill_texture.clone(), textures);
        *mesh.bounds_buffer() = mesh.bounds();
        mesh.validate()?;
        Ok(mesh)
    }
    pub fn generate_sprite_shape(
        &self,
        world: &mut hecs::World,
        owner: hecs::Entity,
    ) -> Result<()> {
        let mesh = {
            let path = world.get::<&Spline2D>(owner)?;
            let style = *world.get::<&SpriteShapeStyle2D>(owner)?;
            let t = *world.get::<&Transform>(owner)?;
            self.generate(&path, style, t)?
        };
        mesh.prepare(world, owner)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        assets::{SpriteTexture, TextureAsset},
        spline::SplineNode2D,
    };
    #[test]
    fn angles_select_in_order_and_linear_equal_heights_allow_corners() -> Result<()> {
        let sprite = SpriteTexture::Image(std::sync::Arc::new(TextureAsset {
            width: 8,
            height: 8,
            rgba: vec![255; 256],
        }));
        let mut profile = SpriteShapeProfile2D::default();
        profile.sprites = vec![sprite.clone(), sprite.clone()];
        profile.corner_sprites = vec![sprite; 8];
        profile.ranges = vec![
            SpriteAngleRange2D {
                start: -180.,
                end: 180.,
                order: 5,
                sprite_indices: vec![0],
            },
            SpriteAngleRange2D {
                start: 45.,
                end: 135.,
                order: 1,
                sprite_indices: vec![1],
            },
        ];
        let settings = SpriteShapeSettings2D {
            profile: Some(profile),
            ..Default::default()
        };
        let mut path = Spline2D::default();
        path.points = vec![Vec2::ZERO, Vec2::X, Vec2::ONE];
        for i in 0..3 {
            path.set_node(
                i,
                SplineNode2D {
                    mode: TangentMode2D::Linear,
                    corner: true,
                    ..Default::default()
                },
            )?;
        }
        let mesh = settings.generate(&path, Default::default(), Default::default())?;
        assert_eq!(
            mesh.segments
                .iter()
                .map(|s| s.sprite_index)
                .collect::<Vec<_>>(),
            [1, 0, 9]
        );
        let len = mesh.segments[0].vertex_count;
        let second = len + mesh.segments[1].vertex_count;
        assert!(mesh.positions[..len].iter().all(|p| p.x <= 0.90001));
        assert!(mesh.positions[len..second].iter().all(|p| p.y >= 0.09999));
        for v in [
            mesh.positions[len - 5],
            mesh.positions[len - 4],
            mesh.positions[len],
            mesh.positions[len + 5],
        ] {
            assert!(mesh.positions[second..]
                .iter()
                .any(|p| p.abs_diff_eq(v, 1e-5)));
        }
        let mut capped = settings.clone();
        let profile = capped.profile.as_mut().unwrap();
        profile.use_sprite_borders = true;
        profile.edge_borders = vec![Vec2::splat(1.), Vec2::splat(2.)];
        let caps = capped.generate(&path, Default::default(), Default::default())?;
        assert_eq!(caps.uv[1].x, 0.25);
        assert_eq!(caps.uv[caps.segments[0].vertex_count - 6].x, 0.75);
        assert!((caps.positions[1].x - 0.25).abs() < 1e-5);
        let profile = capped.profile.as_mut().unwrap();
        profile.sprites.clear();
        profile.ranges.clear();
        let bare = capped.generate(&path, Default::default(), Default::default())?;
        assert!(bare.segments.iter().all(|s| s.sprite_index < 0));
        assert!(bare.textured.iter().all(|t| !*t));
        path.set_height(0, 0.5)?;
        let mesh = settings.generate(&path, Default::default(), Default::default())?;
        assert_eq!(mesh.section_count(), 2);
        Ok(())
    }
    #[test]
    fn curved_borders_follow_arc_length_and_keep_mesh_seams_closed() -> Result<()> {
        let sprite = SpriteTexture::Image(std::sync::Arc::new(TextureAsset {
            width: 8,
            height: 8,
            rgba: vec![255; 256],
        }));
        let mut path = Spline2D::default();
        path.points = vec![Vec2::ZERO, Vec2::X * 3.];
        path.edge_sprites = vec![[0.25, 0.125, 0.75, 0.875]];
        path.set_node(
            0,
            SplineNode2D {
                mode: TangentMode2D::Broken,
                right: Vec2::Y * 2.,
                ..Default::default()
            },
        )?;
        path.set_node(
            1,
            SplineNode2D {
                mode: TangentMode2D::Broken,
                left: Vec2::Y * 2.,
                height: 2.,
                depth: 1.,
                ..Default::default()
            },
        )?;
        for adaptive_uv in [false, true] {
            let settings = SpriteShapeSettings2D {
                adaptive_uv,
                profile: Some(SpriteShapeProfile2D {
                    sprites: vec![sprite.clone()],
                    use_sprite_borders: true,
                    edge_borders: vec![Vec2::new(1., 2.)],
                    ..Default::default()
                }),
                ..Default::default()
            };
            let mesh = settings.generate(&path, Default::default(), Default::default())?;
            mesh.validate()?;
            assert_eq!(mesh.segments.len(), 1);
            let mut caps = [0.; 2];
            let mut seams = 0;
            let mut has_curve = false;
            for (i, p) in mesh.positions.chunks_exact(6).enumerate() {
                let v = 6 * i;
                let start = (p[0] + p[5]) * 0.5;
                let end = (p[1] + p[2]) * 0.5;
                let length = start.truncate().distance(end.truncate());
                has_curve |= start.y > 1.;
                if mesh.uv[v].x < 0.3125 - 1e-6 {
                    caps[0] += length;
                }
                if mesh.uv[v + 1].x > 0.625 + 1e-6 {
                    caps[1] += length;
                }
                if v > 0 {
                    assert!(mesh.positions[v - 5].abs_diff_eq(p[0], 1e-5));
                    assert!(mesh.positions[v - 4].abs_diff_eq(p[5], 1e-5));
                    if mesh.uv[v].x < mesh.uv[v - 5].x - 1e-5 {
                        seams += 1;
                    }
                }
            }
            assert!(has_curve && seams > 1);
            assert!(
                (caps[0] - 0.125).abs() < 1e-5 && (caps[1] - 0.25).abs() < 1e-5,
                "{caps:?}"
            );
            assert_eq!(mesh.uv[0].x, 0.25);
            assert_eq!(mesh.uv[mesh.positions.len() - 5].x, 0.75);
        }
        Ok(())
    }

    #[test]
    fn fill_offset_moves_geometry_and_stretch_uses_whole_shape_bounds() -> Result<()> {
        let image = SpriteTexture::Image(std::sync::Arc::new(TextureAsset {
            width: 8,
            height: 4,
            rgba: vec![255; 128],
        }));
        let mut path = Spline2D::default();
        path.closed = true;
        path.points = vec![Vec2::ZERO, Vec2::X * 2., Vec2::new(2., 2.), Vec2::Y * 2.];
        for i in 0..4 {
            path.set_node(
                i,
                SplineNode2D {
                    mode: TangentMode2D::Linear,
                    ..Default::default()
                },
            )?;
        }
        let mut settings = SpriteShapeSettings2D {
            profile: Some(SpriteShapeProfile2D {
                fill_texture: Some(image),
                fill_offset: 0.25,
                ..Default::default()
            }),
            world_space_uv: true,
            fill_pixels_per_unit: 4.,
            stretch_tiling: 3.,
            ..Default::default()
        };
        let transform = Transform::at(glam::vec3(3., 4., 0.));
        for stretch in [false, true] {
            settings.stretch_uv = stretch;
            let mesh = settings.generate(&path, Default::default(), transform)?;
            assert_eq!(mesh.segments[0].sprite_index, -1);
            let [low, high] = mesh.bounds();
            let shift = 0.25 * std::f32::consts::FRAC_1_SQRT_2;
            assert!(low.x < 0. && high.y > 2.);
            for i in 0..mesh.segments[0].vertex_count {
                let p = mesh.positions[i].truncate();
                assert!(((p - Vec2::ONE).abs() - Vec2::splat(1. - shift)).length() < 1e-5);
                let expected = if stretch {
                    (p - low.truncate()) / (high - low).truncate() * 3.
                } else {
                    (p + glam::vec2(3., 4.)) * glam::vec2(0.5, 1.)
                };
                assert!(mesh.uv[i].abs_diff_eq(expected, 1e-5));
            }
        }
        Ok(())
    }

    #[test]
    fn corner_quadrants_are_distinct_and_threshold_is_inclusive() {
        let mut kinds = std::collections::BTreeSet::new();
        for dir in [Vec2::X, Vec2::Y, -Vec2::X, -Vec2::Y] {
            for out in [dir.perp(), -dir.perp()] {
                kinds.insert(corner_slot(dir, out, 0.).unwrap());
            }
        }
        assert_eq!(kinds.len(), 8);
        assert!(corner_slot(Vec2::X, Vec2::X, 30.).is_none());
    }
}
