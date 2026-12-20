use super::*;
use std::ops::ControlFlow;

/// Region dimensions are full sizes in world units. Box angles are in degrees.
#[derive(Clone, Copy, Debug)]
pub enum OverlapRegion2D {
    Point(Vec2),
    Circle {
        center: Vec2,
        radius: f32,
    },
    Box {
        center: Vec2,
        size: Vec2,
        degrees: f32,
    },
    Capsule {
        center: Vec2,
        size: Vec2,
        direction: crate::components::CapsuleDirection2D,
        degrees: f32,
    },
    Area {
        first: Vec2,
        second: Vec2,
    },
}
impl OverlapRegion2D {
    pub(super) fn shape(self) -> Option<ConvexShape> {
        match self {
            Self::Point(p) => Self::Circle {
                center: p,
                radius: 0.,
            }
            .shape(),
            Self::Circle { center, radius }
                if center.is_finite() && radius.is_finite() && radius >= 0. =>
            {
                Some(ConvexShape::new(vec![center], radius))
            }
            Self::Circle { .. } => None,
            Self::Box {
                center,
                size,
                degrees,
            } => PhysicsQuery2D::rounded_box(center, size, degrees.to_radians(), 0.),
            Self::Capsule {
                center,
                size,
                direction,
                degrees,
            } => {
                if !center.is_finite()
                    || !size.is_finite()
                    || size.min_element() < 0.
                    || !degrees.is_finite()
                {
                    return None;
                }
                let (axis, along, across) = match direction {
                    crate::components::CapsuleDirection2D::Horizontal => (Vec2::X, size.x, size.y),
                    crate::components::CapsuleDirection2D::Vertical => (Vec2::Y, size.y, size.x),
                };
                let half = (along - across).max(0.) * 0.5;
                let end = Vec2::from_angle(degrees.to_radians()).rotate(axis) * half;
                let vertices = if half == 0. {
                    vec![center]
                } else {
                    vec![center - end, center + end]
                };
                Some(ConvexShape::new(vertices, across * 0.5))
            }
            Self::Area { first, second } => PhysicsQuery2D::rounded_box(
                first * 0.5 + second * 0.5,
                (second - first).abs(),
                0.,
                0.,
            ),
        }
    }
}
impl PhysicsFilter2D {
    /// Unity's default 2D raycast layers include every layer except Ignore Raycast (2).
    pub fn default_raycast_layers(include_triggers: bool) -> Self {
        Self {
            mask: !(1 << 2),
            include_triggers,
            ignore: None,
        }
    }
}
impl PhysicsQuery2D {
    pub(super) fn indices_in_depth_order(&self) -> &[usize] {
        self.indices_by_depth.get_or_init(|| {
            let mut indices: Vec<_> = (0..self.objects.len()).collect();
            indices.sort_unstable_by(|&a, &b| {
                let (a, b) = (&self.objects[a], &self.objects[b]);
                a.depth.total_cmp(&b.depth).then(a.entity.cmp(&b.entity))
            });
            indices
        })
    }
    /// Store the returned collider keys in memory owned by the supplied allocator.
    pub fn region_in<A: allocator_api2::alloc::Allocator>(
        &self,
        region: OverlapRegion2D,
        filter: PhysicsFilter2D,
        allocator: A,
    ) -> allocator_api2::vec::Vec<ColliderKey2D, A> {
        let mut hits = allocator_api2::vec::Vec::new_in(allocator);
        self.visit_region(region, filter, |key| {
            hits.push(key);
            ControlFlow::Continue(())
        });
        hits
    }
    fn visit_region(
        &self,
        region: OverlapRegion2D,
        filter: PhysicsFilter2D,
        mut visit: impl FnMut(ColliderKey2D) -> ControlFlow<()>,
    ) {
        let Some(shape) = region.shape() else {
            return;
        };
        let indices = self.indices_in_depth_order();
        for &index in indices {
            let object = &self.objects[index];
            if !self.accepts(object, filter) {
                continue;
            }
            for (key, parts) in object.components() {
                if parts.iter().any(|part| part.contact(&shape).is_some()) && visit(key).is_break()
                {
                    return;
                }
            }
        }
    }
    pub fn first_in_region(
        &self,
        region: OverlapRegion2D,
        filter: PhysicsFilter2D,
    ) -> Option<ColliderKey2D> {
        let mut hit = None;
        self.visit_region(region, filter, |key| {
            hit = Some(key);
            ControlFlow::Break(())
        });
        hit
    }
    /// Replace the previous contents, retaining the caller's capacity.
    pub fn collect_region(
        &self,
        region: OverlapRegion2D,
        filter: PhysicsFilter2D,
        hits: &mut Vec<ColliderKey2D>,
    ) -> usize {
        hits.clear();
        self.visit_region(region, filter, |key| {
            hits.push(key);
            ControlFlow::Continue(())
        });
        hits.len()
    }
    pub fn region_hits(
        &self,
        region: OverlapRegion2D,
        filter: PhysicsFilter2D,
    ) -> Vec<ColliderKey2D> {
        let mut hits = Vec::new();
        self.collect_region(region, filter, &mut hits);
        hits
    }
    /// Write up to the slice capacity, leaving the unused tail intact.
    pub fn region_into(
        &self,
        region: OverlapRegion2D,
        filter: PhysicsFilter2D,
        hits: &mut [ColliderKey2D],
    ) -> usize {
        let mut iter = hits.iter_mut();
        let mut count = 0;
        if iter.len() > 0 {
            self.visit_region(region, filter, |key| {
                *iter.next().unwrap() = key;
                count += 1;
                if iter.len() == 0 {
                    ControlFlow::Break(())
                } else {
                    ControlFlow::Continue(())
                }
            });
        }
        count
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn capsule_short_axis_uses_the_diameter_perpendicular_to_its_direction() {
        use crate::components::CapsuleDirection2D::*;
        let mut world = World::new();
        world.spawn((
            Transform::at(Vec2::new(1.25, 1.25).extend(0.)),
            CircleCollider2D {
                offset: Vec2::ZERO,
                radius: 0.01,
            },
        ));
        let query = PhysicsQuery2D::new(&world);
        for (dir, expected) in [(Horizontal, false), (Vertical, true)] {
            let region = OverlapRegion2D::Capsule {
                center: Vec2::ZERO,
                size: Vec2::new(4., 2.),
                direction: dir,
                degrees: 0.,
            };
            assert_eq!(
                query.first_in_region(region, Default::default()).is_some(),
                expected
            );
        }
    }
    #[test]
    fn region_modes_preserve_component_identity_depth_and_output_capacity() -> anyhow::Result<()> {
        let mut world = World::new();
        let collider = Collider2D {
            half_extents: Vec2::ONE,
        };
        let high = world.spawn((Transform::at(Vec2::ZERO.extend(3.)), collider));
        let low = world.spawn((
            Transform::at(Vec2::ZERO.extend(-2.)),
            collider,
            crate::components::CircleCollider2D {
                radius: 0.5,
                offset: Vec2::ZERO,
            },
        ));
        world.spawn((
            Transform::at(Vec2::ZERO.extend(-3.)),
            collider,
            CollisionSettings2D {
                layer: 2,
                ..Default::default()
            },
        ));
        let mut query = PhysicsQuery2D::new(&world);
        let filter = PhysicsFilter2D::default_raycast_layers(true);
        for region in [
            OverlapRegion2D::Point(Vec2::ZERO),
            OverlapRegion2D::Circle {
                center: Vec2::ZERO,
                radius: 1.,
            },
            OverlapRegion2D::Box {
                center: Vec2::ZERO,
                size: Vec2::ONE,
                degrees: 30.,
            },
            OverlapRegion2D::Area {
                first: Vec2::ONE,
                second: -Vec2::ONE,
            },
        ] {
            let all = query.region_hits(region, filter);
            assert_eq!(
                all.iter().map(|k| k.entity).collect::<Vec<_>>(),
                [low, low, high]
            );
            assert_ne!(all[0].kind, all[1].kind);
            assert_eq!(query.first_in_region(region, filter), Some(all[0]));
            let mut output = [all[2]; 2];
            assert_eq!(query.region_into(region, filter, &mut output), 2);
            assert_eq!(output, all[..2]);
            let mut list = all.clone();
            assert_eq!(
                query.collect_region(OverlapRegion2D::Point(Vec2::splat(30.)), filter, &mut list),
                0
            );
        }
        query.ranges.set_depth(2., 4.)?;
        assert_eq!(
            query
                .first_in_region(OverlapRegion2D::Point(Vec2::ZERO), filter)
                .unwrap()
                .entity,
            high
        );
        Ok(())
    }
}
