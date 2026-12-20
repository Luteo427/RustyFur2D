use super::*;
use allocator_api2::{
    alloc::{Allocator, Global},
    vec::Vec as AllocVec,
};
use std::sync::Arc;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct ShapeTriggerEvent2D {
    pub trigger: PhysicsShapeHandle,
    pub visitor: PhysicsShapeHandle,
}

pub trait TriggerCallback2D: Send + Sync {
    fn on_trigger_begin(&self, world: &mut PhysicsWorld2D, event: ShapeTriggerEvent2D);
    fn on_trigger_end(&self, world: &mut PhysicsWorld2D, event: ShapeTriggerEvent2D);
}

/// A shape can have an assigned object even when it implements no trigger callbacks.
#[derive(Default)]
pub struct ShapeCallbackTarget2D {
    pub contact_handler: Option<Arc<dyn super::contact_callbacks::ShapeContactCallback2D>>,
    pub trigger_handler: Option<Arc<dyn TriggerCallback2D>>,
}

impl ShapeTriggerEvent2D {
    pub fn trigger_target(self, world: &PhysicsWorld2D) -> Option<Arc<dyn TriggerCallback2D>> {
        world.shape_target(self.trigger)?.trigger_handler.clone()
    }
    pub fn visitor_target(self, world: &PhysicsWorld2D) -> Option<Arc<dyn TriggerCallback2D>> {
        world.shape_target(self.visitor)?.trigger_handler.clone()
    }
}

pub struct TriggerCallbackTargets2D<A: Allocator = Global> {
    pub begins: AllocVec<ShapeTriggerEvent2D, A>,
    pub ends: AllocVec<ShapeTriggerEvent2D, A>,
}

impl PhysicsWorld2D {
    /// Keep a strong reference to the assigned target for its desired lifetime.
    pub fn set_shape_callback_target(
        &mut self,
        shape: PhysicsShapeHandle,
        target: Option<&Arc<ShapeCallbackTarget2D>>,
    ) -> Result<()> {
        let mut compound = self
            .world
            .get::<&mut CompoundCollider2D>(self.entity(shape.body)?)?;
        compound
            .fixtures
            .get_mut(&shape.slot)
            .context("Stale shape handle")?
            .trigger_target = target.map(Arc::downgrade);
        drop(compound);
        self.forget_shape_decisions(shape);
        Ok(())
    }

    pub fn shape_trigger_begin_events(&self) -> &[ShapeTriggerEvent2D] {
        &self.fixture_contacts.trigger_begins
    }

    pub fn shape_trigger_end_events(&self) -> &[ShapeTriggerEvent2D] {
        &self.fixture_contacts.trigger_ends
    }

    pub fn trigger_callback_targets_in<A: Allocator + Clone>(
        &self,
        allocator: A,
    ) -> TriggerCallbackTargets2D<A> {
        let collect = |events: &[ShapeTriggerEvent2D]| {
            let mut rows = AllocVec::new_in(allocator.clone());
            rows.extend(events.iter().copied().filter(|e| {
                self.shape_target(e.trigger).is_some() || self.shape_target(e.visitor).is_some()
            }));
            rows
        };
        TriggerCallbackTargets2D {
            begins: collect(self.shape_trigger_begin_events()),
            ends: collect(self.shape_trigger_end_events()),
        }
    }

    pub(super) fn shape_target(&self, shape: PhysicsShapeHandle) -> Option<Arc<ShapeCallbackTarget2D>> {
        let entity = self.entity(shape.body).ok()?;
        self.world
            .get::<&CompoundCollider2D>(entity)
            .ok()?
            .fixtures
            .get(&shape.slot)?
            .trigger_target
            .as_ref()?
            .upgrade()
    }

    pub fn send_trigger_callbacks(&mut self) -> Result<()> {
        ensure!(
            std::thread::current().id() == self.callback_thread,
            "Trigger callbacks must run on the world's owning thread"
        );
        let targets = self.trigger_callback_targets_in(Global);
        for event in targets.begins {
            if let Some(callback) = event.trigger_target(self) {
                callback.on_trigger_begin(self, event);
            }
            if let Some(callback) = event.visitor_target(self) {
                callback.on_trigger_begin(self, event);
            }
        }
        for event in targets.ends {
            if let Some(callback) = event.trigger_target(self) {
                callback.on_trigger_end(self, event);
            }
            if let Some(callback) = event.visitor_target(self) {
                callback.on_trigger_end(self, event);
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::physics::defaults::PhysicsDefaults2D;
    use std::sync::Mutex;

    struct Receiver(u8, Arc<Mutex<Vec<(u8, bool, ShapeTriggerEvent2D)>>>);
    impl TriggerCallback2D for Receiver {
        fn on_trigger_begin(&self, _: &mut PhysicsWorld2D, event: ShapeTriggerEvent2D) {
            self.1.lock().unwrap().push((self.0, true, event));
        }
        fn on_trigger_end(&self, _: &mut PhysicsWorld2D, event: ShapeTriggerEvent2D) {
            self.1.lock().unwrap().push((self.0, false, event));
        }
    }

    #[test]
    fn sensor_removal_and_slot_compaction_order_trigger_events() -> Result<()> {
        let mut world = PhysicsWorld2D::new();
        let a = world.create_default_body()?;
        let b = world.create_default_body()?;
        let circle = geometry::PhysicsGeometry2D::circle(Vec2::ZERO, 1.)?;
        let mut def = PhysicsDefaults2D::default().shape_definition();
        def.options.trigger_events = true;
        def.options.is_trigger = true;
        let sensors = world.create_defined_shapes_in(
            a,
            &[circle.clone(), circle.clone(), circle.clone()],
            def,
            Global,
        )?;
        def.options.is_trigger = false;
        world.create_defined_shape(b, circle.clone(), def)?;
        world.step(1. / 60.);
        world.destroy_shape(sensors[0])?;
        world.set_pose(b, PhysicsPose2D::at(Vec2::X * 5.))?;
        world.step(1. / 60.);
        let sequence =
            |events: &[ShapeTriggerEvent2D]| events.iter().map(|e| e.trigger).collect::<Vec<_>>();
        assert_eq!(
            sequence(world.shape_trigger_end_events()),
            [sensors[0], sensors[2], sensors[1]]
        );
        def.options.is_trigger = true;
        let replacement = world.create_defined_shape(a, circle, def)?;
        world.set_pose(b, Default::default())?;
        world.step(1. / 60.);
        assert_eq!(
            sequence(world.shape_trigger_begin_events()),
            [sensors[2], sensors[1], replacement]
        );
        Ok(())
    }

    #[test]
    fn assigned_objects_targets_and_repeated_dispatch_match_native() -> Result<()> {
        let mut world = PhysicsWorld2D::new();
        let a = world.create_default_body()?;
        let b = world.create_default_body()?;
        let circle = geometry::PhysicsGeometry2D::circle(Vec2::ZERO, 1.)?;
        let mut def = PhysicsDefaults2D::default().shape_definition();
        def.options.trigger_events = true;
        def.options.is_trigger = true;
        let trigger = world.create_defined_shape(a, circle.clone(), def)?;
        def.options.is_trigger = false;
        let visitor = world.create_defined_shape(b, circle.clone(), def)?;
        world.step(1. / 60.);
        let event = ShapeTriggerEvent2D { trigger, visitor };
        assert_eq!(world.shape_trigger_begin_events(), [event]);
        assert!(world.trigger_callback_targets_in(Global).begins.is_empty());
        let opaque = Arc::new(ShapeCallbackTarget2D::default());
        world.set_shape_callback_target(trigger, Some(&opaque))?;
        let rows = world.trigger_callback_targets_in(Global);
        assert_eq!(rows.begins.len(), 1);
        assert!(rows.begins[0].trigger_target(&world).is_none());
        let history = Arc::new(Mutex::new(Vec::new()));
        let target = |id| {
            Arc::new(ShapeCallbackTarget2D {
                contact_handler: None,
                trigger_handler: Some(Arc::new(Receiver(id, Arc::clone(&history)))),
            })
        };
        let left = target(1);
        let right = target(2);
        world.set_shape_callback_target(trigger, Some(&left))?;
        world.set_shape_callback_target(visitor, Some(&left))?;
        assert!(!world.auto_trigger_callbacks);
        world.send_trigger_callbacks()?;
        world.send_trigger_callbacks()?;
        assert_eq!(*history.lock().unwrap(), [(1, true, event); 4]);
        world.step(1. / 60.);
        assert!(world.shape_trigger_begin_events().is_empty());
        history.lock().unwrap().clear();
        world.destroy_shape(visitor)?;
        let new_visitor = world.create_defined_shape(b, circle, def)?;
        world.set_shape_callback_target(new_visitor, Some(&right))?;
        world.auto_trigger_callbacks = true;
        world.step(1. / 60.);
        let new_event = ShapeTriggerEvent2D {
            trigger,
            visitor: new_visitor,
        };
        assert_eq!(
            *history.lock().unwrap(),
            [
                (1, true, new_event),
                (2, true, new_event),
                (1, false, event)
            ]
        );
        let snapshot = world.trigger_callback_targets_in(Global);
        assert_eq!(snapshot.ends.len(), 1);
        assert!(snapshot.ends[0].visitor_target(&world).is_none());
        world.set_shape_callback_target(trigger, None)?;
        assert!(world.trigger_callback_targets_in(Global).ends.is_empty());
        assert!(snapshot.ends[0].trigger_target(&world).is_none());
        struct RemoveVisitor;
        impl TriggerCallback2D for RemoveVisitor {
            fn on_trigger_begin(&self, world: &mut PhysicsWorld2D, event: ShapeTriggerEvent2D) {
                world.destroy_shape(event.visitor).unwrap();
            }
            fn on_trigger_end(&self, _: &mut PhysicsWorld2D, _: ShapeTriggerEvent2D) {}
        }
        let remover = Arc::new(ShapeCallbackTarget2D {
            contact_handler: None,
            trigger_handler: Some(Arc::new(RemoveVisitor)),
        });
        world.set_shape_callback_target(trigger, Some(&remover))?;
        history.lock().unwrap().clear();
        world.send_trigger_callbacks()?;
        assert!(history.lock().unwrap().is_empty());
        assert!(snapshot.begins[0].visitor_target(&world).is_none());
        Ok(())
    }
}
