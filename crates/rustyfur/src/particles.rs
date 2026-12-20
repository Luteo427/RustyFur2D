use crate::animation::{sample_curve, CurveKey2D};
use crate::components::Transform;
use glam::{Vec2, Vec3};
use hecs::World;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ParticleSystem2D {
    pub rate: f32,
    pub lifetime: f32,
    pub speed: f32,
    pub spread: f32,
    pub gravity: f32,
    pub limit: u16,
    pub collisions: bool,
    pub collision_mask: u32,
    pub restitution: f32,
}

impl Default for ParticleSystem2D {
    fn default() -> Self {
        Self {
            rate: 18.0,
            lifetime: 1.0,
            speed: 2.5,
            spread: 70.0,
            gravity: -2.0,
            limit: 128,
            collisions: false,
            collision_mask: u32::MAX,
            restitution: 0.5,
        }
    }
}

impl ParticleSystem2D {
    pub(crate) fn valid(self) -> bool {
        (0.0..=2000.0).contains(&self.rate)
            && (0.01..=120.0).contains(&self.lifetime)
            && (0.0..=1000.0).contains(&self.speed)
            && (0.0..=360.0).contains(&self.spread)
            && (-1000.0..=1000.0).contains(&self.gravity)
            && (1..=4096).contains(&self.limit)
            && (0.0..=1.0).contains(&self.restitution)
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ParticleRenderer2D {
    pub size: f32,
    pub color: [f32; 4],
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub size_over_lifetime: Vec<CurveKey2D>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub opacity_over_lifetime: Vec<CurveKey2D>,
}

impl Default for ParticleRenderer2D {
    fn default() -> Self {
        Self {
            size: 0.16,
            size_over_lifetime: Vec::new(),
            opacity_over_lifetime: Vec::new(),
            color: [1.0, 0.8, 0.34, 1.0],
        }
    }
}

impl ParticleRenderer2D {
    pub(crate) fn valid_curves(&self) -> bool {
        [&self.size_over_lifetime, &self.opacity_over_lifetime]
            .iter()
            .all(|keys| {
                keys.iter()
                    .all(|k| (0.0..=1.0).contains(&k.seconds) && k.valid_values())
                    && keys
                        .windows(2)
                        .all(|pair| pair[0].seconds <= pair[1].seconds)
            })
    }
    fn multiplier(keys: &[CurveKey2D], age: f32, fallback: f32) -> f32 {
        keys.first().map_or(fallback, |first| {
            sample_curve(keys, age.max(first.seconds)).unwrap_or(first.value)
        })
    }
    pub(crate) fn size_at(&self, age: f32) -> f32 {
        self.size * Self::multiplier(&self.size_over_lifetime, age, 1.0).max(0.0)
    }
    pub(crate) fn color_at(&self, age: f32) -> [f32; 4] {
        let mut color = self.color;
        color[3] *= Self::multiplier(&self.opacity_over_lifetime, age, 1.0 - age).clamp(0.0, 1.0);
        color
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ParticleForceField2D {
    pub radius: f32,
    pub strength: f32,
}

impl Default for ParticleForceField2D {
    fn default() -> Self {
        Self {
            radius: 3.0,
            strength: 4.0,
        }
    }
}

#[derive(Clone, Copy)]
pub(crate) struct Particle {
    pub position: Vec3,
    velocity: Vec2,
    pub age: f32,
}

pub struct ParticleState2D {
    pub(crate) particles: Vec<Particle>,
    emission: f32,
    seed: u32,
}

impl Default for ParticleState2D {
    fn default() -> Self {
        Self {
            particles: Vec::new(),
            emission: 0.0,
            seed: 432137,
        }
    }
}

pub fn update_particles(world: &mut World, dt: f32) {
    if !dt.is_finite() || dt <= 0.0 {
        return;
    }
    let fields: Vec<_> = world
        .query::<(&Transform, &ParticleForceField2D)>()
        .iter()
        .map(|(_, (transform, field))| (transform.position.truncate(), *field))
        .collect();
    let collision = world
        .query::<&ParticleSystem2D>()
        .iter()
        .any(|(_, system)| system.collisions)
        .then(|| crate::physics::PhysicsQuery2D::new(world));
    for (emitter, (transform, system, state, renderer)) in world.query_mut::<(
        &Transform,
        &ParticleSystem2D,
        &mut ParticleState2D,
        Option<&ParticleRenderer2D>,
    )>() {
        if !system.valid() {
            continue;
        }
        for particle in &mut state.particles {
            particle.age += dt;
            let mut acceleration = Vec2::Y * system.gravity;
            for (position, field) in &fields {
                let difference = particle.position.truncate() - *position;
                let distance = difference.length();
                if distance < field.radius && field.radius > 0.0 {
                    acceleration += difference.normalize_or_zero()
                        * field.strength
                        * (1.0 - distance / field.radius);
                }
            }
            particle.velocity += acceleration * dt;
            let delta = particle.velocity * dt;
            let radius = renderer.map_or(0.08, |renderer| {
                renderer.size_at(particle.age / system.lifetime) * 0.5
            });
            let hit = collision
                .as_ref()
                .filter(|_| system.collisions)
                .and_then(|query| {
                    query.circle_cast(
                        particle.position.truncate(),
                        radius,
                        delta,
                        delta.length(),
                        crate::physics::PhysicsFilter2D {
                            mask: system.collision_mask,
                            ignore: Some(emitter),
                            include_triggers: false,
                        },
                    )
                });
            if let Some(hit) = hit {
                let normal_speed = particle.velocity.dot(hit.normal).min(0.0);
                particle.velocity -= hit.normal * normal_speed * (1.0 + system.restitution);
                particle.position +=
                    (delta.normalize_or_zero() * hit.distance + hit.normal * 0.0001).extend(0.0);
            } else {
                particle.position += delta.extend(0.0);
            }
        }
        state
            .particles
            .retain(|particle| particle.age < system.lifetime);
        state.emission += system.rate * dt;
        let count = state.emission.floor() as usize;
        state.emission = state.emission.fract();
        let available = usize::from(system.limit).saturating_sub(state.particles.len());
        for _ in 0..count.min(available) {
            state.seed = state.seed.wrapping_mul(1664525).wrapping_add(1013904223);
            let random = (state.seed >> 8) as f32 / 16777216.0;
            let angle = (random - 0.5) * system.spread.to_radians();
            let heading = transform.rotation * Vec3::new(angle.sin(), angle.cos(), 0.0);
            state.particles.push(Particle {
                position: transform.position,
                velocity: heading.truncate() * system.speed,
                age: 0.0,
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn lifetime_curves_keep_old_emitters_and_sample_authored_keys() {
        let mut renderer: ParticleRenderer2D =
            ron::from_str("(size:2.0,color:(1.0,1.0,1.0,0.5))").unwrap();
        assert_eq!(renderer.size_at(0.5), 2.0);
        assert_eq!(renderer.color_at(0.5)[3], 0.25);
        renderer.size_over_lifetime = vec![
            CurveKey2D {
                seconds: 0.25,
                value: 2.0,
                ..Default::default()
            },
            CurveKey2D {
                seconds: 0.75,
                value: 0.0,
                ..Default::default()
            },
        ];
        assert!(renderer.valid_curves());
        assert_eq!(renderer.size_at(0.0), 4.0);
        assert_eq!(renderer.size_at(0.5), 2.0);
        assert_eq!(renderer.size_at(0.9), 0.0);
        renderer.opacity_over_lifetime = renderer.size_over_lifetime.clone();
        assert_eq!(renderer.color_at(0.5)[3], 0.5);
        renderer.size_over_lifetime.reverse();
        assert!(!renderer.valid_curves());
    }
}
