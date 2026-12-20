use super::ConvexShape;
use crate::physics::MaterialCombine2D;

#[derive(Clone, Copy, PartialEq, Debug)]
pub(super) struct MixedSurface {
    pub friction: f32,
    pub bounce: f32,
    pub tangent_speed: f32,
    pub rolling: f32,
}

fn combine(a: (u16, MaterialCombine2D, f32), b: (u16, MaterialCombine2D, f32)) -> f32 {
    let mode = (a.0, a.1).max((b.0, b.1)).1;
    mode.combine(mode, a.2, b.2)
}

pub(super) fn mix(a: &ConvexShape, b: &ConvexShape) -> Option<MixedSurface> {
    let (left, right) = (a.surface?, b.surface?);
    let [x, y] = [left, right].map(|s| {
        (
            s.friction_priority,
            s.material
                .friction_combine
                .unwrap_or(MaterialCombine2D::Mean),
            s.material.friction,
        )
    });
    let [u, v] = [left, right].map(|s| {
        (
            s.bounce_priority,
            s.material
                .bounce_combine
                .unwrap_or(MaterialCombine2D::Maximum),
            s.material.restitution,
        )
    });
    Some(MixedSurface {
        friction: combine(x, y),
        bounce: combine(u, v),
        tangent_speed: left.tangent_speed + right.tangent_speed,
        rolling: left.rolling_resistance.max(right.rolling_resistance) * a.core().1.max(b.core().1),
    })
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::components::{BodyType2D, Rigidbody2D};
    use crate::physics::{
        defaults::{PhysicsDefaults2D, PhysicsShapeDefinition2D},
        geometry::{PhysicsGeometry2D, PhysicsPose2D},
        world::{PhysicsBodyDefinition2D, PhysicsWorld2D},
    };
    use anyhow::Result;
    use glam::Vec2;

    fn impact(
        left: PhysicsShapeDefinition2D,
        right: PhysicsShapeDefinition2D,
        spin: f32,
    ) -> Result<(Vec2, f32)> {
        let mut world = PhysicsWorld2D::new();
        world.set_gravity(Vec2::ZERO)?;
        let a = world.create_default_body()?;
        let b = world.create_defined_body(PhysicsBodyDefinition2D {
            body: Rigidbody2D {
                body_type: BodyType2D::Dynamic,
                ..Default::default()
            },
            pose: PhysicsPose2D::at(Vec2::X * 2.),
            ..Default::default()
        })?;
        let g = PhysicsGeometry2D::circle(Vec2::ZERO, 1.)?;
        world.create_defined_shape(a, g.clone(), left)?;
        world.create_defined_shape(b, g, right)?;
        world.set_velocity(b, -Vec2::X * 4., spin.to_radians())?;
        world.step(1. / 60.);
        world.velocity(b)
    }

    #[test]
    fn native_rebound_selects_mode_by_priority_then_enum_order() -> Result<()> {
        for row in include_str!("../world/testdata/unity_surface_mix.txt").lines() {
            let f: Vec<_> = row.split_whitespace().collect();
            let mode = |name| {
                MaterialCombine2D::ALL
                    .into_iter()
                    .find(|m| format!("{m:?}") == name)
                    .unwrap()
            };
            let mut a = PhysicsDefaults2D::default().shape_definition();
            let mut b = a;
            a.surface.restitution = 0.25;
            b.surface.restitution = 0.81;
            a.surface.bounce_combine = Some(mode(f[0]));
            b.surface.bounce_combine = Some(mode(f[1]));
            a.options.bounce_priority = if f[2] == "1" { 10 } else { 0 };
            b.options.bounce_priority = if f[2] == "2" { 10 } else { 0 };
            let bounce = impact(a, b, 0.)?.0.x / 4.;
            assert!(
                (bounce - f[3].parse::<f32>()?).abs() < 1e-5,
                "{row}: {bounce}"
            );
            for def in [&mut a, &mut b] {
                def.surface.friction = def.surface.restitution;
                def.surface.restitution = 0.;
                def.surface.friction_combine = def.surface.bounce_combine;
                def.options.friction_priority = def.options.bounce_priority;
                def.options.bounce_priority = 0;
                def.options.tangent_speed = 20.;
            }
            let drag = -impact(a, b, 0.)?.0.y / 4.;
            assert!((drag - f[4].parse::<f32>()?).abs() < 1e-5, "{row}: {drag}");
        }
        Ok(())
    }

    #[test]
    fn native_conveyors_and_rolling_friction_on_both_sides() -> Result<()> {
        for (initial, rows) in [
            (
                10.,
                include_str!("../world/testdata/unity_surface_spin.txt"),
            ),
            (
                600.,
                include_str!("../world/testdata/unity_surface_spin_fast.txt"),
            ),
        ] {
            for row in rows.lines() {
                let f: Vec<_> = row.split_whitespace().collect();
                let mode = f[0].parse::<u8>()?;
                let side = f[1].parse::<u8>()?;
                let [a, b] = [1, 2].map(|bit| {
                    let mut def = PhysicsDefaults2D::default().shape_definition();
                    def.surface.friction = if mode == 0 { 1. } else { 0. };
                    if side & bit != 0 {
                        match mode {
                            0 => def.options.tangent_speed = 2.,
                            1 => def.options.rolling_resistance = 0.25,
                            _ => def.options.rolling_resistance = 1.,
                        }
                    }
                    def
                });
                let (v, spin) = impact(a, b, if mode == 0 { 0. } else { initial })?;
                let [_, _, vx, vy, degrees] = f.as_slice() else {
                    panic!("Malformed Unity spin sample: {row}");
                };
                let expected = degrees.parse::<f32>()?.to_radians();
                let tolerance = if initial > 100. && mode == 1 {
                    0.06
                } else {
                    1e-4
                };
                assert!(
                    (v.y - vy.parse::<f32>()?).abs() < 1e-4
                        && (v.x - vx.parse::<f32>()?).abs() < 2. * tolerance
                        && (spin - expected).abs() < tolerance,
                    "{row}: velocity {v:?}, spin {}",
                    spin.to_degrees()
                );
            }
        }
        Ok(())
    }
}
