use super::*;
use crate::physics::{policy, BodyMassFrame2D};

/// Legacy MoveRotation advances a linear angle over the step. At the first
/// impact split the remaining travel into translation and spin about the COM.
pub(in crate::physics) fn sweep_rotation_target(
    world: &mut World,
    entity: Entity,
    start: Transform,
    target: &mut Transform,
    frame: BodyMassFrame2D,
    dt: f32,
    previous: &HashMap<Entity, Transform>,
    apply_velocity: bool,
) {
    let angle = (target.rotation * start.rotation.inverse())
        .to_euler(glam::EulerRot::XYZ)
        .2;
    if angle.abs() < 1e-6 || frame.inertia_per_mass <= 0. {
        return;
    }
    let initial = HashMap::from([(entity, start)]);
    let source = geometry_matching(world, Some(&initial), |e| e == entity);
    let Some(a) = source
        .first()
        .filter(|a| !a.trigger && a.settings.follow_rotation)
    else {
        return;
    };
    let pivot = frame.world_center(&start);
    let travel = frame.world_center(target) - pivot;
    let policy = policy::snapshot(world);
    let obstacles = geometry_matching(world, Some(previous), |e| e != entity);
    let source_mass = world.get::<&Rigidbody2D>(entity).map_or(1., |b| b.mass);
    let source_weight = if a.contact_body_type == BodyType2D::Dynamic {
        1.
    } else {
        0.
    };
    let mut bodies = HashMap::new();
    for b in &obstacles {
        if let Some(old) = previous.get(&b.entity) {
            let Ok(body) = world.get::<&Rigidbody2D>(b.entity) else {
                continue;
            };
            let Ok(end) = world.get::<&Transform>(b.entity) else {
                continue;
            };
            let Ok(frame) = crate::physics::forces::mass_frame(world, b.entity) else {
                continue;
            };
            let origin = frame.world_center(old);
            let weight = source_mass * body.inverse_mass();
            bodies.insert(
                b.entity,
                OtherMotion {
                    origin,
                    center: origin,
                    travel: frame.world_center(&end) - origin,
                    turn: 0.,
                    spin: (end.rotation * old.rotation.inverse())
                        .to_euler(glam::EulerRot::XYZ)
                        .2,
                    weight,
                    inv_i: if b.settings.lock_rotation || frame.inertia_per_mass <= 0. {
                        0.
                    } else {
                        weight / frame.inertia_per_mass
                    },
                    changed: false,
                    frame,
                },
            );
        }
    }
    let mut remaining = dt;
    let inv_i = frame.inertia_per_mass.recip();
    let mut center = pivot;
    let mut turn = 0.;
    let mut travel = travel;
    let mut angle = angle;
    // A sliding contact may meet the rotating face again in the remaining time.
    for _ in 0..9 {
        let mut limit = 1.;
        let mut impact = None;
        for b in &obstacles {
            if b.trigger
                || (source_weight == 0. && b.contact_body_type != BodyType2D::Dynamic)
                || !policy::allows(policy.as_deref(), entity, a.settings, b.entity, b.settings)
            {
                continue;
            }
            let motion = bodies.get(&b.entity);
            let relative = travel - motion.map_or(Vec2::ZERO, |m| m.travel);
            for piece in &a.pieces {
                let current = piece.repositioned(pivot, center, turn);
                for other in &b.pieces {
                    if !piece.simulation_allows(other) {
                        continue;
                    }
                    let obstacle = motion.map(|m| other.repositioned(m.origin, m.center, m.turn));
                    let dest = obstacle.as_ref().unwrap_or(other);
                    let Some((t, n)) = continuous_bodies::rotating::impact_with_mode(
                        &current, dest, center, relative, angle, limit, true,
                    ) else {
                        continue;
                    };
                    if t >= limit {
                        continue;
                    }
                    let hit_center = center + relative * t;
                    let moved = piece.repositioned(pivot, hit_center, turn + angle * t);
                    let depth = skin(piece) + skin(other) - moved.separation(dest).1;
                    let patch = ContactManifold2D::new(&moved, dest, n, depth, [Vec2::ZERO; 2]);
                    if !policy::should_solve(policy.as_deref(), entity, b.entity, patch) {
                        continue;
                    }
                    let arm = contact_arm(&patch, hit_center, angle);
                    if relative.dot(n) + arm.perp_dot(n) * angle <= 0. {
                        continue;
                    }
                    limit = t;
                    impact = Some((piece, other, b.settings, b.entity));
                }
            }
        }
        let Some((piece, other, surface, hit)) = impact else {
            break;
        };
        center += travel * limit;
        turn += angle * limit;
        remaining *= 1. - limit;
        for m in bodies.values_mut() {
            m.center += m.travel * limit;
            m.turn += m.spin * limit;
            m.travel *= 1. - limit;
            m.spin *= 1. - limit;
        }
        let mut fixed = OtherMotion::fixed();
        let body = bodies.get_mut(&hit).unwrap_or(&mut fixed);
        body.changed = true;
        let contact = |center: Vec2, turn: f32, body: &OtherMotion| {
            let shape = piece.repositioned(pivot, center, turn);
            let dest = other.repositioned(body.origin, body.center, body.turn);
            let (n, distance) = shape.separation_axis(&dest, true);
            let depth = skin(piece) + skin(other) - distance;
            let patch = ContactManifold2D::new(&shape, &dest, n, depth, [Vec2::ZERO; 2]);
            let r = contact_arm(&patch, center, angle) + n * (0.5 * (skin(piece) - skin(other)));
            (n, r, center + r - body.center, depth)
        };
        let inv_mass = source_weight + body.weight;
        if inv_mass == 0. {
            break;
        }
        for _ in 0..20 {
            let (n, r, q, depth) = contact(center, turn, body);
            let la = r.perp_dot(n);
            let lb = q.perp_dot(n);
            let impulse = (0.75 * (depth - 0.005)).clamp(0., 0.2)
                / (inv_mass + la * la * inv_i + lb * lb * body.inv_i);
            center -= n * impulse * source_weight;
            turn -= la * impulse * inv_i;
            body.center += n * impulse * body.weight;
            body.turn += lb * impulse * body.inv_i;
            // The moving plane and its witness point are both rounded to f32.
            let roundoff = if source_weight == 0. {
                4. * f32::EPSILON
            } else {
                0.
            };
            if depth <= 0.0075 + roundoff {
                break;
            }
        }
        let (n, r, q, _) = contact(center, turn, body);
        let mut delta = travel * (1. - limit);
        let mut spin = angle * (1. - limit);
        let friction = (surface.friction * a.settings.friction).max(0.).sqrt();
        let bounce = surface.restitution.max(a.settings.restitution);
        let bias = bounce
            * ((delta - body.travel).dot(n) + r.perp_dot(n) * spin - q.perp_dot(n) * body.spin);
        let mut normal = 0.;
        let mut tangent = 0.;
        for _ in 0..8 {
            for axis in [n.perp(), n] {
                let la = r.perp_dot(axis);
                let lb = q.perp_dot(axis);
                let v = (delta - body.travel).dot(axis) + la * spin - lb * body.spin;
                let mass = (inv_mass + la * la * inv_i + lb * lb * body.inv_i).recip();
                let impulse = if axis == n {
                    let step = ((v + bias) * mass).max(-normal);
                    normal += step;
                    step
                } else {
                    let bound = normal * friction;
                    let step = (tangent + v * mass).clamp(-bound, bound) - tangent;
                    tangent += step;
                    step
                };
                delta -= axis * impulse * source_weight;
                spin -= la * impulse * inv_i;
                body.travel += axis * impulse * body.weight;
                body.spin += lb * impulse * body.inv_i;
            }
        }
        // The legacy solver caps motion in each remaining TOI interval.
        let max_turn = std::f32::consts::TAU;
        body.spin = body.spin.clamp(-max_turn, max_turn);
        travel = delta;
        angle = spin;
    }
    if remaining > 0. && remaining < dt {
        if apply_velocity {
            if let Ok(mut v) = world.get::<&mut Velocity>(entity) {
                v.0 = travel / remaining;
            }
        }
        for (e, m) in bodies {
            if !m.changed || m.weight == 0. {
                continue;
            }
            if let Ok(mut t) = world.get::<&mut Transform>(e) {
                t.rotation =
                    (Quat::from_rotation_z(m.turn + m.spin) * previous[&e].rotation).normalize();
                let delta = m.center + m.travel - m.frame.world_center(&t);
                t.position += delta.extend(0.);
            }
            let _ = world.insert(
                e,
                (
                    Velocity(m.travel / remaining),
                    AngularVelocity2D(m.spin / remaining),
                ),
            );
            if let Ok(mut sleep) = world.get::<&mut super::super::BodySleep2D>(e) {
                sleep.wake();
            }
        }
    }
    center += travel;
    turn += angle;
    target.rotation = (Quat::from_rotation_z(turn) * start.rotation).normalize();
    target.position += (center - frame.world_center(target)).extend(0.);
}

fn skin(shape: &ConvexShape) -> f32 {
    if shape.core().0.len() > 1 {
        0.01
    } else {
        0.
    }
}

fn contact_arm(patch: &ContactManifold2D, center: Vec2, angle: f32) -> Vec2 {
    patch
        .points()
        .iter()
        .copied()
        .max_by(|p, q| {
            let speed = |v: Vec2| (v - center).perp_dot(patch.normal) * angle;
            speed(*p).total_cmp(&speed(*q))
        })
        .unwrap_or(center)
        - center
}

struct OtherMotion {
    origin: Vec2,
    center: Vec2,
    travel: Vec2,
    turn: f32,
    spin: f32,
    weight: f32,
    inv_i: f32,
    changed: bool,
    frame: BodyMassFrame2D,
}
impl OtherMotion {
    fn fixed() -> Self {
        Self {
            origin: Vec2::ZERO,
            center: Vec2::ZERO,
            travel: Vec2::ZERO,
            turn: 0.,
            spin: 0.,
            weight: 0.,
            inv_i: 0.,
            changed: false,
            frame: BodyMassFrame2D {
                local_center: Vec2::ZERO,
                inertia_per_mass: 0.,
            },
        }
    }
}
