use super::*;
use crate::physics::MaterialCombine2D;

/// Recover the individual fixture impulses behind a translational sweep.
/// Work in units of body mass, sharing one linear and angular velocity across
/// patches. Friction must see the accumulated normal load of the prior pass.
pub(super) fn distribute(
    world: &World,
    a: &Geometry,
    b: &Geometry,
    solved: &ContactManifold2D,
    pairs: &mut [TouchPair],
) -> bool {
    if pairs.len() < 2 {
        return false;
    }
    let (dynamic, sign) = match (a.contact_body_type, b.contact_body_type) {
        (BodyType2D::Dynamic, BodyType2D::Static) => (a, -1.),
        (BodyType2D::Static, BodyType2D::Dynamic) => (b, 1.),
        _ => return false,
    };
    if dynamic.entity != dynamic.contact_owner
        || a.settings.restitution != 0.
        || b.settings.restitution != 0.
        || world
            .get::<&AngularVelocity2D>(dynamic.entity)
            .is_ok_and(|w| w.0 != 0.)
    {
        return false;
    }
    let normal = solved.normal * sign;
    let tangent = -normal.perp();
    let incoming = solved.response[0].relative_velocity;
    let mut velocity = incoming * sign;
    if velocity.dot(normal) >= 0. || !solved.responses().iter().any(|r| r.normal > 0.) {
        return false;
    }
    let mut count = 0;
    for m in pairs.iter().filter_map(|p| p.manifold.as_ref()) {
        if m.normal.dot(solved.normal) < 0.99999
            || m.count != 2
            || m.points
                .iter()
                .any(|p| (*p - solved.points[0]).dot(normal).abs() > 1e-4)
        {
            return false;
        }
        count += 1;
    }
    if count < 2 {
        return false;
    }
    let Ok(body) = world.get::<&Rigidbody2D>(dynamic.entity) else {
        return false;
    };
    let Ok(frame) = crate::physics::forces::mass_frame(world, dynamic.entity) else {
        return false;
    };
    let Ok(transform) = world.get::<&Transform>(dynamic.entity) else {
        return false;
    };
    let center = frame.world_center(&transform);
    let ii = if dynamic.settings.lock_rotation || frame.inertia_per_mass <= 0. {
        0.
    } else {
        frame.inertia_per_mass.recip()
    };
    let mu = a
        .settings
        .friction_combine
        .unwrap_or(MaterialCombine2D::Mean)
        .combine(
            b.settings
                .friction_combine
                .unwrap_or(MaterialCombine2D::Mean),
            a.settings.friction,
            b.settings.friction,
        );
    let mut spin = 0.;
    for m in pairs.iter_mut().filter_map(|p| p.manifold.as_mut()) {
        if (m.points[1] - m.points[0]).dot(tangent) < 0. {
            m.points.swap(0, 1);
        }
        m.response = [ContactResponse2D {
            normal: 0.,
            tangent: 0.,
            relative_velocity: incoming,
        }; 2];
    }
    for _ in 0..8 {
        for m in pairs.iter_mut().rev().filter_map(|p| p.manifold.as_mut()) {
            let arms = m.points.map(|p| p - center);
            for (arm, response) in arms.iter().zip(&mut m.response) {
                let lever = arm.perp_dot(tangent);
                let limit = mu * response.normal;
                let delta = -(velocity.dot(tangent) + spin * lever) / (1. + ii * lever * lever);
                let next = (response.tangent + delta).clamp(-limit, limit);
                let step = next - response.tangent;
                velocity += tangent * step;
                spin += ii * step * lever;
                response.tangent = next;
            }
            let x = arms.map(|arm| arm.perp_dot(normal));
            let d = x.map(|v| 1. + ii * v * v);
            let cross = 1. + ii * x[0] * x[1];
            let rhs = [0, 1].map(|i| {
                -velocity.dot(normal) - spin * x[i]
                    + d[i] * m.response[i].normal
                    + cross * m.response[1 - i].normal
            });
            let next = normal_impulses(rhs, d, cross);
            for i in 0..2 {
                let step = next[i] - m.response[i].normal;
                velocity += normal * step;
                spin += ii * step * x[i];
                m.response[i].normal = next[i];
            }
        }
    }
    for m in pairs.iter_mut().filter_map(|p| p.manifold.as_mut()) {
        for r in &mut m.response {
            r.normal *= body.mass;
            r.tangent *= body.mass;
        }
    }
    true
}
