//! Contact constraints for two moving low-level bodies. Apply impulses in
//! opposite directions, using each body's own mass frame and frozen axes.
use super::*;
use crate::physics::world::{fixture_contacts::FixtureContact2D, BodyIntegration2D};

#[derive(Clone, Copy)]
struct Side {
    fixed: bool,
    entity: Entity,
    center: Vec2,
    origin: Vec2,
    angle: f32,
    inv: Vec2,
    spin_inv: f32,
}

impl Side {
    fn new(world: &World, previous: &HashMap<Entity, Transform>, entity: Entity) -> Option<Self> {
        if world.get::<&Rigidbody2D>(entity).ok()?.body_type == BodyType2D::Static {
            let origin = world.get::<&Transform>(entity).ok()?.position.truncate();
            return Some(Self {
                fixed: true,
                entity,
                center: origin,
                origin,
                angle: 0.,
                inv: Vec2::ZERO,
                spin_inv: 0.,
            });
        }
        let t = previous.get(&entity)?;
        let integration = world.get::<&BodyIntegration2D>(entity).ok()?;
        let mass = inverse_mass(world, entity);
        if mass <= 0.
            || world
                .get::<&crate::physics::BodySleep2D>(entity)
                .is_ok_and(|s| s.is_sleeping())
        {
            return None;
        }
        Some(Self {
            fixed: false,
            entity,
            center: world
                .get::<&crate::physics::BodyMassFrame2D>(entity)
                .map_or(t.position.truncate(), |f| f.world_center(t)),
            origin: t.position.truncate(),
            angle: t.rotation.to_euler(glam::EulerRot::XYZ).2,
            inv: integration.constraints.free_axes() * mass,
            spin_inv: if integration.constraints.rotation {
                0.
            } else {
                crate::physics::moment_of_inertia(world, entity)
                    .ok()
                    .filter(|v| *v > 0.)
                    .map_or(0., f32::recip)
            },
        })
    }
    fn motion(self, world: &World) -> (Vec2, f32) {
        if self.fixed {
            return (Vec2::ZERO, 0.);
        }
        (
            world
                .get::<&Velocity>(self.entity)
                .map_or(Vec2::ZERO, |v| v.0),
            world
                .get::<&AngularVelocity2D>(self.entity)
                .map_or(0., |w| w.0),
        )
    }
    fn write(self, world: &World, (v, w): (Vec2, f32), dt: f32) {
        if self.fixed {
            return;
        }
        if let Ok(mut linear) = world.get::<&mut Velocity>(self.entity) {
            if dt > 0. {
                if let Ok(mut pose) = world.get::<&mut Transform>(self.entity) {
                    pose.position += ((v - linear.0) * dt).extend(0.);
                }
            }
            linear.0 = v;
        }
        if let Ok(mut spin) = world.get::<&mut AngularVelocity2D>(self.entity) {
            spin.0 = w;
        }
    }
    fn delta(self, world: &World, arm: Vec2, rolling: bool) -> Vec2 {
        if self.fixed {
            return Vec2::ZERO;
        }
        let center =
            crate::physics::world_center_of_mass(world, self.entity).unwrap_or(self.center);
        let angle = world
            .get::<&Transform>(self.entity)
            .map_or(self.angle, |t| t.rotation.to_euler(glam::EulerRot::XYZ).2);
        // Rolling resistance on an isolated disk acts at its moving support.
        // Other shapes sweep their witness about the center of mass.
        if angle == self.angle
            || rolling
                && world
                    .get::<&crate::object_components::CompoundCollider2D>(self.entity)
                    .is_ok_and(|compound| {
                        compound.fixtures.len() == 1
                            && compound
                                .fixtures
                                .values()
                                .next()
                                .is_some_and(|fixture| fixture.geometry.vertices().len() == 1)
                    })
        {
            return center - self.center;
        }
        center - self.center + (Vec2::from_angle(angle - self.angle).rotate(arm) - arm)
    }
}

pub(super) struct Pair {
    index: usize,
    sides: [Side; 2],
    arms: [[Vec2; 2]; 2],
    gap: [f32; 2],
    impulses: [f32; 2],
    friction: [f32; 2],
    current_gap: [f32; 2],
    dt: f32,
}
type Motion = [(Vec2, f32); 2];

impl Pair {
    fn effective(&self, i: usize, n: Vec2) -> f32 {
        let [a, b] = self.sides;
        (n * n).dot(a.inv + b.inv)
            + a.spin_inv * self.arms[i][0].perp_dot(n).powi(2)
            + b.spin_inv * self.arms[i][1].perp_dot(n).powi(2)
    }
    fn relative(&self, i: usize, v: Motion) -> Vec2 {
        let [a, b] = self.arms[i];
        v[1].0 + b.perp() * v[1].1 - v[0].0 - a.perp() * v[0].1
    }
    fn apply(&self, i: usize, v: &mut Motion, j: Vec2) {
        for (k, impulse) in [-j, j].into_iter().enumerate() {
            v[k].0 += self.sides[k].inv * impulse;
            v[k].1 += self.sides[k].spin_inv * self.arms[i][k].perp_dot(impulse);
        }
    }
}
pub(super) fn prepare(
    world: &World,
    previous: &HashMap<Entity, Transform>,
    contacts: &mut [FixtureContact2D],
    dt: f32,
    continuous: bool,
    options: &crate::physics::world::definition::WorldOptions2D,
    list: &mut Vec<Pair>,
) {
    if !continuous || contacts.is_empty() {
        return;
    }
    // The fixture array is stable throughout a single world step. Keep
    // the original arms and use each relaxed impulse as the next guess.
    if list.is_empty() {
        let policy = crate::physics::policy::snapshot(world);
        for (index, c) in contacts.iter_mut().enumerate() {
            let patch = &mut c.manifold;
            let a = c.first.body().entity;
            let b = c.second.body().entity;
            if patch.count == 0
                || !crate::physics::policy::should_solve(policy.as_deref(), a, b, *patch)
            {
                continue;
            }
            let (Some(left), Some(right)) =
                (Side::new(world, previous, a), Side::new(world, previous, b))
            else {
                continue;
            };
            let sides = [left, right];
            if left.fixed && right.fixed {
                continue;
            }
            let mut pair = Pair {
                index,
                sides,
                arms: [[Vec2::ZERO; 2]; 2],
                gap: [0.; 2],
                impulses: [0.; 2],
                friction: [0.; 2],
                current_gap: [0.; 2],
                dt,
            };
            for (i, p) in c.details.active_points().iter().enumerate() {
                let pa = left.origin + p.anchor_a;
                let pb = right.origin + p.anchor_b;
                pair.arms[i] = [pa - left.center, pb - right.center];
                pair.gap[i] = p.separation;
                pair.impulses[i] = p.normal_impulse;
                pair.friction[i] = p.tangent_impulse;
                pair.current_gap[i] = pair.gap[i];
            }
            list.push(pair);
        }
    }
    {
        // Warm start every contact before solving any of them, so adjacent
        // fixtures on the same body see the same combined velocity.
        for pair in list.iter() {
            if pair.impulses == [0.; 2] && pair.friction == [0.; 2] {
                continue;
            }
            let patch = &contacts[pair.index].manifold;
            let mut v = pair.sides.map(|s| s.motion(world));
            for i in 0..patch.count {
                pair.apply(
                    i,
                    &mut v,
                    patch.normal * pair.impulses[i] - patch.normal.perp() * pair.friction[i],
                );
            }
            for (s, m) in pair.sides.into_iter().zip(v) {
                s.write(world, m, dt);
            }
        }
    }
    for pair in list.iter_mut() {
        let patch = &mut contacts[pair.index].manifold;
        let sides = pair.sides;
        let [left, right] = sides;
        let n = patch.normal;
        let start = sides.map(|s| s.motion(world));
        let mut v = start;
        let frequency = (options.contact_frequency * dt).min(0.125)
            * if left.fixed || right.fixed { 2. } else { 1. };
        let omega = std::f32::consts::TAU * frequency;
        let softness = (1. + omega * (2. * options.contact_damping + omega)).recip();
        let bias = softness * omega * omega / dt;

        for i in 0..patch.count {
            patch.response[i].relative_velocity = pair.relative(i, start);
            let k = pair.effective(i, n);
            if k <= 0. {
                continue;
            }
            let approach = pair.relative(i, v).dot(n);
            let gap = pair.current_gap[i];
            let push = if gap > 0. {
                -gap / dt - approach
            } else {
                (-gap * bias).min(options.contact_speed)
                    - (1. - softness) * approach
                    - softness * pair.impulses[i] * k
            };
            let j = (push / k).max(-pair.impulses[i]);
            pair.impulses[i] += j;
            pair.apply(i, &mut v, n * j);
        }
        for (s, m) in sides.into_iter().zip(v) {
            s.write(world, m, dt);
        }
    }
}

pub(super) fn relax(
    world: &World,
    contacts: &mut [FixtureContact2D],
    constraints: &mut [Pair],
    bounce_threshold: f32,
) -> BTreeSet<(Entity, Entity)> {
    let mut handled = BTreeSet::new();
    for pair in constraints {
        let c = &mut contacts[pair.index];
        let patch = &mut c.manifold;
        let [a, b] = pair.sides;
        let mut v = pair.sides.map(|s| s.motion(world));
        let n = patch.normal;
        let tangent = -n.perp();
        let material = patch.surface;
        for i in 0..patch.count {
            let k = pair.effective(i, n);
            if k <= 0. {
                continue;
            }
            let [ra, rb] = pair.arms[i];
            let rolling = material.is_some_and(|s| s.rolling > 0.);
            let gap =
                pair.gap[i] + n.dot(b.delta(world, rb, rolling) - a.delta(world, ra, rolling));
            pair.current_gap[i] = gap;
            let old = pair.impulses[i];
            let vn = pair.relative(i, v).dot(n);
            let j = (old - (vn + gap.max(0.) / pair.dt) / k).max(0.);
            pair.apply(i, &mut v, n * (j - old));
            pair.impulses[i] = j;
            patch.response[i].normal = j;
        }
        for i in 0..patch.count {
            let k = pair.effective(i, tangent);
            if k <= 0. {
                continue;
            }
            let cap = material.map_or(0., |s| s.friction) * patch.response[i].normal;
            let vt = pair.relative(i, v).dot(tangent);
            let jt = (pair.friction[i] + (material.map_or(0., |s| s.tangent_speed) - vt) / k)
                .clamp(-cap, cap);
            pair.apply(i, &mut v, tangent * (jt - pair.friction[i]));
            pair.friction[i] = jt;
            patch.response[i].tangent = jt;
        }
        if let Some(surface) = material {
            if surface.rolling > 0. && a.spin_inv + b.spin_inv > 0. {
                let cap = surface.rolling * patch.responses().iter().map(|r| r.normal).sum::<f32>();
                let roll = ((v[0].1 - v[1].1) / (a.spin_inv + b.spin_inv)).clamp(-cap, cap);
                v[0].1 -= roll * a.spin_inv;
                v[1].1 += roll * b.spin_inv;
                c.details.rolling_impulse = roll;
            }
            if surface.bounce > 0. {
                for i in 0..patch.count {
                    let before = patch.response[i].relative_velocity.dot(n);
                    if before >= -bounce_threshold || patch.response[i].normal <= 0. {
                        continue;
                    }
                    let k = pair.effective(i, n);
                    if k <= 0. {
                        continue;
                    }
                    let j = ((-surface.bounce * before - pair.relative(i, v).dot(n)) / k).max(0.);
                    pair.apply(i, &mut v, n * j);
                    patch.response[i].normal += j;
                }
            }
        }
        for (s, m) in pair.sides.into_iter().zip(v) {
            s.write(world, m, 0.);
        }
        handled.insert((a.entity, b.entity));
    }
    handled
}
#[cfg(test)]
mod tests {
    use crate::components::{BodyType2D, Rigidbody2D};
    use crate::physics::{
        geometry::{PhysicsGeometry2D, PhysicsPose2D},
        world::{PhysicsBodyDefinition2D, PhysicsWorld2D},
    };
    use glam::Vec2;

    #[test]
    fn static_penetration_matches_unity_across_step_lengths() -> anyhow::Result<()> {
        // dt, initial depth, incoming velocity, final position, final velocity.
        let data = include_str!("../world/testdata/unity_static_penetration.txt");
        assert_eq!(data.lines().count(), 72);
        for row in data.lines() {
            let f: Vec<f32> = row.split_whitespace().map(|s| s.parse().unwrap()).collect();
            let mut world = PhysicsWorld2D::new();
            world.set_gravity(Vec2::ZERO)?;
            let moving = world.create_defined_body(PhysicsBodyDefinition2D {
                body: Rigidbody2D {
                    body_type: BodyType2D::Dynamic,
                    ..Default::default()
                },
                ..Default::default()
            })?;
            let fixed = world.create_default_body()?;
            world.set_pose(fixed, PhysicsPose2D::at(Vec2::X * (1. - f[1])))?;
            for body in [moving, fixed] {
                world.create_default_shape(body, PhysicsGeometry2D::circle(Vec2::ZERO, 0.5)?)?;
            }
            world.set_velocity(moving, Vec2::X * f[2], 0.)?;
            world.step(f[0]);
            let pose = world.pose(moving)?;
            let (v, spin) = world.velocity(moving)?;
            assert!(
                pose.position.abs_diff_eq(Vec2::X * f[3], 1e-6),
                "{row} {pose:?}"
            );
            assert!(
                v.abs_diff_eq(Vec2::X * f[4], 1e-5) && spin.abs() < 1e-6,
                "{row} {v:?} {spin}"
            );
        }
        Ok(())
    }
}
