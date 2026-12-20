use super::*;
use std::collections::BTreeMap;
pub mod asynchronous;
mod handlers;
pub use handlers::*;

pub enum WorldEvent2D<'a> {
    BeforeStep(f32),
    AfterStep(f32),
    DefinitionChanged,
    DrawResults(&'a draw::PhysicsDraw2D),
}

type Observer = Box<dyn Fn(&PhysicsWorld2D, &WorldEvent2D<'_>) + Send + Sync>;

#[derive(Default)]
pub(super) struct WorldObservers2D {
    next: u64,
    draws: BTreeMap<u64, WorldDrawResultsEventHandler2D>,
    definitions: BTreeMap<u64, WorldDefinitionChangeEventHandler2D>,
    observers: BTreeMap<u64, Observer>,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct WorldSubscription2D {
    world: u64,
    slot: u64,
}

impl PhysicsWorld2D {
    pub fn set_draw_axes(&mut self, axes: plane::PhysicsAxes2D) {
        self.draw_axes = axes;
    }

    pub fn set_element_depth_from_position(&mut self, position: glam::Vec3) -> Result<()> {
        ensure!(position.is_finite(), "Invalid element depth");
        self.element_depth = if self.draw_axes == plane::PhysicsAxes2D::Custom {
            0.
        } else {
            self.draw_axes.ignored_translation(position)
        };
        Ok(())
    }
    /// Collect raw per-fixture drawing records using the world's current element depth.
    pub fn draw_fixture_elements(
        &self,
        color: [f32; 4],
        fill: draw::DrawFillOptions2D,
    ) -> Result<draw::elements::DrawElementBuffers2D> {
        let mut batch = draw::elements::DrawElementBuffers2D::default();
        for body in self.bodies() {
            let pose = self.pose(body)?;
            for h in self.shapes(body)? {
                batch.push(
                    &self.fixture(h)?.geometry,
                    pose,
                    self.element_depth,
                    color,
                    fill,
                )?;
            }
        }
        Ok(batch)
    }
    /// Observers run in registration order and may inspect the simulated world.
    pub fn subscribe(
        &mut self,
        callback: impl Fn(&Self, &WorldEvent2D<'_>) + Send + Sync + 'static,
    ) -> WorldSubscription2D {
        let subscription = self.reserve_event();
        self.observers.observers.insert(subscription.slot, Box::new(callback));
        subscription
    }

    pub fn unsubscribe(&mut self, subscription: WorldSubscription2D) -> bool {
        self.id == subscription.world && (
            self.observers.observers.remove(&subscription.slot).is_some()
            || self.observers.draws.remove(&subscription.slot).is_some()
            || self.observers.definitions.remove(&subscription.slot).is_some())

    }

    pub(super) fn emit(&self, event: WorldEvent2D<'_>) {
        for observer in self.observers.observers.values() {
            observer(self, &event);
        }
    }

    pub fn gravity(&self) -> Vec2 {
        self.gravity
    }

    pub fn continuous_allowed(&self) -> bool {
        self.continuous_allowed
    }

    pub fn set_continuous_allowed(&mut self, value: bool) {
        if self.continuous_allowed != value {
            self.continuous_allowed = value;
            self.emit(WorldEvent2D::DefinitionChanged);
        }
    }

    pub fn set_gravity(&mut self, gravity: Vec2) -> Result<()> {
        ensure!(gravity.is_finite(), "Invalid world gravity");
        if self.gravity != gravity {
            self.gravity = gravity;
            self.emit(WorldEvent2D::DefinitionChanged);
        }
        Ok(())
    }

    pub fn draw_world(
        &self,
        segments: usize,
        style: draw::DrawStyle2D,
    ) -> Result<draw::PhysicsDraw2D> {
        self.draw_world_with_elements(segments, style, Default::default())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::{Arc, Mutex};
    #[test]
    fn observers_follow_gravity_changes_valid_steps_and_draws_in_order() -> Result<()> {
        let mut world = PhysicsWorld2D::new();
        let body = world.create_body(
            Rigidbody2D {
                body_type: BodyType2D::Dynamic,
                ..Default::default()
            },
            Default::default(),
        )?;
        world.create_shape(
            body,
            geometry::PhysicsGeometry2D::circle(Vec2::ZERO, 0.5)?,
            1.,
        )?;
        let seen = Arc::new(Mutex::new(Vec::new()));
        for (axes, depth) in [
            (plane::PhysicsAxes2D::XZ, 2.),
            (plane::PhysicsAxes2D::Custom, 0.),
        ] {
            world.set_draw_axes(axes);
            world.set_element_depth_from_position(glam::Vec3::new(1., 2., 3.))?;
            assert_eq!(
                world
                    .draw_fixture_elements([1.; 4], Default::default())?
                    .circles[0]
                    .depth,
                depth
            );
        }
        let log = seen.clone();
        let subscription = world.subscribe(move |_, event| {
            log.lock().unwrap().push(match event {
                WorldEvent2D::BeforeStep(_) => 1,
                WorldEvent2D::AfterStep(_) => 2,
                WorldEvent2D::DefinitionChanged => 0,
                WorldEvent2D::DrawResults(lines) => {
                    assert!(!lines.lines().is_empty());
                    3
                }
            })
        });
        world.set_gravity(Vec2::X * 5.)?;
        world.step(0.);
        world.step(0.1);
        assert!(world.pose(body)?.position.x > 0.);
        world.draw_world(8, Default::default())?;
        assert_eq!(*seen.lock().unwrap(), [0, 1, 2, 3]);
        assert!(world.unsubscribe(subscription));
        Ok(())
    }
}
