use super::geometry::{PhysicsGeometry2D, PhysicsPose2D};
use anyhow::{ensure, Result};
use glam::Vec2;

#[derive(Clone, Copy, Debug)]
pub struct ShapeSweep2D {
    pub start: PhysicsPose2D,
    pub end: PhysicsPose2D,
    /// Position of the pivot in the local shape; start/end positions place this pivot.
    pub local_center: Vec2,
}

impl ShapeSweep2D {
    pub fn pose(self, fraction: f32) -> PhysicsPose2D {
        let radians = self.start.radians + (self.end.radians - self.start.radians) * fraction;
        PhysicsPose2D {
            position: self.start.position.lerp(self.end.position, fraction)
                - Vec2::from_angle(radians).rotate(self.local_center),
            radians,
        }
    }

    fn angular_speed_bound(self, shape: &PhysicsGeometry2D) -> f32 {
        shape
            .vertices()
            .iter()
            .map(|p| p.distance(self.local_center))
            .fold(0., f32::max)
            * (self.end.radians - self.start.radians).abs()
    }
    fn valid(self) -> bool {
        self.start.position.is_finite()
            && self.end.position.is_finite()
            && self.start.radians.is_finite()
            && self.end.radians.is_finite()
            && self.local_center.is_finite()
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ImpactState2D {
    Overlapped,
    Hit,
    Separated,
    Failed,
}

#[derive(Clone, Copy, Debug)]
pub struct TimeOfImpact2D {
    pub state: ImpactState2D,
    pub fraction: f32,
    pub point: Vec2,
    pub normal: Vec2,
}

/// Conservative advancement on a separating axis, including rotational motion of both proxies.
pub fn time_of_impact(
    a: &PhysicsGeometry2D,
    sweep_a: ShapeSweep2D,
    b: &PhysicsGeometry2D,
    sweep_b: ShapeSweep2D,
    max_fraction: f32,
) -> Result<TimeOfImpact2D> {
    ensure!(
        sweep_a.valid() && sweep_b.valid() && (0.0..=1.0).contains(&max_fraction),
        "Invalid shape sweep"
    );
    let relative = (sweep_a.end.position - sweep_a.start.position)
        - (sweep_b.end.position - sweep_b.start.position);
    let angular = sweep_a.angular_speed_bound(a) + sweep_b.angular_speed_bound(b);
    let mut fraction = 0.;
    let result = |state, fraction| TimeOfImpact2D {
        state,
        fraction,
        point: Vec2::ZERO,
        normal: Vec2::ZERO,
    };
    for _ in 0..96 {
        let first = a.transformed(sweep_a.pose(fraction)).convex();
        let second = b.transformed(sweep_b.pose(fraction)).convex();
        let (normal, gap) = first.separation(&second);
        if !gap.is_finite() {
            break;
        }
        if gap <= 1e-5 {
            let tangent = normal.perp();
            let (pa, lo_a, hi_a) = first.feature(normal, tangent, Vec2::ZERO);
            let (pb, lo_b, hi_b) = second.feature(-normal, tangent, Vec2::ZERO);
            return Ok(TimeOfImpact2D {
                state: if fraction == 0. && gap < 0. {
                    ImpactState2D::Overlapped
                } else {
                    ImpactState2D::Hit
                },
                fraction,
                normal,
                point: 0.5 * (normal * (pa - pb) + tangent * (lo_a.max(lo_b) + hi_a.min(hi_b))),
            });
        }
        let rate = angular + normal.dot(relative);
        if rate <= 0. || gap > rate * (max_fraction - fraction) + 1e-5 {
            return Ok(result(ImpactState2D::Separated, max_fraction));
        }
        let next = (fraction + gap / rate).min(max_fraction);
        if next <= fraction {
            break;
        }
        fraction = next;
    }
    Ok(result(ImpactState2D::Failed, fraction))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn swept_shapes_report_first_hit_initial_overlap_and_angular_collision() -> Result<()> {
        let circle = PhysicsGeometry2D::circle(Vec2::ZERO, 0.5)?;
        let stationary = ShapeSweep2D {
            start: Default::default(),
            end: Default::default(),
            local_center: Vec2::ZERO,
        };
        let moving = ShapeSweep2D {
            start: PhysicsPose2D::at(Vec2::X * 4.),
            end: PhysicsPose2D::at(-Vec2::X * 4.),
            ..stationary
        };
        let hit = time_of_impact(&circle, stationary, &circle, moving, 1.)?;
        assert_eq!(hit.state, ImpactState2D::Hit);
        assert!((hit.fraction - 0.375).abs() < 1e-5);
        assert!(hit.point.distance(Vec2::X * 0.5) < 1e-5);
        assert_eq!(
            time_of_impact(&circle, stationary, &circle, moving, 0.2)?.state,
            ImpactState2D::Separated
        );
        assert_eq!(
            time_of_impact(&circle, stationary, &circle, stationary, 1.)?.state,
            ImpactState2D::Overlapped
        );
        let blade = PhysicsGeometry2D::segment(Vec2::ZERO, Vec2::X * 3.)?;
        let turn = ShapeSweep2D {
            end: PhysicsPose2D {
                radians: std::f32::consts::PI,
                ..Default::default()
            },
            ..stationary
        };
        let top = PhysicsPose2D::at(Vec2::Y * 2.);
        let hit = time_of_impact(
            &blade,
            turn,
            &circle,
            ShapeSweep2D {
                start: top,
                end: top,
                ..stationary
            },
            1.,
        )?;
        assert_eq!(hit.state, ImpactState2D::Hit);
        assert!((0.3..0.5).contains(&hit.fraction));
        Ok(())
    }
}
