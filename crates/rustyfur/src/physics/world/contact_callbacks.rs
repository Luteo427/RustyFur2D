use super::*;
use allocator_api2::{
    alloc::{Allocator, Global},
    vec::Vec as AllocVec,
};
use std::sync::Arc;

#[derive(Default, Debug, Clone, Copy, PartialEq, Eq)]
pub struct ShapeContactFlags2D {
    pub filter: bool,
    pub pre_solve: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ShapePair2D {
    pub first: PhysicsShapeHandle,
    pub second: PhysicsShapeHandle,
}

#[derive(Clone, Copy, Debug)]
pub struct ShapePreSolve2D {
    pub pair: ShapePair2D,
    pub point: Vec2,
    pub normal: Vec2,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ShapeContactEvent2D {
    pub pair: ShapePair2D,
    pub contact_id: fixture_contacts::PhysicsContactId2D,
}

impl ShapeContactEvent2D {
    pub fn first_target(self, world: &PhysicsWorld2D) -> Option<Arc<dyn ShapeContactCallback2D>> {
        world.shape_target(self.pair.first)?.contact_handler.clone()
    }
    pub fn second_target(self, world: &PhysicsWorld2D) -> Option<Arc<dyn ShapeContactCallback2D>> {
        world
            .shape_target(self.pair.second)?
            .contact_handler
            .clone()
    }
}

pub struct ContactCallbackTargets2D<A: Allocator = Global> {
    pub begins: AllocVec<ShapeContactEvent2D, A>,
    pub ends: AllocVec<ShapeContactEvent2D, A>,
}

/// A false result from either test stops dispatch and rejects this pair.
pub trait ShapeContactCallback2D: Send + Sync {
    fn on_contact_begin(&self, _world: &mut PhysicsWorld2D, _event: ShapeContactEvent2D) {}
    fn on_contact_end(&self, _world: &mut PhysicsWorld2D, _event: ShapeContactEvent2D) {}
    fn on_contact_filter(&self, _pair: ShapePair2D) -> bool {
        true
    }
    fn on_pre_solve(&self, _event: ShapePreSolve2D) -> bool {
        true
    }
}

impl PhysicsWorld2D {
    /// Snapshot event identities only. Resolve targets at delivery time so
    /// detaching or destroying a shape in the first handler is respected.
    pub fn contact_callback_targets_in<A: Allocator + Clone>(
        &self,
        allocator: A,
    ) -> ContactCallbackTargets2D<A> {
        let mut begins = AllocVec::new_in(allocator.clone());
        let mut ends = AllocVec::new_in(allocator);
        for &(phase, contact) in self.fixture_contact_events() {
            let pair = ShapePair2D {
                first: contact.first,
                second: contact.second,
            };
            if self.shape_target(pair.first).is_none() && self.shape_target(pair.second).is_none() {
                continue;
            }
            let event = ShapeContactEvent2D {
                pair,
                contact_id: contact.id,
            };
            match phase {
                CollisionEventKind2D::Enter => begins.push(event),
                CollisionEventKind2D::Exit => ends.push(event),
                CollisionEventKind2D::Stay => {}
            }
        }
        ContactCallbackTargets2D { begins, ends }
    }

    pub fn send_contact_callbacks(&mut self) -> Result<()> {
        ensure!(
            std::thread::current().id() == self.callback_thread,
            "Contact callbacks must run on the world's owning thread"
        );
        let targets = self.contact_callback_targets_in(Global);
        for event in targets.begins {
            if let Some(handler) = event.first_target(self) {
                handler.on_contact_begin(self, event);
            }
            if let Some(handler) = event.second_target(self) {
                handler.on_contact_begin(self, event);
            }
        }
        for event in targets.ends {
            if let Some(handler) = event.first_target(self) {
                handler.on_contact_end(self, event);
            }
            if let Some(handler) = event.second_target(self) {
                handler.on_contact_end(self, event);
            }
        }
        Ok(())
    }

    pub fn shape_contact_flags(&self, shape: PhysicsShapeHandle) -> Result<ShapeContactFlags2D> {
        Ok(self.fixture(shape)?.callbacks)
    }

    pub fn set_shape_contact_flags(
        &mut self,
        shape: PhysicsShapeHandle,
        flags: ShapeContactFlags2D,
    ) -> Result<()> {
        let mut compound = self
            .world
            .get::<&mut CompoundCollider2D>(self.entity(shape.body)?)?;
        let f = compound
            .fixtures
            .get_mut(&shape.slot)
            .context("Stale shape handle")?;
        if f.callbacks != flags {
            f.callbacks = flags;
            drop(compound);
            self.forget_shape_decisions(shape);
        }
        Ok(())
    }

    pub(super) fn forget_shape_decisions(&mut self, shape: PhysicsShapeHandle) {
        self.fixture_contacts
            .references
            .retain(|&(a, b), _| a != shape.slot && b != shape.slot);
        self.contact_cache.forget(shape.body.entity);
    }

    pub(super) fn reject_shape_pair(&self, first: PhysicsShapeHandle, second: PhysicsShapeHandle) {
        reject(&self.world, first, second);
    }

    pub(super) fn allow_shape_contact(
        &self,
        first: PhysicsShapeHandle,
        second: PhysicsShapeHandle,
        manifold: Option<&ContactManifold2D>,
    ) -> bool {
        dispatch_tests(&self.world, ShapePair2D { first, second }, manifold)
    }
}

fn reject(world: &World, first: PhysicsShapeHandle, second: PhysicsShapeHandle) {
    let mut compound = world
        .get::<&mut CompoundCollider2D>(first.body.entity)
        .unwrap();
    let rejected = &mut compound
        .fixtures
        .get_mut(&first.slot)
        .unwrap()
        .rejected_slots;
    Arc::make_mut(rejected.get_or_insert_with(Default::default)).push(second.slot);
}

/// Sweeps can discover a new pair after the initial contact pass.
pub(in crate::physics) fn allow_impact(
    world: &World,
    a: (Entity, Option<u64>),
    b: (Entity, Option<u64>),
    mut patch: ContactManifold2D,
) -> bool {
    let info = |(entity, slot): (Entity, Option<u64>)| {
        let slot = slot?;
        let compound = world.get::<&CompoundCollider2D>(entity).ok()?;
        let (world, flags) = compound.fixtures.get(&slot)?.sweep_world?;
        Some((
            PhysicsShapeHandle {
                body: PhysicsBodyHandle { world, entity },
                slot,
            },
            flags,
        ))
    };
    let (Some((mut first, fa)), Some((mut second, fb))) = (info(a), info(b)) else {
        return true;
    };
    if first.slot > second.slot {
        std::mem::swap(&mut first, &mut second);
        patch.normal = -patch.normal;
    }
    let pair = ShapePair2D { first, second };
    let allowed = (!(fa.filter || fb.filter) || dispatch_tests(world, pair, None))
        && (!(fa.pre_solve || fb.pre_solve) || dispatch_tests(world, pair, Some(&patch)));
    if !allowed {
        reject(world, first, second);
    }
    allowed
}

fn dispatch_tests(world: &World, pair: ShapePair2D, manifold: Option<&ContactManifold2D>) -> bool {
    let ShapePair2D { first, second } = pair;
    [first, second].into_iter().all(|shape| {
        let Some(target) = world
            .get::<&CompoundCollider2D>(shape.body.entity)
            .ok()
            .and_then(|compound| {
                compound
                    .fixtures
                    .get(&shape.slot)?
                    .trigger_target
                    .as_ref()?
                    .upgrade()
            })
        else {
            return true;
        };
        let Some(handler) = &target.contact_handler else {
            return true;
        };
        if let Some(patch) = manifold {
            handler.on_pre_solve(ShapePreSolve2D {
                pair,
                point: patch.points().first().copied().unwrap_or_default(),
                normal: patch.normal,
            })
        } else {
            handler.on_contact_filter(pair)
        }
    })
}

#[cfg(test)]
mod tests {
    use super::super::trigger_callbacks::ShapeCallbackTarget2D;
    use super::*;
    use crate::physics::defaults::PhysicsDefaults2D;
    use std::sync::Mutex;

    struct Recorder(u8, Arc<Mutex<String>>, PhysicsShapeHandle);
    impl ShapeContactCallback2D for Recorder {
        fn on_contact_begin(&self, _: &mut PhysicsWorld2D, e: ShapeContactEvent2D) {
            assert_eq!(e.pair.first, self.2);
            self.1.lock().unwrap().push_str(&format!("B{}a", self.0));
        }
        fn on_contact_end(&self, _: &mut PhysicsWorld2D, e: ShapeContactEvent2D) {
            assert_eq!(e.pair.first, self.2);
            self.1.lock().unwrap().push_str(&format!("E{}a", self.0));
        }
    }

    #[test]
    fn native_manual_and_automatic_contact_sequences() -> Result<()> {
        for row in include_str!("testdata/unity_contact_dispatch.txt").lines() {
            let fields: Vec<_> = row.split_whitespace().collect();
            let mode = fields[0].parse::<u8>()?;
            let mut project = PhysicsDefaults2D::default();
            project.auto_contact_callbacks = fields[1] == "True";
            project.gravity = Vec2::ZERO;
            let mut w = project.create_world()?;
            let a = w.create_default_body()?;
            let b = w.create_defined_body(PhysicsBodyDefinition2D {
                body: Rigidbody2D {
                    body_type: BodyType2D::Dynamic,
                    ..Default::default()
                },
                pose: PhysicsPose2D::at(Vec2::X * 1.75),
                ..Default::default()
            })?;
            let mut def = project.shape_definition();
            def.contact_events = true;
            let g = geometry::PhysicsGeometry2D::circle(Vec2::ZERO, 1.)?;
            let x = w.create_defined_shape(a, g.clone(), def)?;
            let y = w.create_default_shape(b, g)?;
            let log = Arc::new(Mutex::new(String::new()));
            let targets = [1, 2].map(|id| {
                Arc::new(ShapeCallbackTarget2D {
                    contact_handler: Some(Arc::new(Recorder(id, log.clone(), x))),
                    ..Default::default()
                })
            });
            let opaque = Arc::new(ShapeCallbackTarget2D::default());
            if mode == 1 {
                w.set_shape_callback_target(x, Some(&opaque))?;
            }
            if mode >= 2 {
                w.set_shape_callback_target(x, Some(&targets[0]))?;
            }
            if mode >= 3 {
                w.set_shape_callback_target(y, Some(&targets[usize::from(mode == 3)]))?;
            }
            let mut saved = None;
            for step in 0..3 {
                if step == 2 {
                    w.set_pose(b, PhysicsPose2D::at(Vec2::X * 6.))?;
                }
                w.step(1. / 60.);
                let c = w.contact_callback_targets_in(Global);
                if let Some(begin) = c.begins.first() {
                    saved = Some(*begin);
                }
                if let Some(end) = c.ends.first() {
                    assert_eq!(saved, Some(*end));
                }
                log.lock()
                    .unwrap()
                    .push_str(&format!("({},{})", c.begins.len(), c.ends.len()));
                w.send_contact_callbacks()?;
                log.lock().unwrap().push('|');
                w.send_all_callbacks()?;
                log.lock().unwrap().push(';');
            }
            assert_eq!(*log.lock().unwrap(), fields[2], "{row}");
            if let Some(event) = saved {
                w.set_shape_callback_target(x, None)?;
                assert!(event.first_target(&w).is_none());
            }
        }
        Ok(())
    }

    struct Handler {
        id: u8,
        veto: u8,
        point: f32,
        fast: bool,
        first: PhysicsShapeHandle,
        log: Arc<Mutex<String>>,
    }

    impl ShapeContactCallback2D for Handler {
        fn on_contact_filter(&self, pair: ShapePair2D) -> bool {
            assert_eq!(pair.first, self.first);
            self.log.lock().unwrap().push_str(&format!("F{}a", self.id));
            self.veto != self.id
        }
        fn on_pre_solve(&self, event: ShapePreSolve2D) -> bool {
            assert_eq!(event.pair.first, self.first);
            assert!(
                event.point.abs_diff_eq(Vec2::X * self.point, 1e-5)
                    || (self.fast && event.point.abs_diff_eq(Vec2::X * 0.75, 1e-5)),
                "{event:?}"
            );
            assert!(event.normal.abs_diff_eq(Vec2::X, 1e-5));
            self.log.lock().unwrap().push_str(&format!("P{}a", self.id));
            self.veto != self.id + 2
        }
    }

    #[test]
    fn native_dispatch_order_veto_and_world_gates() -> Result<()> {
        for row in include_str!("testdata/unity_solid_callbacks.txt").lines() {
            let fields: Vec<_> = row.split_whitespace().collect();
            let fast = fields[0] == "fast";
            let enabled = fields[0] != "off";
            let flags = fields[1].parse::<u8>()?;
            let veto = fields[2].parse::<u8>()?;
            let mut project = PhysicsDefaults2D::default();
            project.gravity = Vec2::ZERO;
            project.contact_filter_callbacks = enabled;
            project.pre_solve_callbacks = enabled;
            let mut w = project.create_world()?;
            let a = w.create_default_body()?;
            let b = w.create_defined_body(PhysicsBodyDefinition2D {
                body: Rigidbody2D {
                    body_type: BodyType2D::Dynamic,
                    ..Default::default()
                },
                pose: PhysicsPose2D::at(Vec2::X * 1.75),
                ..Default::default()
            })?;
            let mut shape = |body, bit: u8| {
                let mut def = project.shape_definition();
                def.options.contact_filter_callbacks = flags & bit != 0;
                def.options.pre_solve_callbacks = flags & bit != 0;
                w.create_defined_shape(
                    body,
                    geometry::PhysicsGeometry2D::circle(Vec2::ZERO, 1.)?,
                    def,
                )
            };
            let x = shape(a, 1)?;
            let y = shape(b, 2)?;
            let log = Arc::new(Mutex::new(String::new()));
            let targets = [1, 2].map(|id| {
                Arc::new(ShapeCallbackTarget2D {
                    contact_handler: Some(Arc::new(Handler {
                        id,
                        veto,
                        fast,
                        point: if fast {
                            fields[6].parse().unwrap()
                        } else {
                            0.875
                        },
                        first: x,
                        log: log.clone(),
                    })),
                    ..Default::default()
                })
            });
            w.set_shape_callback_target(x, Some(&targets[0]))?;
            w.set_shape_callback_target(y, Some(&targets[1]))?;
            if fast {
                w.set_pose(b, PhysicsPose2D::at(Vec2::X * 2.5))?;
                w.set_velocity(b, -Vec2::X * 60., 0.)?;
            }
            w.step(1. / 60.);
            let trace = std::mem::take(&mut *log.lock().unwrap());
            assert_eq!(
                if trace.is_empty() {
                    "-"
                } else {
                    trace.as_str()
                },
                fields[3],
                "{row}"
            );
            let count = fields[4].parse::<usize>()?;
            assert_eq!(w.shape_contacts(x)?.len(), count, "{row}");
            if fast {
                assert!(
                    (w.pose(b)?.position.x - fields[5].parse::<f32>()?).abs() < 1e-5,
                    "{row} {:?}",
                    w.pose(b)?
                );
                w.step(1. / 60.);
                assert_eq!(*log.lock().unwrap(), fields[7], "{row}");
                assert_eq!(
                    w.shape_contacts(x)?.len(),
                    fields[8].parse::<usize>()?,
                    "{row}"
                );
                if veto != 0 {
                    assert!(
                        (w.pose(b)?.position.x - fields[9].parse::<f32>()?).abs() < 1e-5,
                        "{row}"
                    );
                }
                continue;
            }
            assert_eq!(w.pose(b)?.position.x > 1.75, count > 0, "{row}");
            if count == 0 {
                w.step(1. / 60.);
                assert!(log.lock().unwrap().is_empty(), "{row}");
                assert!(w.shape_contacts(x)?.is_empty());
                assert_eq!(w.pose(b)?.position.x, 1.75);
                w.set_shape_callback_target(x, None)?;
                w.set_shape_callback_target(y, None)?;
                w.step(1. / 60.);
                assert_eq!(w.shape_contacts(x)?.len(), 1);
            }
        }
        Ok(())
    }
}
