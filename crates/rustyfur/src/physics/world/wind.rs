use super::*;

pub(super) fn core_center(points: &[Vec2]) -> Vec2 {
    match points {
        [center] => *center,
        [a, b] => a.lerp(*b, 0.5),
        polygon => {
            let origin = polygon[0].as_dvec2();
            let mut area = 0.;
            let mut weighted = glam::DVec2::ZERO;
            for edge in polygon[1..].windows(2) {
                let a = edge[0].as_dvec2() - origin;
                let b = edge[1].as_dvec2() - origin;
                let weight = a.perp_dot(b);
                weighted += (a + b) * weight;
                area += weight;
            }
            (origin + weighted / (3. * area)).as_vec2()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use geometry::PhysicsGeometry2D as Geo;

    #[test]
    fn wind_on_rotating_compound_fixtures_matches_native_loads() -> Result<()> {
        let fixtures = [
            (
                Geo::circle(Vec2::new(1., 2.), 0.5)?,
                Vec2::new(24.301508, 7.889145),
                -52.749004,
            ),
            (
                Geo::capsule(Vec2::new(-1., 2.), Vec2::new(2., 3.), 0.25)?,
                Vec2::new(53.15089, -13.151086),
                -129.9662,
            ),
            (
                Geo::new(vec![Vec2::ZERO, Vec2::new(2., 1.), Vec2::new(1., 3.)], 0.35)?,
                Vec2::new(49.354324, 12.371623),
                -44.61656,
            ),
        ];
        for (geometry, expected_force, expected_torque) in fixtures {
            let mut world = PhysicsWorld2D::new();
            let body = world.create_defined_body(PhysicsBodyDefinition2D {
                body: Rigidbody2D::default(),
                pose: PhysicsPose2D {
                    position: Vec2::new(23., 17.),
                    radians: 30_f32.to_radians(),
                },
                ..Default::default()
            })?;
            world.create_default_shape(body, Geo::circle(Vec2::new(-2., 0.), 1.)?)?;
            let fixture = world.create_default_shape(body, geometry)?;
            world.set_velocity(body, Vec2::new(1., -2.), std::f32::consts::FRAC_PI_2)?;
            for count in [1., 2.] {
                world.apply_wind(fixture, Vec2::new(4., 2.), 0.7, 0.9, true)?;
                let (force, torque) = world.body_total_force_and_torque(body)?;
                assert!(
                    force.abs_diff_eq(count * expected_force, 0.0004),
                    "{force} vs {expected_force}"
                );
                assert!(
                    (torque - count * expected_torque).abs() < 0.0006,
                    "{torque} vs {expected_torque}"
                );
            }
        }
        Ok(())
    }

    #[test]
    fn wind_units_clamping_waking_and_massless_circle_match_unity() -> Result<()> {
        let mut world = PhysicsWorld2D::new();
        let body = world.create_defined_body(PhysicsBodyDefinition2D {
            body: Rigidbody2D::default(),
            ..Default::default()
        })?;
        let circle = world.create_shape(body, Geo::circle(Vec2::ZERO, 0.5)?, 0.)?;
        let segment = world.create_shape(body, Geo::segment(Vec2::ZERO, Vec2::X)?, 1.)?;
        world.set_body_awake(body, false)?;
        world.apply_wind(segment, Vec2::X, 1., 1., true)?;
        assert!(!world.body_awake(body)?);
        world.apply_wind(circle, Vec2::X, 1., 1., false)?;
        assert!(!world.body_awake(body)?);
        world.apply_wind(circle, Vec2::X, 1., 1., true)?;
        assert!(world.body_awake(body)?);
        assert_eq!(world.body_total_force_and_torque(body)?, (Vec2::ZERO, 0.));
        for (scale, speed, expected) in [
            (0.5, 2., 19.6),
            (1., 2., 2.45),
            (2., 2., 0.30625),
            (4., 2., 0.03828125),
            (1., 200_000., 6.125e9),
        ] {
            world.set_length_units_per_meter(scale)?;
            world.clear_forces(body)?;
            world.apply_wind(circle, Vec2::X * speed, 1., 1., true)?;
            let (force, torque) = world.body_total_force_and_torque(body)?;
            assert!((force.x - expected).abs() <= expected * 2e-7);
            assert_eq!((force.y, torque), (0., 0.));
        }
        world.step(0.01);
        assert_eq!(world.velocity(body)?, (Vec2::ZERO, 0.));
        assert_eq!(world.body_total_force_and_torque(body)?, (Vec2::ZERO, 0.));
        Ok(())
    }
}

impl PhysicsWorld2D {
    pub fn set_length_units_per_meter(&mut self, units: f32) -> Result<()> {
        ensure!(
            units.is_finite() && units > 0.,
            "Invalid physics length scale"
        );
        self.length_units_per_meter = units;
        Ok(())
    }

    pub fn body_total_force_and_torque(&self, body: PhysicsBodyHandle) -> Result<(Vec2, f32)> {
        Ok(forces::pending_load(&self.world, self.entity(body)?))
    }

    pub fn apply_wind(
        &mut self,
        shape: PhysicsShapeHandle,
        wind: Vec2,
        drag: f32,
        lift: f32,
        wake: bool,
    ) -> Result<()> {
        ensure!(
            wind.is_finite() && drag.is_finite() && lift.is_finite(),
            "Invalid wind parameters"
        );
        let body = shape.body;
        let fixture = self.fixture(shape)?;
        let points = fixture.geometry.vertices();
        let radius = fixture.geometry.radius();
        if (points.len() == 2 && radius == 0.)
            || !self.body_enabled(body)?
            || self.world.get::<&Rigidbody2D>(body.entity)?.body_type != BodyType2D::Dynamic
            || self
                .world
                .entity(body.entity)?
                .has::<crate::network::RemoteAuthority2D>()
        {
            return Ok(());
        }
        if !self.body_awake(body)? {
            if wake {
                self.set_body_awake(body, true)?;
            }
            return Ok(());
        }
        let pose = self.pose(body)?;
        let center = self
            .world
            .get::<&BodyMassFrame2D>(body.entity)
            .map_or(Vec2::ZERO, |f| f.local_center);
        let centroid = core_center(points);
        let (linear, angular) = self.velocity(body)?;
        let velocity = linear + angular * pose.vector(centroid - center).perp();
        let air = wind.clamp(Vec2::splat(-100_000.), Vec2::splat(100_000.)) - drag * velocity;
        let Some(direction) = air.try_normalize() else {
            return Ok(());
        };
        let axis = pose.inverse().vector(direction);
        let pressure = 0.5 * 1.225 * air.length_squared() / self.length_units_per_meter.powi(3);
        let mut force = Vec2::ZERO;
        let mut torque = 0.;
        let mut surface = |point: Vec2, width: f32, normal: Vec2| {
            let local_force =
                pressure * width * (axis + axis.perp() * (lift * normal.perp_dot(axis)));
            force += local_force;
            torque += (point - center).perp_dot(local_force);
        };
        match points {
            [point] => surface(*point, 2. * radius, Vec2::ZERO),
            [a, b] => {
                let span = *b - *a;
                let mut normal = span.normalize().perp();
                if normal.dot(axis) > 0. {
                    normal = -normal;
                }
                surface(
                    centroid + normal * radius,
                    2. * radius + span.perp_dot(axis).abs(),
                    normal,
                );
            }
            polygon => {
                for (&a, &b) in polygon.iter().zip(polygon.iter().cycle().skip(1)) {
                    let edge = b - a;
                    let width = edge.perp_dot(axis);
                    if width > 0. {
                        surface(a.lerp(b, 0.5), width, -edge.normalize().perp());
                    }
                }
            }
        }
        forces::accumulate_load(&mut self.world, body.entity, pose.vector(force), torque)
    }
}
