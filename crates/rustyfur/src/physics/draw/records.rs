use super::{elements::*, *};
use crate::physics::{
    geometry::{GeometryCastHit2D, GeometryRayResult2D},
    world::queries::WorldCastHit2D,
};
use anyhow::{Result, ensure};

#[derive(Clone, Copy)]
pub struct QueryDrawScale2D {
    pub point: f32,
    pub normal: f32,
}
impl Default for QueryDrawScale2D {
    fn default() -> Self {
        Self {
            point: 0.5,
            normal: 0.01,
        }
    }
}
pub trait DrawCastResult2D {
    fn contact(&self) -> Option<(Vec2, Vec2)>;
}
impl DrawCastResult2D for GeometryCastHit2D {
    fn contact(&self) -> Option<(Vec2, Vec2)> {
        Some((self.point, self.normal))
    }
}
impl DrawCastResult2D for WorldCastHit2D {
    fn contact(&self) -> Option<(Vec2, Vec2)> {
        Some((self.point, self.normal))
    }
}
impl DrawCastResult2D for GeometryRayResult2D {
    fn contact(&self) -> Option<(Vec2, Vec2)> {
        self.hit.contact()
    }
}
impl<T: DrawCastResult2D> DrawCastResult2D for Option<T> {
    fn contact(&self) -> Option<(Vec2, Vec2)> {
        self.as_ref().and_then(DrawCastResult2D::contact)
    }
}
impl DrawCastResult2D for (Vec2, Vec2) {
    fn contact(&self) -> Option<(Vec2, Vec2)> {
        Some(*self)
    }
}
impl DrawElementBuffers2D {
    /// Unity 6000.5.11f1 gates both primitives on drawPoint in all four overloads.
    pub fn draw_query_results<T: DrawCastResult2D>(
        &mut self,
        hits: &[T],
        depth: f32,
        color: [f32; 4],
        scale: QueryDrawScale2D,
        point: bool,
        _normal: bool,
    ) -> Result<()> {
        self.query_primitives(hits, depth, color, scale, point, point)
    }
    pub(super) fn query_primitives<T: DrawCastResult2D>(
        &mut self,
        hits: &[T],
        depth: f32,
        color: [f32; 4],
        scale: QueryDrawScale2D,
        point: bool,
        normal: bool,
    ) -> Result<()> {
        ensure!(
            depth.is_finite()
                && color.iter().all(|v| v.is_finite())
                && (scale.point * 4.).is_finite()
                && scale.point >= 0.
                && scale.normal.is_finite()
                && scale.normal >= 0.,
            "Invalid query drawing parameters"
        );
        let mut batch = Self::default();
        for (p, n) in hits.iter().filter_map(DrawCastResult2D::contact) {
            if point {
                ensure!(p.is_finite(), "Invalid draw point");
                batch.points.push(PointElement2D {
                    position: p.to_array(),
                    radius: scale.point * 4.,
                    depth,
                    color,
                });
            }
            if normal {
                let end = p + n * scale.normal;
                ensure!(p.is_finite() && end.is_finite(), "Invalid draw normal");
                if p != end {
                    batch.push(
                        &PhysicsGeometry2D::segment(p, end)?,
                        PhysicsPose2D::default(),
                        depth,
                        color,
                        Default::default(),
                    )?;
                }
            }
        }
        self.points.extend(batch.points);
        self.lines.extend(batch.lines);
        Ok(())
    }
    pub fn draw_box(
        &mut self,
        pose: PhysicsPose2D,
        size: Vec2,
        radius: f32,
        depth: f32,
        color: [f32; 4],
        fill: DrawFillOptions2D,
    ) -> Result<()> {
        let rect = PhysicsGeometry2D::rectangle(size * 0.5)?;
        self.push(
            &PhysicsGeometry2D::new(rect.vertices().to_vec(), radius)?,
            pose,
            depth,
            color,
            fill,
        )
    }
    pub fn draw_shape_proxies(
        &mut self,
        shapes: &[PhysicsGeometry2D],
        pose: PhysicsPose2D,
        depth: f32,
        color: [f32; 4],
        fill: DrawFillOptions2D,
    ) -> Result<()> {
        ensure!(
            shapes.iter().all(|s| (1..=8).contains(&s.vertices().len())),
            "Expected one to eight proxy vertices"
        );
        for shape in shapes {
            if let [p] = shape.vertices() {
                ensure!(
                    pose.position.is_finite()
                        && pose.radians.is_finite()
                        && depth.is_finite()
                        && color.iter().all(|v| v.is_finite()),
                    "Invalid draw element"
                );
                self.circles.push(CircleElement2D {
                    transform: DrawTransform2D {
                        position: pose.point(*p).to_array(),
                        direction: pose.vector(Vec2::X).to_array(),
                    },
                    radius: shape.radius(),
                    depth,
                    fill: fill.bits(),
                    color,
                });
            } else {
                self.push(shape, pose, depth, color, fill)?;
            }
        }
        Ok(())
    }
}
impl DrawFillOptions2D {
    pub(super) fn bits(self) -> u32 {
        u32::from(self.interior)
            | (u32::from(self.outline) << 1)
            | (u32::from(self.orientation) << 2)
    }
    fn from_bits(v: u32) -> Self {
        Self {
            interior: v & 1 != 0,
            outline: v & 2 != 0,
            orientation: v & 4 != 0,
        }
    }
}
impl DrawTransform2D {
    fn pose(self) -> PhysicsPose2D {
        PhysicsPose2D {
            position: self.position.into(),
            radians: Vec2::from_array(self.direction).to_angle(),
        }
    }
}
impl PhysicsDraw2D {
    pub fn append_elements(
        &mut self,
        records: &DrawElementBuffers2D,
        segments: usize,
        width: f32,
    ) -> Result<()> {
        ensure!(width.is_finite() && width > 0., "Invalid debug line width");
        let mut batch = Self::default();
        for p in &records.points {
            batch.point_pixels(p.position.into(), p.radius, p.color)?;
        }
        for l in &records.lines {
            let center = Vec2::from_array(l.transform.position);
            let half = Vec2::from_array(l.transform.direction) * (0.5 * l.length);
            batch.line(
                center - half,
                center + half,
                DrawStyle2D {
                    width,
                    color: l.color,
                },
            )?;
        }
        let mut add = |shape: PhysicsGeometry2D, t: DrawTransform2D, color, flags| -> Result<()> {
            let fill = DrawFillOptions2D::from_bits(flags);
            let pose = t.pose();
            ensure!(
                pose.position.is_finite() && pose.radians.is_finite(),
                "Invalid draw pose"
            );
            let mut hull = shape.outline(segments)?;
            for v in &mut hull {
                *v = pose.point(*v);
            }
            if fill.interior && hull.len() >= 3 {
                batch.fills.push(DebugFill2D {
                    hull: hull.clone(),
                    color,
                });
            }
            if fill.outline {
                let style = DrawStyle2D { width, color };
                if hull.len() == 1 {
                    batch.point(hull[0], width, style)?;
                } else {
                    let closed = hull.len() > 2;
                    batch.line_strip(hull, closed, style)?;
                }
                if fill.orientation && shape.vertices().len() == 1 && shape.radius() > 0. {
                    batch.line(pose.position, pose.point(Vec2::X * shape.radius()), style)?;
                }
            }
            Ok(())
        };
        for c in &records.circles {
            add(
                PhysicsGeometry2D::new(vec![Vec2::ZERO], c.radius)?,
                c.transform,
                c.color,
                c.fill,
            )?;
        }
        for c in &records.capsules {
            let h = Vec2::X * (c.length * 0.5);
            add(
                PhysicsGeometry2D::capsule(-h, h, c.radius)?,
                c.transform,
                c.color,
                c.fill,
            )?;
        }
        for p in &records.polygons {
            ensure!((3..=8).contains(&p.count), "Invalid polygon element count");
            let vertices = p.vertices[..p.count as usize]
                .iter()
                .copied()
                .map(Vec2::from_array)
                .collect();
            add(
                PhysicsGeometry2D::new(vertices, p.radius)?,
                p.transform,
                p.color,
                p.fill,
            )?;
        }
        self.lines.extend(batch.lines);
        self.points.extend(batch.points);
        self.fills.extend(batch.fills);
        Ok(())
    }
}
