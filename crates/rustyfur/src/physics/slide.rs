use super::*;
use anyhow::{ensure, Result};
use hecs::{Entity, World};

#[derive(Clone, Copy, Debug)]
pub struct SlideMovement2D {
    pub max_iterations: u32,
    pub surface_slide_angle: f32,
    pub gravity_slip_angle: f32,
    pub surface_up: Vec2,
    pub surface_anchor: Vec2,
    pub gravity: Vec2,
    pub start_position: Option<Vec2>,
    pub layer_mask: Option<u32>,
    pub selected_collider: Option<ColliderKey2D>,
    pub attached_triggers: bool,
    pub no_move: bool,
    pub simulation_move: bool,
}
impl Default for SlideMovement2D {
    fn default() -> Self {
        Self {
            max_iterations: 3,
            surface_slide_angle: 90.,
            gravity_slip_angle: 90.,
            surface_up: Vec2::Y,
            surface_anchor: -Vec2::Y,
            gravity: Vec2::new(0., -9.81),
            start_position: None,
            layer_mask: None,
            selected_collider: None,
            attached_triggers: false,
            no_move: false,
            simulation_move: false,
        }
    }
}
impl SlideMovement2D {
    pub fn set_layer_mask(&mut self, mask: u32) {
        self.layer_mask = Some(mask);
    }
    pub fn set_start_position(&mut self, point: Vec2) {
        self.start_position = Some(point);
    }
}
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct SlideResults2D {
    pub remaining_velocity: Vec2,
    pub position: Vec2,
    pub iterations_used: u32,
    pub slide_hit: Option<ColliderHit2D>,
    pub surface_hit: Option<ColliderHit2D>,
}
/// Sweep all selected shapes from the requested pose, projecting the unspent travel onto contacts.
pub fn slide_body(
    world: &mut World,
    owner: Entity,
    velocity: Vec2,
    dt: f32,
    movement: SlideMovement2D,
) -> Result<SlideResults2D> {
    ensure!(
        dt.is_finite()
            && dt >= 0.
            && velocity.is_finite()
            && movement.gravity.is_finite()
            && movement.surface_anchor.is_finite()
            && movement.surface_up.is_finite()
            && movement.start_position.is_none_or(|p| p.is_finite())
            && movement.surface_slide_angle.is_finite()
            && movement.gravity_slip_angle.is_finite(),
        "Invalid slide parameters"
    );
    ensure!(
        world.entity(owner)?.has::<Rigidbody2D>(),
        "Owner has no rigid body"
    );
    let transform = *world.get::<&Transform>(owner)?;
    let rotation = transform.rotation.to_euler(glam::EulerRot::XYZ).2;
    let query = ColliderInspection2D::new(world);
    if let Some(key) = movement.selected_collider {
        ensure!(
            query.attached_colliders(owner, true).any(|k| k == key),
            "Selected collider belongs to another body"
        );
    }
    let cast = |position, travel| {
        query.slide_cast(
            owner,
            geometry::PhysicsPose2D {
                position,
                radians: rotation,
            },
            travel,
            &movement,
        )
    };
    let mut result = SlideResults2D {
        position: movement
            .start_position
            .unwrap_or(transform.position.truncate()),
        ..Default::default()
    };
    let up = movement.surface_up.normalize_or_zero();
    let slope = |hit: ColliderHit2D| hit.normal.dot(up).clamp(-1., 1.).acos().to_degrees();
    // Body casts stop at the solver's target separation. Leave a further
    // contact offset along the direction of travel without moving backwards.
    let advance = |hit: ColliderHit2D| (hit.distance - 0.01).max(0.);
    let mut travel = velocity * dt;
    for i in 0..movement.max_iterations {
        result.iterations_used = i + 1;
        result.remaining_velocity = Vec2::ZERO;
        let mut next = Vec2::ZERO;
        if let Some(hit) = cast(result.position, travel) {
            result.slide_hit = Some(hit);
            let direction = travel.normalize_or_zero();
            let step = advance(hit);
            result.position += direction * step;
            if slope(hit) <= movement.surface_slide_angle + 0.0001 {
                let remaining = (travel.length() - step).max(0.);
                let tangent = hit.normal.perp();
                let along = direction.dot(tangent);
                if along.abs() > 1e-6 {
                    next = tangent * (along * remaining);
                    result.remaining_velocity = tangent * (along.signum() * remaining);
                }
            }
        } else {
            result.position += travel;
        }
        if let Some(hit) = cast(result.position, movement.surface_anchor) {
            result.position += movement.surface_anchor.normalize_or_zero() * advance(hit);
            result.surface_hit = Some(hit);
        }
        if next.length_squared() <= 1e-12 {
            result.remaining_velocity = Vec2::ZERO;
            break;
        }
        travel = next;
    }
    // Gravity is a separate sweep and never consumes a velocity iteration.
    let fall = movement.gravity * dt;
    if let Some(hit) = cast(result.position, fall) {
        result.surface_hit = Some(hit);
        if result.slide_hit.is_none() {
            result.position += fall.normalize_or_zero() * advance(hit);
            if velocity == Vec2::ZERO && slope(hit) > movement.gravity_slip_angle + 0.0001 {
                let tangent = hit.normal.perp();
                let slip = tangent
                    * (tangent.dot(fall.normalize_or_zero())
                        * (fall.length() - hit.distance).max(0.));
                result.position += cast(result.position, slip)
                    .map_or(slip, |next| slip.normalize_or_zero() * advance(next));
            }
        }
    } else {
        result.position += fall;
    }
    if !movement.no_move {
        if movement.simulation_move {
            move_body_position(world, owner, result.position)?;
        } else {
            world.get::<&mut Transform>(owner)?.position =
                result.position.extend(transform.position.z);
        }
    }
    Ok(result)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn slide_parameters_select_mask_and_start_without_moving_owner() -> Result<()> {
        let mut w = World::new();
        let body = w.spawn((
            Transform::default(),
            Rigidbody2D {
                body_type: BodyType2D::Kinematic,
                ..Default::default()
            },
            Collider2D {
                half_extents: Vec2::splat(0.5),
            },
        ));
        w.spawn((
            Transform::at(glam::Vec3::new(4., 4., 0.)),
            Collider2D {
                half_extents: Vec2::splat(0.5),
            },
            CollisionSettings2D {
                layer: 3,
                ..Default::default()
            },
        ));
        let mut m = SlideMovement2D {
            no_move: true,
            gravity: Vec2::new(0., -8.),
            ..Default::default()
        };
        m.set_start_position(Vec2::new(3., 4.));
        m.set_layer_mask(0);
        let r = slide_body(&mut w, body, Vec2::new(2., 1.), 0.25, m)?;
        assert_eq!(r.position, Vec2::new(3.5, 2.25));
        assert_eq!(w.get::<&Transform>(body)?.position, glam::Vec3::ZERO);
        m.set_layer_mask(1 << 3);
        m.set_start_position(Vec2::new(0., 4.));
        m.gravity = Vec2::ZERO;
        let r = slide_body(&mut w, body, Vec2::X * 6., 1., m)?;
        assert!(r.slide_hit.is_some());
        assert!((r.position.x - 2.985).abs() < 1e-4);
        let mat = PhysicsMaterial2D::named("Ice");
        mat.apply(&mut w, body)?;
        assert_eq!(w.get::<&PhysicsMaterial2D>(body)?.friction, 0.4);
        Ok(())
    }

    #[test]
    fn native_slide_cases() -> Result<()> {
        let mut missed = 0;
        for row in include_str!("testdata/slide.tsv").lines() {
            let v = row
                .split_whitespace()
                .map(str::parse::<f32>)
                .collect::<Result<Vec<_>, _>>()?;
            let mut world = World::new();
            let body = world.spawn((
                Transform::at(Vec2::new(0., v[2]).extend(0.)),
                Rigidbody2D {
                    body_type: BodyType2D::Kinematic,
                    ..Default::default()
                },
            ));
            if v[0] == 72. {
                world.insert_one(
                    body,
                    Collider2D {
                        half_extents: Vec2::splat(0.5),
                    },
                )?;
            } else {
                world.insert_one(
                    body,
                    CircleCollider2D {
                        radius: 0.5,
                        offset: Vec2::ZERO,
                    },
                )?;
            }
            let rotation = glam::Quat::from_rotation_z(v[1].to_radians());
            world.spawn((
                Transform {
                    position: rotation * glam::Vec3::NEG_Y * 0.5,
                    rotation,
                    ..Default::default()
                },
                Collider2D {
                    half_extents: Vec2::new(15., 0.5),
                },
                CollisionSettings2D {
                    follow_rotation: true,
                    ..Default::default()
                },
            ));
            let velocity = [
                Vec2::ZERO,
                Vec2::X,
                Vec2::NEG_Y,
                Vec2::new(1., -1.),
                Vec2::Y,
            ][v[4] as usize]
                * 3.;
            let r = slide_body(
                &mut world,
                body,
                velocity,
                0.5,
                SlideMovement2D {
                    max_iterations: v[5] as u32,
                    gravity: Vec2::NEG_Y * 2. * v[3],
                    surface_anchor: if v[0] == 71. { Vec2::NEG_Y } else { Vec2::ZERO },
                    surface_slide_angle: if v[0] == 70. { 40. } else { 90. },
                    gravity_slip_angle: if v[0] == 70. { 20. } else { 90. },
                    no_move: true,
                    ..Default::default()
                },
            )?;
            let hit = |h: Option<ColliderHit2D>, i: usize| {
                h.map_or(v[i] < 0., |h| {
                    (h.distance - v[i]).abs() < 0.0001
                        && h.normal.abs_diff_eq(Vec2::from_slice(&v[i + 1..]), 0.0001)
                })
            };
            if !(r.position.abs_diff_eq(Vec2::from_slice(&v[6..]), 0.0001)
                && r.remaining_velocity
                    .abs_diff_eq(Vec2::from_slice(&v[8..]), 0.0001)
                && r.iterations_used == v[10] as u32
                && hit(r.slide_hit, 11)
                && hit(r.surface_hit, 14))
            {
                missed += 1;
                if missed < 25 {
                    println!("SLMISS {row} {r:?}");
                }
            }
        }
        assert_eq!(missed, 0);
        Ok(())
    }

    #[test]
    fn deferred_slide_uses_motion_target_and_restores_velocity() -> Result<()> {
        let mut world = World::new();
        let body = world.spawn((
            Transform::default(),
            Rigidbody2D {
                body_type: BodyType2D::Kinematic,
                ..Default::default()
            },
            Velocity(Vec2::Y),
        ));
        let r = slide_body(
            &mut world,
            body,
            Vec2::X,
            0.5,
            SlideMovement2D {
                gravity: Vec2::ZERO,
                simulation_move: true,
                ..Default::default()
            },
        )?;
        assert_eq!(world.get::<&Transform>(body)?.position, glam::Vec3::ZERO);
        step_bodies(&mut world, 0.1);
        assert_eq!(
            world.get::<&Transform>(body)?.position.truncate(),
            r.position
        );
        assert_eq!(world.get::<&Velocity>(body)?.0, Vec2::Y);
        Ok(())
    }
}
