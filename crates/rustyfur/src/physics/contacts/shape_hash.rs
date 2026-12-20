use super::*;
use crate::components::{CapsuleDirection2D, SceneParent};
use anyhow::{Result, ensure};
use std::collections::HashSet;

/// Hash only the physics geometry of this component. The hash is opaque,
/// intended for comparisons within a build, never for persistent object IDs.
impl ColliderKey2D {
    pub fn get_shape_hash(self, world: &World) -> Result<u32> {
        ensure!(self.exists(world), "Missing collider");
        let entity = self.entity;
        let mut t = *world.get::<&Transform>(entity)?;
        let settings = settings(world, entity);
        let mut hash = 0x811c9dc5u32;
        if settings.disabled_colliders & (1 << self.kind as usize) != 0
            || world
                .entity(entity)?
                .has::<crate::motion::InactiveSceneObject>()
        {
            return Ok(hash);
        }
        let mut cursor = entity;
        let mut seen = HashSet::new();
        while seen.insert(cursor) {
            if world.entity(cursor)?.has::<Rigidbody2D>() {
                if cursor == entity {
                    t.position = glam::Vec3::ZERO;
                    t.rotation = glam::Quat::IDENTITY;
                } else {
                    let parent = world.get::<&Transform>(cursor)?;
                    let inv = parent.rotation.conjugate();
                    t.position = inv * (t.position - parent.position);
                    t.rotation = inv * t.rotation;
                }
                break;
            }
            let Ok(parent) = world.get::<&SceneParent>(cursor) else {
                break;
            };
            cursor = parent.0;
        }
        let mut word = |n: u32| {
            for b in n.to_le_bytes() {
                hash = (hash ^ u32::from(b)).wrapping_mul(0x01000193);
            }
        };
        let bits = |f: f32| if f == 0. { 0 } else { f.to_bits() };
        let mut shape = |vertices: &[Vec2], radius: f32, neighbors: Option<[Vec2; 2]>| {
            word(vertices.len() as u32);
            word(bits(radius));
            word(neighbors.is_some() as u32);
            for v in vertices
                .iter()
                .copied()
                .chain(neighbors.into_iter().flatten())
            {
                word(bits(v.x));
                word(bits(v.y));
            }
        };
        let pos = t.position.truncate();
        let scale = t.scale.truncate();
        let rotate = |v: Vec2| pos + (t.rotation * v.extend(0.)).truncate();
        match self.kind {
            ColliderKind2D::Circle => {
                let c = world.get::<&CircleCollider2D>(entity)?;
                shape(
                    &[rotate(c.offset * scale)],
                    c.radius * scale.abs().max_element(),
                    None,
                );
            }
            ColliderKind2D::Box => {
                let h = world.get::<&Collider2D>(entity)?.half_extents * scale.abs();
                let o = settings.offsets.box_offset * scale;
                let v = [-h, Vec2::new(h.x, -h.y), h, Vec2::new(-h.x, h.y)].map(|p| rotate(o + p));
                shape(&v, 0., None);
            }
            ColliderKind2D::Capsule => {
                let c = world.get::<&CapsuleCollider2D>(entity)?;
                let axis = if c.direction == CapsuleDirection2D::Vertical {
                    Vec2::Y
                } else {
                    Vec2::X
                };
                let radius = c.radius * axis.perp().dot(scale).abs();
                let arm = axis
                    * ((c.half_segment + c.radius) * axis.dot(scale).abs() - radius).max(0.00245);
                shape(
                    &[
                        rotate(c.offset * scale - arm),
                        rotate(c.offset * scale + arm),
                    ],
                    radius,
                    None,
                );
            }
            _ => {
                let transforms = HashMap::from([(entity, t)]);
                for object in
                    geometry_with_triggers(world, Some(&transforms), true, |e| e == entity)
                {
                    for (_, parts) in object.components().filter(|(k, _)| *k == self) {
                        for part in parts {
                            let (v, r) = part.core();
                            shape(v, r, part.chain_neighbors);
                        }
                    }
                }
            }
        }
        Ok(hash)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn same_and_changed_shapes_match_native_transitions() -> Result<()> {
        let reference: Vec<Vec<u32>> = include_str!("unity_hashes.txt")
            .lines()
            .map(|line| {
                line.split_whitespace()
                    .map(|n| n.parse().unwrap())
                    .collect()
            })
            .collect();
        let mut actual = vec![];
        for body in [false, true] {
            let mut world = World::new();
            let e = world.spawn((
                Transform::default(),
                CollisionSettings2D::default(),
                Collider2D {
                    half_extents: Vec2::splat(0.5),
                },
                CircleCollider2D {
                    radius: 0.5,
                    offset: Vec2::ZERO,
                },
                CapsuleCollider2D {
                    radius: 0.5,
                    half_segment: 0.5,
                    direction: CapsuleDirection2D::Vertical,
                    offset: Vec2::ZERO,
                },
                PolygonCollider2D {
                    points: vec![Vec2::ZERO, Vec2::X, Vec2::Y],
                    ..Default::default()
                },
                EdgeCollider2D {
                    radius: 0.,
                    points: vec![Vec2::ZERO, Vec2::X],
                },
            ));
            if body {
                world.insert_one(e, Rigidbody2D::default())?;
            }
            use ColliderKind2D::*;
            for step in 0..9 {
                match step {
                    1 => world.get::<&mut Transform>(e)?.position = glam::Vec3::new(3., 4., 0.),
                    2 => {
                        world.get::<&mut Transform>(e)?.rotation =
                            glam::Quat::from_rotation_z(std::f32::consts::FRAC_PI_4)
                    }
                    3 => world.get::<&mut Transform>(e)?.scale = glam::Vec3::new(2., 3., 1.),
                    4 => world
                        .get::<&mut CollisionSettings2D>(e)?
                        .set_collider_trigger(Circle, Some(true)),
                    5 | 6 => world
                        .get::<&mut CollisionSettings2D>(e)?
                        .set_collider_enabled(Circle, step == 6),
                    7 => world.get::<&mut CircleCollider2D>(e)?.offset = Vec2::X,
                    8 => {
                        *world.get::<&mut Transform>(e)? = Transform::default();
                        world.get::<&mut CircleCollider2D>(e)?.offset = Vec2::ZERO;
                    }
                    _ => {}
                }
                actual.push([Circle, Box, Capsule, Polygon, Edge].map(|kind| {
                    ColliderKey2D { entity: e, kind }
                        .get_shape_hash(&world)
                        .unwrap()
                }));
            }
        }
        assert_eq!(reference.len(), actual.len());
        for i in 0..actual.len() {
            for j in 0..i {
                for k in 0..5 {
                    assert_eq!(
                        actual[i][k] == actual[j][k],
                        reference[i][k] == reference[j][k],
                        "states {i}/{j} kind {k}"
                    );
                }
            }
        }
        Ok(())
    }
}
