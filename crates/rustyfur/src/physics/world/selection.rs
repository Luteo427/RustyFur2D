use super::*;
use crate::motion::JointKind;
use draw::elements::{DrawElementBuffers2D, PointElement2D};

fn rgb(r: u8, g: u8, b: u8) -> [f32; 4] {
    [r, g, b, 255].map(|c| c as f32 / 255.)
}
fn line(
    out: &mut DrawElementBuffers2D,
    a: Vec2,
    b: Vec2,
    depth: f32,
    color: [f32; 4],
) -> Result<()> {
    if a != b {
        out.push(
            &geometry::PhysicsGeometry2D::segment(a, b)?,
            PhysicsPose2D::default(),
            depth,
            color,
            Default::default(),
        )?;
    }
    Ok(())
}
/// Settings for explicit selection drawing. Automatic world_drawing filters
/// are deliberately independent of the selected object categories.
#[derive(Clone, Copy)]
pub struct SelectionDraw2D {
    pub bodies: bool,
    pub shapes: bool,
    pub joints: bool,
    pub fill: draw::DrawFillOptions2D,
    pub point_scale: f32,
    pub joint_scale: f32,
    /// Linear limits in world units or angular hinge limits in degrees.
    pub joint_limits: Option<[f32; 2]>,
    /// Additional anchor rotations in radians.
    pub local_angles: [f32; 2],
}
impl Default for SelectionDraw2D {
    fn default() -> Self {
        Self {
            bodies: true,
            shapes: true,
            joints: true,
            fill: draw::DrawFillOptions2D {
                outline: true,
                interior: true,
                orientation: true,
            },
            point_scale: 0.5,
            joint_scale: 1.,
            joint_limits: None,
            local_angles: [0.; 2],
        }
    }
}
impl PhysicsBodyHandle {
    pub fn draw(
        self,
        w: &PhysicsWorld2D,
        out: &mut DrawElementBuffers2D,
        options: SelectionDraw2D,
    ) -> Result<()> {
        if !options.bodies {
            return Ok(());
        }
        let pose = w.pose(self)?;
        let center = pose.point(w.body_mass_configuration(self)?.center);
        for (axis, color) in [(Vec2::X, w.options.draw_colors.transform_axis_x), (Vec2::Y, w.options.draw_colors.transform_axis_y)] {
            line(
                out,
                center,
                center + pose.vector(axis) * (0.2 * w.length_units_per_meter),
                w.element_depth,
                color,
            )?;
        }
        Ok(())
    }
}
impl PhysicsShapeHandle {
    pub fn draw(
        self,
        w: &PhysicsWorld2D,
        out: &mut DrawElementBuffers2D,
        options: SelectionDraw2D,
    ) -> Result<()> {
        if !options.shapes {
            return Ok(());
        }
        let f = w.fixture(self)?;
        let kind = w.world.get::<&Rigidbody2D>(self.body.entity)?.body_type;
        let colors=w.options.draw_colors;
        let custom = f.surface.custom_color;
        let color = if custom != [0; 4] {
            custom.map(|c| c as f32 / 255.)
        } else if kind == BodyType2D::Dynamic && w.body_mass_configuration(self.body)?.mass == 0. {
            colors.body_bad
        } else if !w.body_enabled(self.body)? {
            colors.body_disabled
        } else if f.is_trigger {
            colors.shape_trigger
        } else {
            match kind {
                BodyType2D::Static => colors.body_static,
                BodyType2D::Kinematic => colors.body_kinematic,
                BodyType2D::Dynamic if w.body_awake(self.body)? => colors.body_awake,
                _ => colors.shape_other,
            }
        };
        out.push(
            &f.geometry,
            w.pose(self.body)?,
            w.element_depth,
            color,
            options.fill,
        )
    }
}
impl PhysicsJointHandle {
    pub fn draw(
        self,
        w: &PhysicsWorld2D,
        out: &mut DrawElementBuffers2D,
        options: SelectionDraw2D,
    ) -> Result<()> {
        if !options.joints {
            return Ok(());
        }
        let (kind, config) = w.joint(self)?;
        let mut options = options;
        use joints::PhysicsJointDefinition2D as Definition;
        let typed = self.definition(w)?;
        let unpinned = matches!(typed,Some(Definition::Hinge(h)) if h.enable_unpinned);
        if let Some(definition) = typed {
            let settings = definition.settings();
            options.joint_scale = settings.draw_scale;
            options.joint_limits = definition.limits();
            options.local_angles = [
                settings.local_anchor_a.radians,
                settings.local_anchor_b.radians,
            ];
        }
        let scale = options.joint_scale;
        ensure!(
            scale.is_finite()
                && scale >= 0.
                && options.point_scale.is_finite()
                && options.point_scale >= 0.
                && options.local_angles.iter().all(|v| v.is_finite())
                && options
                    .joint_limits
                    .is_none_or(|v| v.iter().all(|f| f.is_finite())),
            "Invalid joint drawing parameters"
        );
        let first = w.pose(self.body)?;
        let second = if config.target.is_empty() {
            PhysicsPose2D::default()
        } else {
            let mut q = w.world.query::<(&String, &Transform)>();
            let entity = q
                .iter()
                .find(|(_, (name, _))| **name == config.target)
                .context("Joint target unavailable")?
                .0;
            w.pose(PhysicsBodyHandle {
                world: w.id,
                entity,
            })?
        };
        let a = first.point(config.local_anchor);
        let b = if unpinned {
            first.position
        } else {
            second.point(config.anchor)
        };
        let x = first.vector(Vec2::from_angle(options.local_angles[0]));
        let y = if unpinned {
            Vec2::X
        } else {
            second.vector(Vec2::from_angle(options.local_angles[1]))
        };
        let d = w.element_depth;
        let violet = rgb(238, 130, 238);
        let gray = rgb(128, 128, 128);
        let blue = rgb(0, 0, 255);
        let dark = rgb(105, 105, 105);
        let green = rgb(0, 128, 0);
        let magenta = rgb(255, 0, 255);
        let gold = rgb(255, 215, 0);
        let point = |out: &mut DrawElementBuffers2D, p: Vec2, r: f32, color| {
            out.points.push(PointElement2D {
                position: p.to_array(),
                radius: r * options.point_scale,
                depth: d,
                color,
            })
        };
        match kind {
            JointKind::Ignore => line(out, first.position, second.position, d, gold)?,
            JointKind::Distance => {
                for p in [a, b] {
                    point(out, p, 4., [1.; 4]);
                }
                if let Some([lo, hi]) = options.joint_limits {
                    let axis = (b - a).normalize_or_zero();
                    let tick = axis.perp() * 0.05;
                    for (p, c) in [
                        (a + axis * lo, rgb(144, 238, 144)),
                        (a + axis * hi, magenta),
                    ] {
                        line(out, p + tick, p - tick, d, c)?;
                    }
                    line(out, a + axis * lo, a + axis * hi, d, gray)?;
                }
                let spring = if let Some(Definition::Distance(v)) =
                    typed.filter(|v| matches!(v,Definition::Distance(d) if d.enable_spring))
                {
                    point(out, a + (b - a).normalize_or_zero() * v.distance, 4., blue);
                    true
                } else {
                    false
                };
                if options.joint_limits.is_none() || spring {
                    line(out, a, b, d, [1.; 4])?;
                }
            }
            JointKind::Relative => {
                point(out, a, 8., rgb(154, 205, 50));
                point(out, b, 8., rgb(221, 160, 221));
            }
            JointKind::Fixed => {
                for (center, axis, color) in [(a, x, rgb(255, 140, 0)), (b, y, rgb(0, 139, 139))] {
                    let dx = axis * (0.25 * scale);
                    let dy = dx.perp() * 0.5;
                    let vertices = [
                        center - dx + dy,
                        center - dx - dy,
                        center + dx - dy,
                        center + dx + dy,
                    ];
                    for i in 0..4 {
                        line(out, vertices[i], vertices[(i + 1) % 4], d, color)?;
                    }
                }
            }
            JointKind::Hinge => {
                let r = 0.25 * scale;
                if r > 0. {
                    for (index, (center, axis, color)) in
                        [(a, x, blue), (b, y, gray)].into_iter().enumerate()
                    {
                        if index == 0 || !unpinned {
                            out.push(
                                &geometry::PhysicsGeometry2D::circle(Vec2::ZERO, r)?,
                                PhysicsPose2D::at(center),
                                d,
                                gray,
                                draw::DrawFillOptions2D {
                                    outline: true,
                                    ..Default::default()
                                },
                            )?;
                        }
                        line(out, center, center + axis * r, d, color)?;
                    }
                    if let Some([lo, hi]) = options.joint_limits.or(config.angle_limits) {
                        for (angle, c) in [(lo, green), (hi, magenta)] {
                            line(
                                out,
                                b,
                                b + x.rotate(Vec2::from_angle(angle.to_radians())) * r,
                                d,
                                c,
                            )?;
                        }
                    }
                    if let Some(Definition::Hinge(h)) = typed {
                        if h.enable_spring {
                            line(
                                out,
                                b,
                                b + x.rotate(Vec2::from_angle(h.spring_target_angle.to_radians()))
                                    * r,
                                d,
                                violet,
                            )?;
                        }
                    }
                }
                for (start, end) in [
                    (first.position, a),
                    (a, b),
                    (if unpinned { b } else { second.position }, b),
                ] {
                    line(out, start, end, d, gold)?;
                }
            }
            JointKind::Wheel | JointKind::Slider => {
                let wheel = kind == JointKind::Wheel;
                if let Some(Definition::Slider(v)) = typed {
                    if v.enable_spring {
                        point(out, a + x * v.spring_target_translation, 8., violet);
                    }
                }
                point(out, a, 5., gray);
                point(out, b, 5., if wheel { dark } else { blue });
                line(out, a, b, d, if wheel { blue } else { dark })?;
                let axis = x.rotate(config.axis.normalize());
                let [lo, hi] = options.joint_limits.unwrap_or([-1., 1.]);
                line(out, a + axis * lo, a + axis * hi, d, gray)?;
                if options.joint_limits.is_some() {
                    let tick = axis.perp() * (if wheel { 0.1 } else { 0.25 } * scale);
                    for (p, c) in [(a + axis * lo, green), (a + axis * hi, magenta)] {
                        line(out, p - tick, p + tick, d, c)?;
                    }
                }
            }
            _ => line(out, a, b, d, gold)?,
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn explicit_body_and_shape_records_match_mass_center_and_state_colors() -> Result<()> {
        let mut w = PhysicsWorld2D::new();
        let mut def = PhysicsBodyDefinition2D::default();
        def.body.body_type = BodyType2D::Dynamic;
        def.pose = PhysicsPose2D::at(Vec2::new(3., 2.));
        def.integration.world_drawing = false;
        let body = w.create_defined_body(def)?;
        let shape =
            w.create_default_shape(body, geometry::PhysicsGeometry2D::circle(Vec2::X, 0.5)?)?;
        let mut batch = DrawElementBuffers2D::default();
        body.draw(&w, &mut batch, Default::default())?;
        assert_eq!(batch.lines.len(), 2);
        assert!(batch.circles.is_empty());
        assert!(
            Vec2::from_array(batch.lines[0].transform.position)
                .abs_diff_eq(Vec2::new(4.1, 2.), 1e-5)
        );
        for (i, color) in [rgb(144, 238, 144), rgb(128, 128, 128), rgb(112, 128, 144)]
            .into_iter()
            .enumerate()
        {
            if i == 1 {
                w.set_body_awake(body, false)?;
            }
            if i == 2 {
                w.set_body_enabled(body, false)?;
            }
            shape.draw(&w, &mut batch, Default::default())?;
            assert_eq!(batch.circles[i].color, color);
            assert_eq!(batch.circles[i].fill, 7);
        }
        shape.draw(
            &w,
            &mut batch,
            SelectionDraw2D {
                shapes: false,
                ..Default::default()
            },
        )?;
        assert_eq!(batch.circles.len(), 3);
        Ok(())
    }
    #[test]
    fn seven_joint_drawings_match_native_counts_and_anchors() -> Result<()> {
        let mut w = PhysicsWorld2D::new();
        let a = w.create_body(Default::default(), PhysicsPose2D::at(Vec2::new(-1., 1.)))?;
        let b = w.create_body(Default::default(), PhysicsPose2D::at(Vec2::new(3., 2.)))?;
        for (kind, counts) in [
            (JointKind::Distance, [2, 3, 0]),
            (JointKind::Fixed, [0, 8, 0]),
            (JointKind::Hinge, [0, 7, 2]),
            (JointKind::Relative, [2, 0, 0]),
            (JointKind::Wheel, [2, 4, 0]),
            (JointKind::Slider, [2, 4, 0]),
            (JointKind::Ignore, [0, 1, 0]),
        ] {
            let joint = w.create_joint(
                a,
                Some(b),
                kind,
                crate::motion::Joint2D {
                    local_anchor: Vec2::Y,
                    anchor: Vec2::X,
                    ..Default::default()
                },
            )?;
            let mut out = DrawElementBuffers2D::default();
            let opts = SelectionDraw2D {
                joint_scale: 2.,
                joint_limits: Some(if kind == JointKind::Distance {
                    [1., 3.]
                } else if kind == JointKind::Hinge {
                    [-30., 45.]
                } else {
                    [-1., 2.]
                }),
                ..Default::default()
            };
            joint.draw(&w, &mut out, opts)?;
            assert_eq!(
                [out.points.len(), out.lines.len(), out.circles.len()],
                counts,
                "{kind:?}"
            );
            if !out.points.is_empty() {
                assert_eq!(out.points[0].position, [-1., 2.]);
                assert_eq!(out.points[1].position, [4., 2.]);
            }
            if kind == JointKind::Hinge {
                for (idx, degrees) in [(2, -30_f32), (3, 45_f32)] {
                    let actual = Vec2::from_array(out.lines[idx].transform.direction);
                    assert!(actual.abs_diff_eq(Vec2::from_angle(degrees.to_radians()), 1e-5));
                }
            }
            if kind == JointKind::Wheel || kind == JointKind::Slider {
                let expected = if kind == JointKind::Wheel { 0.4 } else { 1. };
                assert!((out.lines[2].length - expected).abs() < 1e-5);
            }
            if kind == JointKind::Ignore {
                let mut typed = DrawElementBuffers2D::default();
                joints::IgnoreJoint2D::from_joint(&w, joint)?.draw(&w, &mut typed, opts)?;
                assert_eq!(typed.lines[0].transform.position, [1., 1.5]);
            }
        }
        Ok(())
    }
}
