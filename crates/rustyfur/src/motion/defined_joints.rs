use super::*;
use crate::physics::world::joints::PhysicsJointDefinition2D as Definition;
use crate::physics::{
    AngularVelocity2D, CollisionSettings2D, moment_of_inertia, world_center_of_mass,
};

struct End {
    position: Vec2,
    angle: f32,
    velocity: Vec2,
    spin: f32,
    arm: Vec2,
    inv_mass: f32,
    inv_inertia: f32,
}
impl End {
    fn read(w: &World, e: Entity, anchor: crate::physics::geometry::PhysicsPose2D) -> Option<Self> {
        let transform = w.get::<&Transform>(e).ok()?;
        let body = w.get::<&Rigidbody2D>(e).ok()?;
        let position = transform
            .matrix()
            .transform_point3(anchor.position.extend(0.))
            .truncate();
        let axis = transform.rotation * Vec3::X;
        let angle = axis.y.atan2(axis.x) + anchor.radians;
        let arm = position - world_center_of_mass(w, e).ok()?;
        let spin = w.get::<&AngularVelocity2D>(e).map_or(0., |s| s.0);
        let velocity = w.get::<&Velocity>(e).ok()?.0 + arm.perp() * spin;
        let inv_mass = if w.get::<&crate::network::RemoteAuthority2D>(e).is_ok() {
            0.
        } else {
            body.inverse_mass()
        };
        let inv_inertia = if inv_mass == 0.
            || w.get::<&CollisionSettings2D>(e)
                .is_ok_and(|s| s.lock_rotation)
        {
            0.
        } else {
            moment_of_inertia(w, e)
                .ok()
                .filter(|v| *v > 0.)
                .map_or(0., f32::recip)
        };
        Some(Self {
            position,
            angle,
            velocity,
            spin,
            arm,
            inv_mass,
            inv_inertia,
        })
    }
}
/// Implicit spring update, expressed as the relative velocity removed this step.
fn bias(error: f32, speed: f32, hz: f32, damping: f32, dt: f32) -> f32 {
    if hz <= 0. {
        return speed + error * (0.2 / dt);
    }
    let x = std::f32::consts::TAU * hz * dt;
    let drag = x * (x + 2. * damping);
    (speed * drag + error * (x * x / dt)) / (1. + drag)
}
fn limit(value: f32, velocity: f32, lo: f32, hi: f32, dt: f32) -> f32 {
    let next = value + velocity * dt;
    (next - next.clamp(lo, hi)) / dt
}
fn capped(v: f32, max: f32) -> f32 {
    v.clamp(-max.abs(), max.abs())
}
pub(super) fn solve(
    w: &World,
    d: Definition,
    dt: f32,
    index: usize,
    slot: u64,
    impulses: &mut HashMap<Entity, Vec2>,
    angular: &mut HashMap<Entity, f32>,
) -> Option<JointReaction2D> {
    let s = d.settings();
    let (ea, eb) = d.entities()?;
    let a = End::read(w, ea, s.local_anchor_a)?;
    let mut b = End::read(w, eb, s.local_anchor_b)?;
    if matches!(d, Definition::Hinge(h) if h.enable_unpinned) {
        b.inv_inertia = 0.;
        b.inv_mass = 0.;
        b.spin = 0.;
        b.angle = 0.;
    }
    let delta = b.position - a.position;
    let velocity = b.velocity - a.velocity;
    let angle = crate::physics::geometry::PhysicsRotation2D::unwind(b.angle - a.angle);
    let spin = b.spin - a.spin;
    let x = Vec2::from_angle(a.angle);
    let y = x.perp();
    let inverse = a.inv_mass + b.inv_mass;
    if inverse == 0. {
        return None;
    }
    let axial = |axis: Vec2| {
        1. / (inverse
            + a.inv_inertia * a.arm.perp_dot(axis).powi(2)
            + b.inv_inertia * b.arm.perp_dot(axis).powi(2))
    };
    let angular_mass = if a.inv_inertia + b.inv_inertia > 0. {
        1. / (a.inv_inertia + b.inv_inertia)
    } else {
        0.
    };
    let tune = |error, speed| bias(error, speed, s.tuning_frequency, s.tuning_damping, dt);
    let pin = |axis: Vec2| tune(delta.dot(axis), velocity.dot(axis)) * axial(axis);
    let mut motor = 0.;
    let mut motor_j = 0.;
    let mut torque = 0.;
    let linear = match d {
        Definition::Ignore(_) => return None,
        Definition::Distance(v) => {
            let dir = delta.try_normalize().unwrap_or(x);
            let speed = velocity.dot(dir);
            let len = delta.length();
            let mass = axial(dir);
            let mut force = if v.enable_spring && v.spring_frequency<=0. {
                // A zero-frequency distance spring leaves the motor free.
                0.
            }else if v.enable_spring {
                (bias(
                    len - v.distance,
                    speed,
                    v.spring_frequency,
                    v.spring_damping,
                    dt,
                ) * mass)
                    .clamp(-v.spring_upper_force * dt, -v.spring_lower_force * dt)
            } else {
                tune(len - v.distance, speed) * mass
            };
            if v.enable_spring && v.enable_motor {
                motor = capped((speed - v.motor_speed) * mass, v.max_motor_force * dt);
                force += motor;
            }
            if v.enable_spring && v.enable_limit {
                force += limit(
                    len,
                    speed - force / mass,
                    v.min_distance_limit,
                    v.max_distance_limit,
                    dt,
                ) * mass;
            }
            dir * force
        }
        Definition::Fixed(v) => {
            let fix = |axis: Vec2| {
                if v.linear_frequency > 0. {
                    bias(
                        delta.dot(axis),
                        velocity.dot(axis),
                        v.linear_frequency,
                        v.linear_damping,
                        dt,
                    ) * axial(axis)
                } else {
                    pin(axis)
                }
            };
            torque = angular_mass
                * if v.angular_frequency > 0. {
                    bias(angle, spin, v.angular_frequency, v.angular_damping, dt)
                } else {
                    tune(angle, spin)
                };
            x * fix(x) + y * fix(y)
        }
        Definition::Hinge(v) => {
            if v.enable_motor {
                motor_j = capped(
                    (spin - v.motor_speed.to_radians()) * angular_mass,
                    v.max_motor_torque * dt,
                );
            }
            if v.enable_spring {
                torque = bias(
                    angle - v.spring_target_angle.to_radians(),
                    spin,
                    v.spring_frequency,
                    v.spring_damping,
                    dt,
                ) * angular_mass;
            }
            if v.enable_limit {
                torque += limit(
                    angle,
                    spin,
                    v.lower_angle_limit.to_radians(),
                    v.upper_angle_limit.to_radians(),
                    dt,
                ) * angular_mass;
            }
            if v.enable_unpinned {
                Vec2::ZERO
            } else {
                x * pin(x) + y * pin(y)
            }
        }
        Definition::Relative(v) => {
            let mut j =
                ((velocity - v.linear_velocity) / inverse).clamp_length_max(v.max_force.abs() * dt);
            torque = capped(
                (spin - v.angular_velocity.to_radians()) * angular_mass,
                v.max_torque * dt,
            );
            if v.spring_linear_frequency > 0. {
                let f = |axis: Vec2| {
                    bias(
                        delta.dot(axis),
                        velocity.dot(axis),
                        v.spring_linear_frequency,
                        v.spring_linear_damping,
                        dt,
                    ) * axial(axis)
                };
                j += (x * f(x) + y * f(y)).clamp_length_max(v.spring_max_force.abs() * dt);
            }
            if v.spring_angular_frequency > 0. {
                torque += capped(
                    bias(
                        angle,
                        spin,
                        v.spring_angular_frequency,
                        v.spring_angular_damping,
                        dt,
                    ) * angular_mass,
                    v.spring_max_torque * dt,
                );
            }
            j
        }
        Definition::Wheel(_) | Definition::Slider(_) => {
            let distance = delta.dot(x);
            let speed = velocity.dot(x);
            let mut force = 0.;
            if let Definition::Wheel(v) = d {
                if v.enable_spring {
                    force =
                        bias(distance, speed, v.spring_frequency, v.spring_damping, dt) * axial(x);
                }
                if v.enable_motor {
                    motor_j = capped(
                        (spin - v.motor_speed.to_radians()) * angular_mass,
                        v.max_motor_torque * dt,
                    );
                }
            }
            if let Definition::Slider(v) = d {
                torque = tune(angle, spin) * angular_mass;
                if v.enable_spring {
                    force = bias(
                        distance - v.spring_target_translation,
                        speed,
                        v.spring_frequency,
                        v.spring_damping,
                        dt,
                    ) * axial(x);
                }
                if v.enable_motor {
                    motor = capped((speed - v.motor_speed) * axial(x), v.max_motor_force * dt);
                    force += motor;
                }
            }
            if let Some([lo, hi]) = d.limits() {
                force += limit(distance, speed - force / axial(x), lo, hi, dt) * axial(x);
            }
            x * force + y * pin(y)
        }
    };
    torque += motor_j;
    if !linear.is_finite() || !torque.is_finite() {
        return None;
    }
    for (e, end, sign) in [(ea, a, 1.), (eb, b, -1.)] {
        if end.inv_mass > 0. {
            *impulses.entry(e).or_default() += linear * (sign * end.inv_mass);
        }
        let dw = (torque + end.arm.perp_dot(linear)) * end.inv_inertia * sign;
        if dw != 0. {
            *angular.entry(e).or_default() += dw;
        }
    }
    Some(JointReaction2D {
        rule_index: index,
        managed_slot: Some(slot),
        kind: d.kind(),
        linear_impulse: linear,
        motor_impulse: motor,
        angular_impulse: torque,
        angular_motor_impulse: motor_j,
        broke: false,
    })
}
