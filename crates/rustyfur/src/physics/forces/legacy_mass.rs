use super::*;
use contacts::ColliderKind2D as Kind;
use std::f32::consts::PI;

#[derive(Default)]
struct Moments {
    area: f32,
    first: Vec2,
    second: f32,
}
impl Moments {
    fn add(&mut self, area: f32, center: Vec2, intrinsic: f32) {
        self.area += area;
        self.first += center * area;
        self.second += intrinsic + area * center.length_squared();
    }
    fn polygon(&mut self, p: &PolygonCollider2D, scale: Vec2, offset: Vec2) {
        for path in p.paths() {
            let Some(&origin) = path.first() else {
                continue;
            };
            let mut twice = 0.;
            let mut first = Vec2::ZERO;
            let mut inertia = 0.;
            for pair in path.windows(2) {
                let a = (pair[0] - origin) * scale;
                let b = (pair[1] - origin) * scale;
                let cross = a.perp_dot(b);
                twice += cross;
                first += cross * (a + b);
                inertia += cross * (a.length_squared() + a.dot(b) + b.length_squared());
            }
            if twice != 0. {
                let center = first / (3. * twice);
                let area = 0.5 * twice.abs();
                self.add(
                    area,
                    center + (origin + offset) * scale,
                    (inertia.abs() / 12. - area * center.length_squared()).max(0.),
                );
            }
        }
    }
}
/// Legacy Rigidbody2D accumulates each non-trigger collider independently.
/// The low-level solver supplies an explicit frame and bypasses this calculation.
pub(in crate::physics) fn frame(world: &World, e: Entity) -> anyhow::Result<BodyMassFrame2D> {
    if let Ok(frame) = world.get::<&BodyMassFrame2D>(e) {
        return Ok(*frame);
    }
    let mass = world.get::<&Rigidbody2D>(e).map_or(1., |b| b.mass);
    let scale = world
        .get::<&Transform>(e)
        .map_or(Vec2::ONE, |t| t.scale.truncate());
    let settings = contacts::settings(world, e);
    let trigger = world.get::<&TriggerZone2D>(e).is_ok();
    let uses = |kind: Kind| {
        settings.disabled_colliders & (1 << kind as usize) == 0
            && !settings.collider_is_trigger(kind, trigger)
    };
    let mut m = Moments::default();
    if let Some(c) = world.get::<&Collider2D>(e).ok().filter(|_| uses(Kind::Box)) {
        let size = (c.half_extents * scale).abs() * 2.;
        let area = size.x * size.y;
        m.add(
            area,
            settings.offsets.box_offset * scale,
            area * size.length_squared() / 12.,
        );
    }
    if let Some(c) = world
        .get::<&CircleCollider2D>(e)
        .ok()
        .filter(|_| uses(Kind::Circle))
    {
        let r = c.radius * scale.abs().max_element();
        let area = PI * r * r;
        m.add(area, c.offset * scale, area * r * r * 0.5);
    }
    if let Some(c) = world
        .get::<&CapsuleCollider2D>(e)
        .ok()
        .filter(|_| uses(Kind::Capsule))
    {
        let (width, height) = match c.direction {
            CapsuleDirection2D::Horizontal => (scale.y.abs(), scale.x.abs()),
            CapsuleDirection2D::Vertical => (scale.x.abs(), scale.y.abs()),
        };
        let r = c.radius * width;
        let h = ((c.half_segment + c.radius) * height - r).max(0.00245);
        // Unity's legacy capsule uses a half-radius transverse term in the box integral.
        let caps = PI * r * r;
        let rect = 4. * r * h;
        m.add(
            caps + rect,
            c.offset * scale,
            caps * (0.5 * r * r + h * h) + rect * (0.25 * r * r + h * h) / 3.,
        );
    }
    if let Some(c) = world
        .get::<&PolygonCollider2D>(e)
        .ok()
        .filter(|_| uses(Kind::Polygon))
    {
        m.polygon(&c, scale, settings.offsets.polygon);
    }
    if let Some(c) = world
        .get::<&CompoundCollider2D>(e)
        .ok()
        .filter(|_| uses(Kind::Compound))
    {
        for p in &c.polygons {
            m.polygon(p, scale, settings.offsets.compound);
        }
        for f in c.fixtures.values().filter(|f| !f.is_trigger) {
            let a = f.geometry.mass_configuration(f.density)?;
            m.area += a.mass;
            m.first += a.center * a.mass;
            m.second += a.inertia_about_origin;
        }
    }
    if m.area <= 0. {
        return Ok(BodyMassFrame2D {
            local_center: Vec2::ZERO,
            inertia_per_mass: if mass > 0. { mass.recip() } else { 0. },
        });
    }
    let center = m.first / m.area;
    Ok(BodyMassFrame2D {
        local_center: center,
        inertia_per_mass: m.second / m.area - center.length_squared(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn legacy_torque_and_lever_against_unity() -> anyhow::Result<()> {
        let mut checked = 0;
        for row in include_str!("unity_levers.txt").lines() {
            let mut parts = row.split_whitespace();
            let name = parts.next().unwrap();
            let at = parts.next() == Some("True");
            let mode = if parts.next() == Some("Impulse") {
                ForceMode2D::Impulse
            } else {
                ForceMode2D::Force
            };
            let expected = parts.map(|v| v.parse::<f32>().unwrap()).collect::<Vec<_>>();
            let mut w = World::new();
            let mut t = Transform::default();
            if name == "scaled" {
                t.scale = glam::Vec3::new(2., 3., 1.);
            }
            let kind = match name {
                "kin" => BodyType2D::Kinematic,
                "static" => BodyType2D::Static,
                _ => BodyType2D::Dynamic,
            };
            let e = w.spawn((
                t,
                Rigidbody2D {
                    mass: 2.,
                    gravity_scale: 0.,
                    body_type: kind,
                    ..Default::default()
                },
                Velocity(Vec2::ZERO),
                AngularVelocity2D(0.),
                CollisionSettings2D {
                    lock_rotation: name == "fixed",
                    ..Default::default()
                },
            ));
            if matches!(name, "box" | "two" | "scaled") {
                w.insert_one(
                    e,
                    Collider2D {
                        half_extents: Vec2::new(1., 1.5),
                    },
                )?;
            }
            match name {
                "box" | "scaled" | "none" => {}
                "capsule" => w.insert_one(
                    e,
                    CapsuleCollider2D {
                        radius: 1.,
                        half_segment: 1.,
                        offset: Vec2::ZERO,
                        direction: CapsuleDirection2D::Vertical,
                    },
                )?,
                "poly" => w.insert_one(
                    e,
                    PolygonCollider2D {
                        points: vec![Vec2::ZERO, Vec2::X * 3., Vec2::Y * 2.],
                        ..Default::default()
                    },
                )?,
                "edge" => w.insert_one(
                    e,
                    EdgeCollider2D {
                        radius: 0.,
                        points: vec![Vec2::ZERO, Vec2::X],
                    },
                )?,
                _ => w.insert_one(
                    e,
                    CircleCollider2D {
                        radius: 1.,
                        offset: if matches!(name, "two" | "offset" | "center") {
                            2. * Vec2::X
                        } else {
                            Vec2::ZERO
                        },
                    },
                )?,
            }
            if name == "center" {
                w.insert_one(
                    e,
                    BodyMassFrame2D {
                        local_center: Vec2::X,
                        inertia_per_mass: 0.5,
                    },
                )?;
            }
            if name == "trigger" {
                w.insert_one(e, TriggerZone2D)?;
            }
            let center = world_center_of_mass(&w, e)?;
            let inertia = if matches!(name, "fixed" | "kin" | "static") {
                0.
            } else {
                moment_of_inertia(&w, e)?
            };
            if at {
                add_force_at_position(&mut w, e, 2. * Vec2::Y, 3. * Vec2::X, mode)?;
            } else {
                add_torque(&mut w, e, 2., mode)?;
            }
            let now = w.get::<&AngularVelocity2D>(e)?.0;
            if name != "disabled" {
                step_bodies(&mut w, 0.1);
            }
            let pos = w.get::<&Transform>(e)?.position;
            let actual = [
                center.x,
                center.y,
                inertia,
                now,
                w.get::<&AngularVelocity2D>(e)?.0,
                w.get::<&Velocity>(e)?.0.y,
                pos.x,
                pos.y,
            ];
            for (i, (a, b)) in actual.into_iter().zip(expected).enumerate() {
                assert!((a - b).abs() < 2e-5, "{row} field {i} got {a} expected {b}");
            }
            checked += 1;
        }
        assert_eq!(checked, 60);
        Ok(())
    }
}
