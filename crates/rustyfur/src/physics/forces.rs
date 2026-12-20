use super::*;
use hecs::{Entity, World};

/// Rigid-body local center of mass and inertia divided by mass, both expressed in physics units.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct BodyMassFrame2D {
    pub local_center: Vec2,
    pub inertia_per_mass: f32,
}
impl BodyMassFrame2D {
    pub fn world_center(self, transform: &Transform) -> Vec2 {
        transform.position.truncate()
            + (transform.rotation * self.local_center.extend(0.)).truncate()
    }
}
mod legacy_mass;
pub(super) use legacy_mass::frame as mass_frame;

pub fn world_center_of_mass(world:&World,entity:Entity)->anyhow::Result<Vec2>{
    let transform=world.get::<&Transform>(entity)?;
    Ok(mass_frame(world,entity)?.world_center(&transform))
}
/// Moment of inertia about the center of mass, in mass times squared world units.
pub fn moment_of_inertia(world:&World,entity:Entity)->anyhow::Result<f32>{
    let inertia=world.get::<&Rigidbody2D>(entity)?.mass*mass_frame(world,entity)?.inertia_per_mass;
    anyhow::ensure!(inertia.is_finite()&&inertia>0.,"Invalid moment of inertia");
    Ok(inertia)
}

struct PendingTorque2D(f32);
pub(super) fn pending_load(world: &World, e: Entity) -> (Vec2, f32) {
    (world.get::<&PendingForce2D>(e).map_or(Vec2::ZERO, |f| f.0),
     world.get::<&PendingTorque2D>(e).map_or(0., |t| t.0))
}

pub(super) fn accumulate_load(world: &mut World, e: Entity, force: Vec2, torque: f32) -> anyhow::Result<()> {
    let (previous_force, previous_torque) = pending_load(world, e);
    let next_force = previous_force + force;
    let next_torque = previous_torque + torque;
    anyhow::ensure!(next_force.is_finite() && next_torque.is_finite(), "Wind load overflow");
    world.insert(e, (PendingForce2D(next_force), PendingTorque2D(next_torque)))?;
    Ok(())
}
pub(super) fn clear_torque(world: &mut World, e: Entity) {
    let _ = world.remove_one::<PendingTorque2D>(e);
}

/// Stops a local dynamic body, clears queued impulses and suspends gravity until woken.
pub fn sleep_body(world: &mut World, entity: Entity) -> anyhow::Result<()> {
    let kind = world.get::<&Rigidbody2D>(entity)?.body_type;
    if kind != BodyType2D::Dynamic
        || world
            .get::<&crate::network::RemoteAuthority2D>(entity)
            .is_ok()
    {
        return Ok(());
    }
    world.get::<&mut Velocity>(entity)?.0 = Vec2::ZERO;
    if let Ok(mut angular) = world.get::<&mut AngularVelocity2D>(entity) {
        angular.0 = 0.;
    }
    let _ = world.remove_one::<PendingTorque2D>(entity);
    let _ = world.remove_one::<PendingForce2D>(entity);
    let previous = world.get::<&BodySleep2D>(entity).map_or_else(|_| BodySleep2D::default(), |s| *s);
    world.insert_one(
        entity,
        BodySleep2D {
            quiet: 0.5,
            forced: true,
            ..previous
        },
    )?;
    Ok(())
}

/// Positive torque turns counterclockwise. Angular velocity is in radians per second.
pub fn add_torque(
    world: &mut World,
    entity: Entity,
    torque: f32,
    mode: ForceMode2D,
) -> anyhow::Result<()> {
    apply_at(world, entity, Vec2::ZERO, torque, mode)
}

/// Applies a world-space force or impulse about the body's center of mass.
pub fn add_force_at_position(
    world: &mut World,
    entity: Entity,
    force: Vec2,
    position: Vec2,
    mode: ForceMode2D,
) -> anyhow::Result<()> {
    let arm = position - world_center_of_mass(world, entity)?;
    apply_at(world, entity, force, arm.perp_dot(force), mode)
}

fn apply_at(
    world: &mut World,
    entity: Entity,
    force: Vec2,
    torque: f32,
    mode: ForceMode2D,
) -> anyhow::Result<()> {
    anyhow::ensure!(
        force.is_finite() && torque.is_finite(),
        "Invalid force or torque"
    );
    let body = *world.get::<&Rigidbody2D>(entity)?;
    validate_runtime_body(world, entity, body)?;
    if body.mass == 0. || body.body_type != BodyType2D::Dynamic
        || world
            .get::<&crate::network::RemoteAuthority2D>(entity)
            .is_ok()
    {
        return Ok(());
    }
    if torque == 0. || contacts::settings(world, entity).lock_rotation {
        return add_force(world, entity, force, mode);
    }
    let angular = world.get::<&AngularVelocity2D>(entity).map_or(0., |v| v.0);
    let next = match mode {
        ForceMode2D::Impulse => angular + torque / moment_of_inertia(world, entity)?,
        ForceMode2D::Force => world.get::<&PendingTorque2D>(entity).map_or(0., |v| v.0) + torque,
    };
    anyhow::ensure!(next.is_finite(), "Angular motion overflow");
    add_force(world, entity, force, mode)?;
    if mode == ForceMode2D::Impulse {
        world.insert_one(entity, AngularVelocity2D(next))?;
    } else {
        world.insert_one(entity, PendingTorque2D(next))?;
        if world.get::<&AngularVelocity2D>(entity).is_err() {
            world.insert_one(entity, AngularVelocity2D(0.))?;
        }
    }
    if let Ok(mut state) = world.get::<&mut BodySleep2D>(entity) {
        state.wake();
    }
    Ok(())
}

pub(super) fn integrate_torques(world: &mut World, dt: f32) {
    let entities: Vec<_> = world
        .query::<&PendingTorque2D>()
        .iter()
        .map(|(e, _)| e)
        .collect();
    for entity in entities {
        let Ok(torque) = world.remove_one::<PendingTorque2D>(entity) else {
            continue;
        };
        if contacts::settings(world, entity).lock_rotation
            || world
                .get::<&crate::network::RemoteAuthority2D>(entity)
                .is_ok()
            || !world
                .get::<&Rigidbody2D>(entity)
                .is_ok_and(|b| b.body_type == BodyType2D::Dynamic)
        {
            continue;
        }
        if let Ok(inertia) = moment_of_inertia(world, entity) {
            if let Ok(mut v) = world.get::<&mut AngularVelocity2D>(entity) {
                v.0 += torque.0 / inertia * dt;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn sleeping_body_resumes_gravity_after_impulse() -> anyhow::Result<()> {
        let mut w = World::new();
        let e = w.spawn((
            Transform::default(),
            Rigidbody2D::default(),
            Velocity(Vec2::Y),
        ));
        sleep_body(&mut w, e)?;
        step_bodies(&mut w, 0.2);
        assert_eq!(w.get::<&Velocity>(e)?.0, Vec2::ZERO);
        add_force(&mut w, e, Vec2::X, ForceMode2D::Impulse)?;
        step_bodies(&mut w, 0.2);
        assert!(w.get::<&Velocity>(e)?.0.y < 0.);
        Ok(())
    }
    #[test]
    fn lever_impulses_and_fixed_torques_share_disk_inertia() -> anyhow::Result<()> {
        let mut w = World::new();
        let e = w.spawn((
            Transform::default(),
            Rigidbody2D {
                mass: 2.,
                gravity_scale: 0.,
                ..Default::default()
            },
            Velocity(Vec2::ZERO),
            CircleCollider2D {
                radius: 2.,
                offset: Vec2::ZERO,
            },
            CollisionSettings2D {
                lock_rotation: false,
                ..Default::default()
            },
        ));
        assert_eq!(moment_of_inertia(&w, e)?, 4.);
        add_force_at_position(&mut w, e, 2. * Vec2::Y, 2. * Vec2::X, ForceMode2D::Impulse)?;
        assert_eq!(w.get::<&Velocity>(e)?.0, Vec2::Y);
        assert_eq!(w.get::<&AngularVelocity2D>(e)?.0, 1.);
        add_torque(&mut w, e, -8., ForceMode2D::Force)?;
        step_bodies(&mut w, 0.);
        step_bodies(&mut w, 0.5);
        step_bodies(&mut w, 0.5);
        assert_eq!(w.get::<&AngularVelocity2D>(e)?.0, 0.);
        w.get::<&mut CollisionSettings2D>(e)?.lock_rotation = true;
        add_force_at_position(&mut w, e, 2. * Vec2::Y, Vec2::X, ForceMode2D::Impulse)?;
        assert_eq!(w.get::<&Velocity>(e)?.0, 2. * Vec2::Y);
        assert_eq!(w.get::<&AngularVelocity2D>(e)?.0, 0.);
        Ok(())
    }
}
