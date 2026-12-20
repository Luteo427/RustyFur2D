use super::{queries::FixtureQueryFilter2D, *};
use geometry::PhysicsGeometry2D;

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct ShapeMoverData2D {
    pub push_limit: f32,
    pub clip_velocity: bool,
}

impl Default for ShapeMoverData2D {
    fn default() -> Self {
        Self {
            push_limit: 1_000_000.,
            clip_velocity: true,
        }
    }
}

pub struct WorldMoverInput2D {
    pub geometry: PhysicsGeometry2D,
    pub pose: PhysicsPose2D,
    pub target: Vec2,
    pub velocity: Vec2,
    pub overlap_filter: FixtureQueryFilter2D,
    pub cast_filter: FixtureQueryFilter2D,
    pub max_iterations: usize,
    pub tolerance: f32,
    pub report_collisions: bool,
}
impl Default for WorldMoverInput2D {
    fn default() -> Self {
        Self {
            geometry: PhysicsGeometry2D::capsule(Vec2::Y * 0.5, Vec2::Y * -0.5, 0.5)
                .expect("valid factory capsule"),
            pose: Default::default(),
            target: Vec2::ZERO,
            velocity: Vec2::ZERO,
            overlap_filter: Default::default(),
            cast_filter: Default::default(),
            max_iterations: 5,
            tolerance: 0.1,
            report_collisions: false,
        }
    }
}
#[derive(Clone, Copy, Debug)]
pub struct MoverContact2D {
    pub shape: PhysicsShapeHandle,
    pub normal: Vec2,
    pub point: Vec2,
}
#[derive(Default)]
pub struct WorldMoverResult2D {
    pub pose: PhysicsPose2D,
    pub velocity: Vec2,
    pub contacts: Vec<MoverContact2D>,
}

fn slide(v: Vec2, normal: Vec2) -> Vec2 {
    v - v.dot(normal).min(0.) * normal
}

fn surface_contact(
    shape: PhysicsShapeHandle,
    obstacle: &PhysicsGeometry2D,
    moving: &PhysicsGeometry2D,
    normal: Vec2,
    offset: Vec2,
) -> MoverContact2D {
    let mut support = moving.vertices()[0];
    for &p in &moving.vertices()[1..] {
        if (p - support).dot(normal) < -1e-6 {
            support = p;
        }
    }
    let point = obstacle.closest_point(support + offset);
    MoverContact2D {
        shape,
        normal,
        point,
    }
}

impl PhysicsWorld2D {
    pub fn shape_mover_data(&self, shape: PhysicsShapeHandle) -> Result<ShapeMoverData2D> {
        Ok(self.fixture(shape)?.mover_data)
    }
    /// Sweep to a target, resolving initial overlaps and sliding along contacted surfaces.
    pub fn cast_mover(&self, input: &WorldMoverInput2D) -> Result<WorldMoverResult2D> {
        ensure!(
            input.pose.position.is_finite()
                && input.pose.radians.is_finite()
                && input.target.is_finite()
                && input.velocity.is_finite()
                && input.tolerance.is_finite()
                && input.tolerance >= 0.,
            "Invalid mover input"
        );
        if input.max_iterations == 0 {
            return Ok(WorldMoverResult2D::default());
        }
        let mut result = WorldMoverResult2D {
            pose: input.pose,
            velocity: input.velocity,
            contacts: Vec::new(),
        };
        let slop = 0.005;
        let tolerance = input.tolerance.max(0.01);
        for _ in 0..input.max_iterations {
            let moving = input.geometry.transformed(result.pose);
            let mut travel = input.target - result.pose.position;
            let mut planes = Vec::new();
            self.visit_query(input.overlap_filter, |shape, obstacle| {
                let (towards, separation) = moving.distance(obstacle);
                if separation <= 0. {
                    let normal = -towards;
                    let contact = surface_contact(shape, obstacle, &moving, normal, Vec2::ZERO);
                    if input.report_collisions {
                        result.contacts.push(contact);
                    }
                    planes.push((shape, normal, separation, 0f32));
                }
                false
            });
            // Each constraint has its own accumulated push budget. At a corner
            // solving one plane can put the mover back inside another.
            for _ in 0..16 {
                let mut correction = 0f32;
                for (shape, normal, separation, push) in &mut planes {
                    let data = self.shape_mover_data(*shape)?;
                    let gap = travel.dot(*normal) + *separation + slop;
                    let next = (*push - gap).clamp(0., data.push_limit.max(0.));
                    let step = next - *push;
                    travel += *normal * step;
                    *push = next;
                    correction += step.abs();
                }
                if correction < 1e-5 {
                    break;
                }
            }
            for &(shape, normal, _, push) in &planes {
                if push > 0. && self.shape_mover_data(shape)?.clip_velocity {
                    result.velocity = slide(result.velocity, normal);
                }
            }
            let mut first: Option<(f32, MoverContact2D)> = None;
            if travel != Vec2::ZERO {
                self.visit_query(input.cast_filter, |shape, obstacle| {
                    if let Some(hit) = obstacle.cast_proxy_input(&moving, travel, 1., true) {
                        if hit.normal.dot(travel) < 0.
                            && hit.fraction < 1.
                            && first.is_none_or(|(old, c)| {
                                hit.fraction < old
                                    || (hit.fraction == old && shape.slot < c.shape.slot)
                            })
                        {
                            let contact = surface_contact(
                                shape,
                                obstacle,
                                &moving,
                                hit.normal,
                                travel * hit.fraction,
                            );
                            first = Some((hit.fraction, contact));
                        }
                    }
                    false
                });
            }
            if let Some((fraction, contact)) = first {
                travel *= fraction;
                if input.report_collisions {
                    result.contacts.push(contact);
                }
            }
            result.pose.position += travel;
            if travel.length_squared() < tolerance * tolerance {
                break;
            }
        }
        Ok(result)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn wall_velocity_matches_shape_mover_settings() -> Result<()> {
        let free = PhysicsWorld2D::new();
        for delta in [0., 0.00001, 0.01, 0.09, 0.0999, 0.1, 0.1001, 0.2, 2.] {
            let start = PhysicsPose2D {
                position: Vec2::X * 1.5,
                radians: 30_f32.to_radians(),
            };
            let target = start.position + Vec2::X * delta;
            let velocity = Vec2::new(8., 4.);
            let movement = free.cast_mover(&WorldMoverInput2D {
                pose: start,
                target,
                velocity,
                ..Default::default()
            })?;
            assert_eq!(movement.pose.position, target);
            assert_eq!(movement.pose.radians, start.radians);
            assert_eq!(movement.velocity, velocity);
        }
        let zero = PhysicsWorld2D::new().cast_mover(&WorldMoverInput2D {
            pose: PhysicsPose2D::at(Vec2::X * 1.5),
            target: Vec2::new(4., 2.),
            velocity: Vec2::new(8., 4.),
            max_iterations: 0,
            ..Default::default()
        })?;
        assert_eq!(zero.pose, PhysicsPose2D::default());
        assert_eq!(zero.velocity, Vec2::ZERO);
        assert!(zero.contacts.is_empty());
        for limit in [0., 0.125, 1_000_000.] {
            for clip in [false, true] {
                let mut world = PhysicsWorld2D::new();
                let wall =
                    world.create_body(Default::default(), PhysicsPose2D::at(Vec2::new(2., 0.)))?;
                let mut def =
                    crate::physics::defaults::PhysicsDefaults2D::default().shape_definition();
                def.options.mover_push_limit = limit;
                def.options.mover_clip_velocity = clip;
                world.create_defined_shape(
                    wall,
                    PhysicsGeometry2D::rectangle(Vec2::new(0.25, 8.))?,
                    def,
                )?;
                let input = WorldMoverInput2D {
                    geometry: PhysicsGeometry2D::capsule(Vec2::Y * -0.25, Vec2::Y * 0.25, 0.5)?,
                    pose: Default::default(),
                    target: Vec2::new(4., 2.),
                    velocity: Vec2::new(8., 4.),
                    overlap_filter: Default::default(),
                    cast_filter: Default::default(),
                    max_iterations: 8,
                    tolerance: 1e-5,
                    report_collisions: true,
                };
                let result = world.cast_mover(&input)?;
                let vx = if clip && limit > 0. { 0. } else { 8. };
                assert!(result.velocity.abs_diff_eq(Vec2::new(vx, 4.), 2e-5));
            }
        }
        Ok(())
    }
    #[test]
    fn mover_keeps_tangential_velocity_and_slides_past_the_hit() -> Result<()> {
        let mut w = PhysicsWorld2D::new();
        let body = w.create_body(Default::default(), PhysicsPose2D::at(Vec2::new(2., 0.)))?;
        let wall = w.create_shape(body, PhysicsGeometry2D::rectangle(Vec2::new(0.25, 8.))?, 1.)?;
        let mut input = WorldMoverInput2D {
            geometry: PhysicsGeometry2D::circle(Vec2::ZERO, 0.5)?,
            pose: Default::default(),
            target: Vec2::new(4., 2.),
            velocity: Vec2::new(8., 4.),
            overlap_filter: Default::default(),
            cast_filter: Default::default(),
            max_iterations: 8,
            tolerance: 1e-5,
            report_collisions: true,
        };
        let result = w.cast_mover(&input)?;
        assert!(result
            .pose
            .position
            .abs_diff_eq(Vec2::new(1.255, 2.), 0.001));
        assert!(result.velocity.abs_diff_eq(Vec2::Y * 4., 1e-4));
        assert_eq!(result.contacts[0].shape, wall);
        input.pose.position = Vec2::new(1.5, 0.);
        input.target = input.pose.position;
        input.report_collisions = false;
        let result = w.cast_mover(&input)?;
        assert!(result.pose.position.x <= 1.25501 && result.contacts.is_empty());
        Ok(())
    }

    #[test]
    fn native_push_limits_and_iteration_contacts() -> Result<()> {
        let mut missed = 0;
        for limit in [0., 0.125, 1000000.] {
            let mut w = PhysicsWorld2D::new();
            let b = w.create_body(Default::default(), PhysicsPose2D::at(Vec2::new(2., 0.)))?;
            let mut def = crate::physics::defaults::PhysicsDefaults2D::default().shape_definition();
            def.options.mover_push_limit = limit;
            let wall =
                w.create_defined_shape(b, PhysicsGeometry2D::rectangle(Vec2::new(0.25, 8.))?, def)?;
            for row in include_str!("testdata/mover.tsv").lines() {
                let f = row
                    .split_whitespace()
                    .map(str::parse::<f32>)
                    .collect::<Result<Vec<_>, _>>()?;
                if f[1] != limit {
                    continue;
                }
                let p = |i: usize| Vec2::from_slice(&f[i..]);
                let input = WorldMoverInput2D {
                    geometry: PhysicsGeometry2D::capsule(Vec2::NEG_Y * 0.25, Vec2::Y * 0.25, 0.5)?,
                    pose: PhysicsPose2D::at(Vec2::X * f[0]),
                    target: p(2),
                    velocity: Vec2::new(8., 4.),
                    max_iterations: f[4] as usize,
                    tolerance: f[5],
                    report_collisions: true,
                    ..Default::default()
                };
                let result = w.cast_mover(&input)?;
                if !result.pose.position.abs_diff_eq(p(6), 0.0001)
                    || !result.velocity.abs_diff_eq(p(8), 0.0001)
                    || result.contacts.len() != f[10] as usize
                    || result.contacts.iter().enumerate().any(|(i, c)| {
                        c.shape != wall
                            || !c.point.abs_diff_eq(p(11 + i * 4), 1e-4)
                            || !c.normal.abs_diff_eq(p(13 + i * 4), 1e-4)
                    })
                {
                    missed += 1;
                    if missed < 9 {
                        println!(
                            "MVMISS {row} => {:?} {:?} {:?}",
                            result.pose.position, result.velocity, result.contacts
                        );
                    }
                }
            }
        }
        assert_eq!(missed, 0);
        Ok(())
    }
}
