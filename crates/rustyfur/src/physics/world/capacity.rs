use super::{definition::WorldCapacity2D, *};
use crate::components::BodyType2D;

impl PhysicsWorld2D {
    /// Peak counts sampled after simulation, independent of initial reserves.
    pub fn capacity(&self) -> WorldCapacity2D {
        self.peak_capacity
    }

    pub(super) fn record_capacity(&mut self) {
        let mut current = WorldCapacity2D::default();
        for (_, (body, compound, disabled)) in self
            .world
            .query::<(
                &Rigidbody2D,
                Option<&CompoundCollider2D>,
                Option<&bounds::DisabledBody>,
            )>()
            .iter()
        {
            let shapes = if disabled.is_some() {
                0
            } else {
                compound.map_or(0, |c| c.fixtures.len() as u32)
            };
            match body.body_type {
                BodyType2D::Static => {
                    current.static_body_count += 1;
                    current.static_shape_count += shapes;
                }
                BodyType2D::Dynamic => {
                    current.dynamic_body_count += 1;
                    current.dynamic_shape_count += shapes;
                }
                // Kinematic bodies count towards the moving body pool, but
                // their proxies use a separate tree in the native counters.
                BodyType2D::Kinematic => current.dynamic_body_count += 1,
            }
        }
        current.contact_count = self.fixture_contact_counts().0 as u32;
        let peak = &mut self.peak_capacity;
        peak.static_body_count = peak.static_body_count.max(current.static_body_count);
        peak.static_shape_count = peak.static_shape_count.max(current.static_shape_count);
        peak.dynamic_body_count = peak.dynamic_body_count.max(current.dynamic_body_count);
        peak.dynamic_shape_count = peak.dynamic_shape_count.max(current.dynamic_shape_count);
        peak.contact_count = peak.contact_count.max(current.contact_count);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn hints_only_reserve_storage_and_peaks_survive_removal() -> Result<()> {
        use BodyType2D::*;
        let mut d = events::PhysicsWorldDefinition2D::default();
        d.options.capacity = WorldCapacity2D {
            static_body_count: 4,
            dynamic_body_count: 8,
            static_shape_count: 16,
            dynamic_shape_count: 32,
            contact_count: 10,
        };
        let mut world = PhysicsWorld2D::create_with_definition(d)?;
        assert_eq!(world.definition().options.capacity, Default::default());
        assert!(world.fixture_contacts.proxy_history.capacity() >= 48);
        assert!(world.updates.capacity() >= 8);
        let mut handles = vec![];
        for (i, body_type) in [Static, Kinematic, Kinematic, Dynamic, Dynamic, Dynamic]
            .into_iter()
            .enumerate()
        {
            let b = world.create_body(
                Rigidbody2D {
                    body_type,
                    ..Default::default()
                },
                PhysicsPose2D::at(Vec2::X * i as f32 * 4.),
            )?;
            if i < 5 {
                world.create_shape(b, geometry::PhysicsGeometry2D::circle(Vec2::ZERO, 1.)?, 1.)?;
            }
            handles.push(b);
        }
        assert_eq!(world.capacity(), Default::default());
        world.set_body_enabled(handles[3], false)?;
        world.simulate(0.)?;
        assert!(world.fixture_contacts.proxy_history.capacity() >= 48);
        assert!(world.fixture_contacts.references.capacity() >= 10);
        let mut expected = WorldCapacity2D {
            static_body_count: 1,
            dynamic_body_count: 5,
            static_shape_count: 1,
            dynamic_shape_count: 1,
            contact_count: 0,
        };
        assert_eq!(world.capacity(), expected);
        world.set_body_enabled(handles[3], true)?;
        world.simulate(0.02)?;
        expected.dynamic_shape_count = 2;
        assert_eq!(world.capacity(), expected);
        for b in handles {
            world.destroy_body(b)?;
        }
        world.simulate(0.02)?;
        assert_eq!(world.capacity(), expected);
        assert!(world.reset_empty());
        assert_eq!(world.capacity(), Default::default());
        d.options.capacity.contact_count = u32::MAX;
        assert_eq!(d.options.normalized()?.capacity.contact_count, 65535);
        Ok(())
    }
}
