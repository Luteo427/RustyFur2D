use super::*;

impl PhysicsBodyHandle {
    /// Use the owning world's project defaults.
    pub fn create(world: &mut PhysicsWorld2D) -> Result<Self> {
        world.create_default_body()
    }
    pub fn create_with_definition(
        world: &mut PhysicsWorld2D,
        definition: PhysicsBodyDefinition2D,
    ) -> Result<Self> {
        world.create_defined_body(definition)
    }
    pub fn create_batch_in<A: Allocator>(
        world: &mut PhysicsWorld2D,
        definitions: &[PhysicsBodyDefinition2D],
        allocator: A,
    ) -> Result<AllocVec<Self, A>> {
        world.create_defined_bodies_in(definitions, allocator)
    }
    pub fn create_repeated_in<A: Allocator>(
        world: &mut PhysicsWorld2D,
        definition: PhysicsBodyDefinition2D,
        count: i32,
        allocator: A,
    ) -> Result<AllocVec<Self, A>> {
        world.create_repeated_bodies_in(definition, count, allocator)
    }
}
impl PhysicsWorld2D {
    pub fn body_integration(&self, h: PhysicsBodyHandle) -> Result<BodyIntegration2D> {
        Ok(self
            .world
            .get::<&BodyIntegration2D>(self.entity(h)?)
            .map(|d| *d)
            .unwrap_or_default())
    }
    pub fn body_sleeping_allowed(&self, h: PhysicsBodyHandle) -> Result<bool> {
        Ok(!self
            .world
            .get::<&BodySleep2D>(self.entity(h)?)?
            .auto_sleep_disabled)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use allocator_api2::alloc::Global;
    #[test]
    fn eight_creation_paths_match_194_native_bodies() -> Result<()> {
        let mut w = PhysicsWorld2D::new();
        let mut rows = vec![
            ('A', PhysicsBodyHandle::create(&mut w)?),
            ('B', w.create_default_body()?),
        ];
        let mut defs = Vec::new();
        for body_type in [
            BodyType2D::Dynamic,
            BodyType2D::Kinematic,
            BodyType2D::Static,
        ] {
            for sleeping_allowed in [true, false] {
                for enabled in [false, true] {
                    for awake in [true, false] {
                        let d = PhysicsBodyDefinition2D {
                            body: Rigidbody2D {
                                body_type,
                                initial_velocity: Vec2::new(3., 5.),
                                ..Default::default()
                            },
                            pose: PhysicsPose2D::at(Vec2::new(defs.len() as f32, 4.)),
                            angular_velocity: 25_f32.to_radians(),
                            enabled,
                            awake,
                            sleeping_allowed,
                            integration: BodyIntegration2D {
                                constraints: BodyConstraints2D {
                                    position_x: true,
                                    rotation: true,
                                    ..Default::default()
                                },
                                ..Default::default()
                            },
                            ..Default::default()
                        };
                        defs.push(d);
                        rows.push(('C', PhysicsBodyHandle::create_with_definition(&mut w, d)?));
                        rows.push(('D', w.create_defined_body(d)?));
                        for h in PhysicsBodyHandle::create_repeated_in(&mut w, d, 2, Global)? {
                            rows.push(('E', h));
                        }
                        for h in w.create_repeated_bodies_in(d, 2, Global)? {
                            rows.push(('F', h));
                        }
                    }
                }
            }
        }
        for h in PhysicsBodyHandle::create_batch_in(&mut w, &defs, Global)? {
            rows.push(('G', h));
        }
        for h in w.create_defined_bodies_in(&defs, Global)? {
            rows.push(('H', h));
        }
        let reference = include_str!("factory_6000_5_11f1.txt").lines();
        assert_eq!(rows.len(), reference.clone().count());
        assert_eq!(
            rows.iter()
                .map(|(_, h)| *h)
                .collect::<std::collections::HashSet<_>>()
                .len(),
            194
        );
        for ((label, h), expected) in rows.into_iter().zip(reference) {
            let kind = w.world.get::<&Rigidbody2D>(h.entity)?.body_type;
            let p = w.pose(h)?.position;
            let (v, omega) = w.velocity(h)?;
            let flag = |x: bool| if x { "True" } else { "False" };
            let c = w.body_integration(h)?.constraints;
            let constraints = match (c.position_x, c.position_y, c.rotation) {
                (false, false, false) => "None",
                (true, false, true) => "PositionX, Rotation",
                _ => panic!("Unexpected constraints"),
            };
            let line = format!(
                "{label} {kind:?} ({:.2}, {:.2}) {constraints} {} {} {} ({:.2}, {:.2}) {:.0} {:?}",
                p.x,
                p.y,
                flag(w.body_awake(h)?),
                flag(w.body_enabled(h)?),
                flag(w.body_sleeping_allowed(h)?),
                v.x,
                v.y,
                omega.to_degrees(),
                w.body_transform_write_mode(h)?
            );
            assert_eq!(line, expected);
        }
        Ok(())
    }
}
