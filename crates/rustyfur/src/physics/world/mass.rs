use super::*;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct BodyMassConfiguration2D {
    pub mass: f32,
    pub center: Vec2,
    pub rotational_inertia: f32,
}

impl PhysicsWorld2D {
    pub fn body_mass_configuration(
        &self,
        body: PhysicsBodyHandle,
    ) -> Result<BodyMassConfiguration2D> {
        let entity = self.entity(body)?;
        let rb = self.world.get::<&Rigidbody2D>(entity)?;
        if rb.body_type != BodyType2D::Dynamic || rb.mass == 0. {
            return Ok(Default::default());
        }
        Ok(BodyMassConfiguration2D {
            mass: rb.mass,
            center: self
                .world
                .get::<&BodyMassFrame2D>(entity)
                .map_or(Vec2::ZERO, |f| f.local_center),
            rotational_inertia: match self.world.get::<&BodyMassFrame2D>(entity) {
                Ok(frame) => rb.mass * frame.inertia_per_mass,
                Err(_) => moment_of_inertia(&self.world, entity)?,
            },
        })
    }

    pub fn apply_mass_from_shapes(&mut self, body: PhysicsBodyHandle) -> Result<()> {
        let e = self.entity(body)?;
        let mut shapes = Vec::new();
        if self.world.get::<&Rigidbody2D>(e)?.body_type == BodyType2D::Dynamic {
            if let Ok(compound) = self.world.get::<&CompoundCollider2D>(e) {
                shapes.extend(
                    compound
                        .fixtures
                        .values()
                        .map(|f| (f.geometry.clone(), f.density)),
                );
            }
            if let Ok(c) = self.world.get::<&CircleCollider2D>(e) {
                shapes.push((geometry::PhysicsGeometry2D::circle(c.offset, c.radius)?, 1.));
            }
            if let Ok(c) = self.world.get::<&Collider2D>(e) {
                let h = c.half_extents;
                shapes.push((
                    geometry::PhysicsGeometry2D::polygon(vec![
                        -h,
                        Vec2::new(h.x, -h.y),
                        h,
                        Vec2::new(-h.x, h.y),
                    ])?,
                    1.,
                ));
            }
            if let Ok(c) = self.world.get::<&CapsuleCollider2D>(e) {
                let axis = match c.direction {
                    crate::components::CapsuleDirection2D::Vertical => Vec2::Y,
                    crate::components::CapsuleDirection2D::Horizontal => Vec2::X,
                } * c.half_segment;
                shapes.push((
                    geometry::PhysicsGeometry2D::capsule(
                        c.offset - axis,
                        c.offset + axis,
                        c.radius,
                    )?,
                    1.,
                ));
            }
            if let Ok(c) = self.world.get::<&PolygonCollider2D>(e) {
                for path in c.paths() {
                    shapes.extend(
                        geometry::PhysicsGeometry2D::polygons_from_contour(
                            path,
                            Default::default(),
                            Vec2::ONE,
                            0.,
                        )?
                        .into_iter()
                        .map(|g| (g, 1.)),
                    );
                }
            }
        }
        let mut total = 0_f64;
        let mut weighted = glam::DVec2::ZERO;
        let mut parts = Vec::with_capacity(shapes.len());
        for (shape, density) in shapes {
            if density == 0. {
                continue;
            }
            // Integrate near the local geometry instead of subtracting nearly equal origin moments.
            let origin = shape.vertices()[0];
            let local = shape.transformed(PhysicsPose2D::at(-origin));
            let part = local.mass_configuration(density)?;
            if part.mass == 0. {
                continue;
            }
            let center = origin.as_dvec2() + part.center.as_dvec2();
            let at_center = local
                .transformed(PhysicsPose2D::at(-part.center))
                .mass_configuration(density)?;
            total += f64::from(part.mass);
            weighted += center * f64::from(part.mass);
            parts.push((part.mass, center, at_center.inertia_about_origin));
        }
        let center = if total > 0. {
            weighted / total
        } else {
            glam::DVec2::ZERO
        };
        let inertia = parts
            .iter()
            .map(|(mass, c, i)| f64::from(*i) + f64::from(*mass) * c.distance_squared(center))
            .sum::<f64>();
        self.set_mass_frame(body, total as f32, center.as_vec2(), inertia as f32)
    }

    pub(super) fn refresh_defined_mass(&mut self, body: PhysicsBodyHandle) -> Result<()> {
        if self.world.get::<&BodyIntegration2D>(body.entity).is_ok() {
            self.apply_mass_from_shapes(body)?;
        }
        Ok(())
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn native_batch_order_mass_and_atomic_failure() -> Result<()> {
        use allocator_api2::alloc::Global;
        for update in [false, true] {
            let mut world = PhysicsWorld2D::new();
            let b = world.create_defined_body(PhysicsBodyDefinition2D {
                body: Rigidbody2D::default(),
                ..Default::default()
            })?;
            let defs = [
                (geometry::PhysicsGeometry2D::circle(Vec2::X, 0.5)?, 1.),
                (geometry::PhysicsGeometry2D::circle(Vec2::Y, 0.75)?, 1.),
                (geometry::PhysicsGeometry2D::circle(-Vec2::X, 1.)?, 1.),
            ];
            let stored = world.create_shapes_in(b, &defs, update, Global)?;
            for (&h, (g, _)) in stored.iter().zip(defs.iter()) {
                assert_eq!(world.shape_geometry(h)?, *g);
                assert_eq!(world.shape_starts_mass_update(h)?, update);
            }
            assert_eq!(stored.len(), 3);
            let initial = world.body_mass_configuration(b)?;
            assert!((initial.mass - if update { 5.6941366 } else { 0. }).abs() < 2e-6);
            world.apply_mass_from_shapes(b)?;
            let previous = world.body_mass_configuration(b)?;
            assert!(previous
                .center
                .abs_diff_eq(Vec2::new(-0.4137931, 0.3103448), 1e-6));
            assert!((previous.rotational_inertia - 6.3367157).abs() < 4e-6);
            let huge = (geometry::PhysicsGeometry2D::circle(Vec2::ZERO, 0.5)?, 3e38);
            assert!(world
                .create_shapes_in(b, &[huge.clone(), huge], true, Global)
                .is_err());
            assert_eq!(&world.shapes(b)?[..], &stored[..]);
            assert_eq!(world.body_mass_configuration(b)?, previous);
        }
        Ok(())
    }

    #[test]
    fn mass_changes_preserve_origin_velocity_until_an_explicit_deferred_update() -> Result<()> {
        for locked in [false, true] {
            let mut w = PhysicsWorld2D::new();
            let b = w.create_defined_body(PhysicsBodyDefinition2D {
                body: Rigidbody2D {
                    initial_velocity: Vec2::X * 2.,
                    ..Default::default()
                },
                angular_velocity: std::f32::consts::FRAC_PI_2,
                integration: BodyIntegration2D {
                    constraints: BodyConstraints2D {
                        rotation: locked,
                        ..Default::default()
                    },
                    ..Default::default()
                },
                ..Default::default()
            })?;
            let first =
                w.create_shape(b, geometry::PhysicsGeometry2D::circle(Vec2::X, 0.5)?, 1.)?;
            let check = |w: &PhysicsWorld2D, x: f32, mass: f32, inertia: f32| -> Result<()> {
                let frame = w.body_mass_configuration(b)?;
                assert!(frame.center.abs_diff_eq(Vec2::X * x, 1e-5));
                assert!(
                    (frame.mass - mass).abs() < 2e-6
                        && (frame.rotational_inertia - inertia).abs() < 2e-6
                );
                assert!(w
                    .velocity(b)?
                    .0
                    .abs_diff_eq(Vec2::new(2., std::f32::consts::FRAC_PI_2 * x), 2e-5));
                Ok(())
            };
            check(&w, 1., 0.785398, 0.098175)?;
            let second =
                w.create_shape(b, geometry::PhysicsGeometry2D::circle(-Vec2::X, 0.5)?, 1.)?;
            check(&w, 0., 1.570796, 1.767146)?;
            w.set_density_with_mass_update(first, 3., true)?;
            check(&w, 0.5, 3.141593, 2.748894)?;
            w.destroy_shape_with_mass_update(second, false)?;
            check(&w, 0.5, 3.141593, 2.748894)?;
            w.apply_mass_from_shapes(b)?;
            check(&w, 1., 2.356194, 0.294524)?;
            w.destroy_shape(first)?;
            check(&w, 0., 0., 0.)?;
        }
        Ok(())
    }

    #[test]
    fn rounded_triangle_mass_matches_asymmetric_native_hulls() -> Result<()> {
        let w = &mut PhysicsWorld2D::new();
        for (r, mass, center, inertia) in [
            (0.1, 1.36062098, Vec2::new(0.7227412, 0.3344073), 0.45088899),
            (0.4, 2.74741530, Vec2::new(0.6909645, 0.3376292), 1.68053436),
            (1., 6.89319849, Vec2::new(0.6274112, 0.3440728), 9.92545509),
        ] {
            let b = w.create_defined_body(PhysicsBodyDefinition2D {
                body: Rigidbody2D::default(),
                ..Default::default()
            })?;
            w.create_shape(
                b,
                geometry::PhysicsGeometry2D::new(
                    vec![Vec2::ZERO, Vec2::X * 2., Vec2::new(0.2, 1.)],
                    r,
                )?,
                1.,
            )?;
            let m = w.body_mass_configuration(b)?;
            assert!(
                (m.mass - mass).abs() < 3e-6
                    && m.center.abs_diff_eq(center, 2e-6)
                    && (m.rotational_inertia - inertia).abs() < 2e-5
            );
        }
        Ok(())
    }

    #[test]
    fn native_compound_mass_combines_shifted_capsules_discs_and_rounded_polygons() -> Result<()> {
        for (r, expected) in [
            (
                0.,
                [
                    (4., 0., 0., 1.666667),
                    (4.791890, 0.2478844, 0.4131407, 7.545700),
                    (7.405695, -0.1925505, 1.679106, 32.774994),
                ],
            ),
            (
                0.1,
                [
                    (5.277872, 0., 0., 2.761150),
                    (6.069762, 0.1956971, 0.3261620, 8.874368),
                    (8.683567, -0.1642148, 1.432009, 36.982521),
                ],
            ),
            (
                0.4,
                [
                    (10.068482, 0., 0., 9.286907),
                    (10.860373, 0.1093732, 0.1822889, 15.787493),
                    (13.474177, -0.1058299, 0.9228722, 49.922615),
                ],
            ),
        ] {
            let mut world = PhysicsWorld2D::new();
            let b = world.create_defined_body(PhysicsBodyDefinition2D {
                body: Rigidbody2D::default(),
                ..Default::default()
            })?;
            let square = geometry::PhysicsGeometry2D::new(
                vec![
                    Vec2::new(-1., -0.5),
                    Vec2::new(1., -0.5),
                    Vec2::new(1., 0.5),
                    Vec2::new(-1., 0.5),
                ],
                r,
            )?;
            let capsule =
                geometry::PhysicsGeometry2D::capsule(Vec2::new(1., 2.), Vec2::new(2., 3.), 0.3)?;
            let circle = geometry::PhysicsGeometry2D::circle(Vec2::new(-1., 4.), 0.8)?;
            let mut first = None;
            let check = |m: BodyMassConfiguration2D,
                         (mass, x, y, inertia): (f32, f32, f32, f32)| {
                assert!(
                    (m.mass - mass).abs() < 2e-5
                        && m.center.abs_diff_eq(Vec2::new(x, y), 2e-5)
                        && (m.rotational_inertia - inertia).abs() < 5e-5,
                    "{m:?} vs {mass} {x} {y} {inertia}"
                );
            };
            for ((g, d), result) in [(square, 2.), (capsule, 0.7), (circle, 1.3)]
                .into_iter()
                .zip(expected)
            {
                let s = world.create_shape(b, g, d)?;
                first.get_or_insert(s);
                check(world.body_mass_configuration(b)?, result);
            }
            world.set_density_with_mass_update(first.unwrap(), 0., true)?;
            check(
                world.body_mass_configuration(b)?,
                (3.405695, -0.4187016, 3.651221, 6.262699),
            );
        }
        Ok(())
    }

    #[test]
    fn native_mass_lifecycle_and_small_offset_circles() -> Result<()> {
        for kind in [
            BodyType2D::Dynamic,
            BodyType2D::Static,
            BodyType2D::Kinematic,
        ] {
            for automatic in [false, true] {
                for radius in [0.5, 0.05, 0.001] {
                    let mut w = PhysicsWorld2D::new();
                    let b = w.create_defined_body(PhysicsBodyDefinition2D {
                        body: Rigidbody2D {
                            body_type: kind,
                            ..Default::default()
                        },
                        ..Default::default()
                    })?;
                    assert_eq!(w.body_mass_configuration(b)?, Default::default());
                    let s = w.create_shape_with_mass_update(
                        b,
                        geometry::PhysicsGeometry2D::circle(Vec2::X, radius)?,
                        1.,
                        automatic,
                    )?;
                    let area = std::f32::consts::PI * radius * radius;
                    let check = |m: BodyMassConfiguration2D, density: f32| {
                        let expected = if kind == BodyType2D::Dynamic {
                            area * density
                        } else {
                            0.
                        };
                        assert!((m.mass - expected).abs() <= expected * 2e-6);
                        assert_eq!(m.center, if expected > 0. { Vec2::X } else { Vec2::ZERO });
                        let inertia = 0.5 * expected * radius * radius;
                        assert!((m.rotational_inertia - inertia).abs() <= inertia * 2e-6);
                    };
                    check(
                        w.body_mass_configuration(b)?,
                        if automatic { 1. } else { 0. },
                    );
                    w.set_density_with_mass_update(s, 1., true)?;
                    check(
                        w.body_mass_configuration(b)?,
                        if automatic { 1. } else { 0. },
                    );
                    w.set_density_with_mass_update(s, 2., true)?;
                    check(w.body_mass_configuration(b)?, 2.);
                    w.set_density_with_mass_update(s, 3., false)?;
                    check(w.body_mass_configuration(b)?, 2.);
                    w.apply_mass_from_shapes(b)?;
                    check(w.body_mass_configuration(b)?, 3.);
                    w.destroy_shape(s)?;
                    check(w.body_mass_configuration(b)?, 0.);
                }
            }
        }
        Ok(())
    }

    #[test]
    fn massless_body_keeps_velocity_and_ignores_gravity_and_impulses() -> Result<()> {
        let mut w = PhysicsWorld2D::new();
        w.set_gravity(-Vec2::Y * 10.)?;
        let b = w.create_defined_body(PhysicsBodyDefinition2D {
            body: Rigidbody2D {
                initial_velocity: Vec2::X * 2.,
                ..Default::default()
            },
            ..Default::default()
        })?;
        let s = w.create_shape(b, geometry::PhysicsGeometry2D::circle(Vec2::X, 0.5)?, 0.)?;
        add_force_at_position(
            &mut w.world,
            b.entity,
            Vec2::Y,
            Vec2::X,
            ForceMode2D::Impulse,
        )?;
        w.step(0.1);
        assert!(w.pose(b)?.position.abs_diff_eq(Vec2::X * 0.2, 1e-5));
        assert_eq!(w.velocity(b)?, (Vec2::X * 2., 0.));
        w.set_density_with_mass_update(s, 1., true)?;
        w.step(0.1);
        assert!(w.velocity(b)?.0.abs_diff_eq(Vec2::new(2., -1.), 1e-5));
        Ok(())
    }
}
