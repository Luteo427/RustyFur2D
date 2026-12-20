use super::geometry::{PhysicsBounds2D, PhysicsGeometry2D, PhysicsPose2D};
use crate::{components::Transform, object_components::Line2D};
use glam::Vec2;
use hecs::World;
pub mod elements;
mod records;
#[cfg(test)]
mod record_tests;
pub use records::{DrawCastResult2D, QueryDrawScale2D};

#[derive(Clone, Copy)]
pub struct DrawStyle2D {
    pub width: f32,
    pub color: [f32; 4],
}
impl Default for DrawStyle2D {
    fn default() -> Self {
        Self {
            width: 0.03,
            color: [0.3, 1., 0.4, 1.],
        }
    }
}
#[derive(Clone, Default)]
pub struct PhysicsDraw2D {
    lines: Vec<Line2D>,
    fills: Vec<DebugFill2D>,
    points: Vec<DebugPoint2D>,
}
#[derive(Clone)]
pub(crate) struct DebugFill2D {
    pub(crate) hull: Vec<Vec2>,
    pub(crate) color: [f32; 4],
}
#[derive(Clone, Copy, Default)]
pub struct DrawFillOptions2D {
    pub interior: bool,
    pub outline: bool,
    pub orientation: bool,
}
#[derive(Clone, Copy)]
pub(crate) struct DebugPoint2D {
    pub(crate) location: Vec2,
    pub(crate) radius: f32,
    pub(crate) color: [f32; 4],
}
struct DebugOwner(u64);
struct DebugLifetime(f32);

pub fn advance_debug_draw(world: &mut World, dt: f32) {
    if !dt.is_finite() || dt <= 0. {
        return;
    }
    let expired: Vec<_> = world
        .query_mut::<&mut DebugLifetime>()
        .into_iter()
        .filter_map(|(entity, t)| {
            t.0 -= dt;
            (t.0 <= 0.).then_some(entity)
        })
        .collect();
    for entity in expired {
        let _ = world.despawn(entity);
    }
}
impl PhysicsDraw2D {
    pub fn lines(&self) -> &[Line2D] {
        &self.lines
    }
    pub fn clear(&mut self) {
        self.lines.clear();
        self.fills.clear();
        self.points.clear();
    }
    pub fn line_strip(
        &mut self,
        points: Vec<Vec2>,
        closed: bool,
        style: DrawStyle2D,
    ) -> anyhow::Result<()> {
        anyhow::ensure!(
            points.len() >= 2
                && points.iter().all(|p| p.is_finite())
                && style.width.is_finite()
                && style.width > 0.
                && style.color.iter().all(|x| x.is_finite()),
            "Invalid debug line"
        );
        self.lines.push(Line2D {
            points,
            width: style.width,
            color: style.color,
            closed,
        });
        Ok(())
    }
    pub fn line(&mut self, a: Vec2, b: Vec2, style: DrawStyle2D) -> anyhow::Result<()> {
        self.line_strip(vec![a, b], false, style)
    }
    pub fn point(&mut self, p: Vec2, size: f32, style: DrawStyle2D) -> anyhow::Result<()> {
        anyhow::ensure!(size.is_finite() && size > 0., "Invalid point size");
        self.line(p - Vec2::X * size, p + Vec2::X * size, style)?;
        self.line(p - Vec2::Y * size, p + Vec2::Y * size, style)
    }
    pub fn geometry(
        &mut self,
        g: &PhysicsGeometry2D,
        segments: usize,
        style: DrawStyle2D,
    ) -> anyhow::Result<()> {
        let points = g.outline(segments)?;
        let n = points.len();
        if n == 1 {
            return self.point(points[0], style.width, style);
        }
        self.line_strip(points, n > 2, style)
    }
    pub fn bounds(&mut self, b: PhysicsBounds2D, style: DrawStyle2D) -> anyhow::Result<()> {
        self.line_strip(
            vec![
                b.min,
                Vec2::new(b.max.x, b.min.y),
                b.max,
                Vec2::new(b.min.x, b.max.y),
            ],
            true,
            style,
        )
    }
    pub fn axes(
        &mut self,
        pose: PhysicsPose2D,
        length: f32,
        style: DrawStyle2D,
    ) -> anyhow::Result<()> {
        anyhow::ensure!(length.is_finite(), "Invalid axis length");
        self.line(
            pose.position,
            pose.point(length * Vec2::X),
            DrawStyle2D {
                color: [1., 0., 0., style.color[3]],
                ..style
            },
        )?;
        self.line(
            pose.position,
            pose.point(length * Vec2::Y),
            DrawStyle2D {
                color: [0., 1., 0., style.color[3]],
                ..style
            },
        )
    }
    pub fn point_pixels(
        &mut self,
        location: Vec2,
        radius: f32,
        color: [f32; 4],
    ) -> anyhow::Result<()> {
        anyhow::ensure!(
            location.is_finite()
                && radius.is_finite()
                && radius >= 0.
                && color.iter().all(|c| c.is_finite()),
            "Invalid pixel point"
        );
        self.points.push(DebugPoint2D {
            location,
            radius,
            color,
        });
        Ok(())
    }
    pub fn geometry_batch(
        &mut self,
        shapes: &[PhysicsGeometry2D],
        pose: PhysicsPose2D,
        style: DrawStyle2D,
        fill: DrawFillOptions2D,
    ) -> anyhow::Result<()> {
        anyhow::ensure!(
            pose.position.is_finite() && pose.radians.is_finite(),
            "Invalid draw pose"
        );
        let mut batch = Self::default();
        for geometry in shapes {
            let shape = geometry.transformed(pose);
            if shape.vertices().len() == 2 && shape.radius() == 0. {
                batch.line(shape.vertices()[0], shape.vertices()[1], style)?;
                continue;
            }
            let fill = DrawFillOptions2D {
                orientation: false,
                ..fill
            };
            batch.query_sweep_styled(&shape, Vec2::ZERO, false, 32, style, fill)?;
        }
        if fill.outline && fill.orientation {
            for g in shapes
                .iter()
                .filter(|g| g.vertices().len() == 1 && g.radius() > 0.)
            {
                let center = pose.point(g.vertices()[0]);
                batch.line(center, center + pose.vector(Vec2::X) * g.radius(), style)?;
            }
        }
        self.lines.append(&mut batch.lines);
        self.fills.append(&mut batch.fills);
        Ok(())
    }
    pub fn filled_box(
        &mut self,
        pose: PhysicsPose2D,
        size: Vec2,
        radius: f32,
        style: DrawStyle2D,
        fill: DrawFillOptions2D,
    ) -> anyhow::Result<()> {
        let mut records = elements::DrawElementBuffers2D::default();
        records.draw_box(pose, size, radius, 0., style.color, fill)?;
        self.append_elements(&records, 32, style.width)
    }
    pub fn filled_bounds(
        &mut self,
        b: PhysicsBounds2D,
        style: DrawStyle2D,
        fill: DrawFillOptions2D,
    ) -> anyhow::Result<()> {
        self.filled_box(
            PhysicsPose2D::at((b.max + b.min) * 0.5),
            b.max - b.min,
            0.,
            style,
            fill,
        )
    }
    pub fn transformed_strip(
        &mut self,
        points: &[Vec2],
        pose: PhysicsPose2D,
        closed: bool,
        style: DrawStyle2D,
    ) -> anyhow::Result<()> {
        self.line_strip(
            points.iter().map(|&p| pose.point(p)).collect(),
            closed,
            style,
        )
    }
    pub fn cast_results(
        &mut self,
        hits: impl IntoIterator<Item = Option<(Vec2, Vec2)>>,
        draw_point: bool,
        draw_normal: bool,
        style: DrawStyle2D,
    ) -> anyhow::Result<()> {
        let mut records = elements::DrawElementBuffers2D::default();
        records.query_primitives(&hits.into_iter().collect::<Vec<_>>(), 0., style.color,
            QueryDrawScale2D::default(), draw_point, draw_normal)?;
        self.append_elements(&records, 32, style.width)
    }
    pub fn hit(
        &mut self,
        point: Vec2,
        normal: Vec2,
        scale: f32,
        style: DrawStyle2D,
    ) -> anyhow::Result<()> {
        anyhow::ensure!(
            scale.is_finite() && normal.is_finite(),
            "Invalid hit normal"
        );
        self.point(point, style.width * 2., style)?;
        self.line(point, point + normal * scale, style)
    }

    pub fn query_rays(
        &mut self,
        rays: &[super::geometry::CastRayInput2D],
        draw_end: bool,
        style: DrawStyle2D,
    ) -> anyhow::Result<()> {
        let mut batch = Self::default();
        for &ray in rays {
            anyhow::ensure!(
                ray.max_fraction.is_finite() && ray.max_fraction >= 0.,
                "Invalid ray limit"
            );
            let end = ray.origin + ray.translation * ray.max_fraction;
            batch.line(ray.origin, end, style)?;
            if draw_end {
                batch.point(end, style.width * 2., style)?;
            }
        }
        self.lines.append(&mut batch.lines);
        Ok(())
    }

    pub fn query_sweep(
        &mut self,
        g: &PhysicsGeometry2D,
        translation: Vec2,
        draw_end: bool,
        segments: usize,
        style: DrawStyle2D,
    ) -> anyhow::Result<()> {
        self.query_sweep_styled(
            g,
            translation,
            draw_end,
            segments,
            style,
            DrawFillOptions2D {
                outline: true,
                ..Default::default()
            },
        )
    }

    pub fn query_sweep_styled(
        &mut self,
        g: &PhysicsGeometry2D,
        translation: Vec2,
        draw_end: bool,
        segments: usize,
        style: DrawStyle2D,
        fill: DrawFillOptions2D,
    ) -> anyhow::Result<()> {
        anyhow::ensure!(translation.is_finite(), "Invalid draw translation");
        anyhow::ensure!(
            style.width.is_finite()
                && style.width > 0.
                && style.color.iter().all(|v| v.is_finite()),
            "Invalid draw style"
        );
        let mut batch = Self::default();
        let outline = g.outline(segments)?;
        for offset in std::iter::once(Vec2::ZERO)
            .chain((draw_end && translation != Vec2::ZERO).then_some(translation))
        {
            let shape = g.transformed(PhysicsPose2D::at(offset));
            if fill.outline {
                batch.geometry(&shape, segments, style)?;
            }
            if fill.interior && outline.len() >= 3 {
                batch.fills.push(DebugFill2D {
                    hull: outline.iter().map(|p| *p + offset).collect(),
                    color: style.color,
                });
            }
            if fill.orientation {
                let center =
                    shape.vertices().iter().copied().sum::<Vec2>() / shape.vertices().len() as f32;
                let direction = if shape.vertices().len() > 1 {
                    (shape.vertices()[1] - shape.vertices()[0]).normalize_or_zero()
                } else {
                    Vec2::X
                };
                let extent = outline
                    .iter()
                    .map(|p| (*p + offset - center).dot(direction))
                    .fold(0., f32::max);
                batch.line(center, center + direction * extent, style)?;
            }
        }
        if translation != Vec2::ZERO && fill.outline {
            let side = translation.perp().normalize();
            let compare = |a: &&Vec2, b: &&Vec2| a.dot(side).total_cmp(&b.dot(side));
            let first = outline.iter().min_by(compare);
            let last = outline.iter().max_by(compare);
            if let Some(&p) = first {
                batch.line(p, p + translation, style)?;
            }
            if last != first {
                if let Some(&p) = last {
                    batch.line(p, p + translation, style)?;
                }
            }
        }
        self.lines.append(&mut batch.lines);
        self.fills.append(&mut batch.fills);
        Ok(())
    }
    /// Append timed primitives, allowing earlier queries in the same group to finish their lifetime.
    pub fn publish_for(
        &self,
        world: &mut World,
        group: u64,
        depth: f32,
        lifetime: f32,
    ) -> anyhow::Result<()> {
        anyhow::ensure!(
            depth.is_finite() && lifetime.is_finite() && lifetime >= 0.,
            "Invalid debug drawing lifetime or depth"
        );
        let t = Transform::at(Vec2::ZERO.extend(depth));
        for point in &self.points {
            world.spawn((DebugOwner(group), DebugLifetime(lifetime), t, *point));
        }
        for line in &self.lines {
            world.spawn((DebugOwner(group), DebugLifetime(lifetime), t, line.clone()));
        }
        for fill in &self.fills {
            world.spawn((DebugOwner(group), DebugLifetime(lifetime), t, fill.clone()));
        }
        Ok(())
    }
    /// Replaces the previous graphics with the same group ID in the renderer's ECS world.
    pub fn publish(&self, world: &mut World, group: u64, depth: f32) -> anyhow::Result<()> {
        anyhow::ensure!(depth.is_finite(), "Invalid draw depth");
        let retired: Vec<_> = world
            .query::<&DebugOwner>()
            .iter()
            .filter(|(_, tag)| tag.0 == group)
            .map(|(e, _)| e)
            .collect();
        for e in retired {
            world.despawn(e)?;
        }
        let transform = Transform::at(Vec2::ZERO.extend(depth));
        for point in &self.points {
            world.spawn((DebugOwner(group), transform, *point));
        }
        for line in &self.lines {
            world.spawn((DebugOwner(group), transform, line.clone()));
        }
        for fill in &self.fills {
            world.spawn((DebugOwner(group), transform, fill.clone()));
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn styled_circle_axes_hit_options_and_pixel_points_publish_and_expire() -> anyhow::Result<()> {
        let mut world = World::new();
        let mut draw = PhysicsDraw2D::default();
        let shape = PhysicsGeometry2D::circle(Vec2::ZERO, 1.)?;
        let pose = PhysicsPose2D {
            position: Vec2::Y,
            radians: std::f32::consts::FRAC_PI_2,
        };
        draw.geometry_batch(
            &[shape],
            pose,
            Default::default(),
            DrawFillOptions2D {
                interior: true,
                outline: true,
                orientation: true,
            },
        )?;
        assert!(draw.lines().last().unwrap().points[1].abs_diff_eq(Vec2::Y * 2., 1e-5));
        draw.cast_results(
            [None, Some((Vec2::X, Vec2::Y))],
            true,
            false,
            Default::default(),
        )?;
        draw.publish_for(&mut world, 3, 0., 0.25)?;
        assert_eq!(world.query::<&DebugPoint2D>().iter().count(), 1);
        assert_eq!(world.query::<&DebugFill2D>().iter().count(), 1);
        advance_debug_draw(&mut world, 0.25);
        assert!(world.is_empty());
        Ok(())
    }
    #[test]
    fn query_graphics_use_fractional_endpoints_and_expire_per_call() -> anyhow::Result<()> {
        let mut draw = PhysicsDraw2D::default();
        let mut ray = super::super::geometry::CastRayInput2D::new(Vec2::ZERO, Vec2::X * 4.);
        ray.max_fraction = 0.25;
        draw.query_rays(&[ray], true, Default::default())?;
        assert_eq!(draw.lines()[0].points, [Vec2::ZERO, Vec2::X]);
        let mut world = World::new();
        draw.publish_for(&mut world, 0, 0., 0.5)?;
        draw.publish_for(&mut world, 0, 0., 1.5)?;
        advance_debug_draw(&mut world, 1.);
        assert_eq!(world.len(), 3);
        advance_debug_draw(&mut world, 1.);
        assert_eq!(world.len(), 0);
        draw.clear();
        draw.query_sweep_styled(
            &PhysicsGeometry2D::circle(Vec2::ZERO, 1.)?,
            Vec2::X * 3.,
            true,
            16,
            Default::default(),
            DrawFillOptions2D {
                interior: true,
                outline: false,
                orientation: true,
            },
        )?;
        draw.publish(&mut world, 1, 0.)?;
        assert_eq!(world.query::<&DebugFill2D>().iter().count(), 2);
        assert_eq!(world.query::<&Line2D>().iter().count(), 2);
        Ok(())
    }
    #[test]
    fn published_layers_replace_only_their_own_geometry() -> anyhow::Result<()> {
        let mut world = World::new();
        let mut draw = PhysicsDraw2D::default();
        draw.geometry(
            &PhysicsGeometry2D::circle(Vec2::ZERO, 1.)?,
            16,
            Default::default(),
        )?;
        draw.publish(&mut world, 1, 0.)?;
        draw.publish(&mut world, 2, 0.)?;
        assert_eq!(world.query::<&Line2D>().iter().count(), 2);
        draw.clear();
        draw.publish(&mut world, 1, 0.)?;
        assert_eq!(world.query::<&Line2D>().iter().count(), 1);
        Ok(())
    }
}
