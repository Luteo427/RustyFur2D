use super::{GeometryManifold2D, PhysicsGeometry2D, PhysicsPose2D, SegmentGeometry2D};
use crate::physics::chain_segment::ChainSegment2D;
use anyhow::{ensure, Result};
use glam::Vec2;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct SegmentDistance2D {
    pub closest1: Vec2,
    pub closest2: Vec2,
    pub fraction1: f32,
    pub fraction2: f32,
    pub distance: f32,
}

impl SegmentGeometry2D {
    /// Closest points on two finite segments in world coordinates.
    pub fn distance_at(
        self,
        pose: PhysicsPose2D,
        other: Self,
        other_pose: PhysicsPose2D,
    ) -> SegmentDistance2D {
        if !self.is_valid()
            || !other.is_valid()
            || !pose.position.is_finite()
            || !other_pose.position.is_finite()
            || !pose.radians.is_finite()
            || !other_pose.radians.is_finite()
        {
            return SegmentDistance2D::default();
        }
        let a = pose.point(self.point1);
        let b = other_pose.point(other.point1);
        let u = pose.point(self.point2) - a;
        let v = other_pose.point(other.point2) - b;
        let between = a - b;
        let uu = u.length_squared();
        let vv = v.length_squared();
        let uv = u.dot(v);
        let ur = u.dot(between);
        let vr = v.dot(between);
        let determinant = uu * vv - uv * uv;
        let mut s = if determinant > 0. {
            ((uv * vr - ur * vv) / determinant).clamp(0., 1.)
        } else {
            0.
        };
        let t = if vv > 0. { (uv * s + vr) / vv } else { 0. };
        if (t < 0. || t > 1. || vv == 0.) && uu > 0. {
            s = ((uv * t.clamp(0., 1.) - ur) / uu).clamp(0., 1.);
        }
        let t = t.clamp(0., 1.);
        let closest1 = a + u * s;
        let closest2 = b + v * t;
        SegmentDistance2D {
            closest1,
            closest2,
            fraction1: s,
            fraction2: t,
            distance: closest1.distance(closest2),
        }
    }
}

impl ChainSegment2D {
    /// A clockwise-facing edge owns its front and only the portions of its ends
    /// that do not belong to either adjacent edge.
    pub fn intersect_circle(
        self,
        pose: PhysicsPose2D,
        circle: &PhysicsGeometry2D,
        circle_pose: PhysicsPose2D,
    ) -> Result<GeometryManifold2D> {
        let [center] = circle.vertices() else {
            anyhow::bail!("Expected a circle");
        };
        ensure!(
            pose.radians.is_finite()
                && circle_pose.radians.is_finite()
                && pose.position.is_finite()
                && circle_pose.position.is_finite(),
            "Invalid physics pose"
        );
        let [previous, first, last, next] = *self.vertices();
        let segment = SegmentGeometry2D::new(first, last);
        let relative = circle_pose.position - pose.position + circle_pose.vector(*center);
        let local = Vec2::from_angle(-pose.radians).rotate(relative);
        let edge = last - first;
        let at_start = local - first;
        let at_end = local - last;
        if !segment.is_valid()
            || edge.perp_dot(at_start) > 0.
            || (edge.dot(at_start) <= 0. && (first - previous).dot(at_start) <= 0.)
            || (edge.dot(at_end) >= 0. && (next - last).dot(at_end) > 0.)
        {
            return Ok(GeometryManifold2D::default());
        }
        segment.intersect_circle(pose, circle, circle_pose)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn segment_witnesses_and_fractions_follow_each_pose() {
        let a = SegmentGeometry2D::new(Vec2::ZERO, Vec2::X * 4.);
        let b = SegmentGeometry2D::new(Vec2::ZERO, Vec2::Y * 2.);
        let result = a.distance_at(Default::default(), b, PhysicsPose2D::at(Vec2::new(1., -1.)));
        assert_eq!((result.closest1, result.closest2), (Vec2::X, Vec2::X));
        assert_eq!((result.fraction1, result.fraction2), (0.25, 0.5));
        assert_eq!(
            a.distance_at(
                Default::default(),
                SegmentGeometry2D::new(Vec2::X, Vec2::X),
                Default::default()
            ),
            SegmentDistance2D::default()
        );
    }

    #[test]
    fn chain_circle_filters_back_faces_and_assigns_shared_endpoints() -> Result<()> {
        let chain = ChainSegment2D::new(Vec2::NEG_X, Vec2::ZERO, Vec2::X, Vec2::X * 2.)?;
        let circle = PhysicsGeometry2D::circle(Vec2::ZERO, 0.5)?;
        for (x, y, n) in [
            (0.5, -0.5, 1),
            (0.5, 0.1, 0),
            (-0.1, -0.1, 0),
            (1.1, -0.1, 0),
        ] {
            let contact = chain.intersect_circle(
                Default::default(),
                &circle,
                PhysicsPose2D::at(Vec2::new(x, y)),
            )?;
            assert_eq!(contact.active_points().len(), n);
        }
        Ok(())
    }
}
