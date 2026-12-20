mod bounds;
mod capacity;
mod intersection;
mod mass;
mod wind;
mod distance;
pub use distance::ShapeDistanceTarget2D;
pub use mass::BodyMassConfiguration2D;
mod body_slots;
mod joint_slots;
mod live_worlds;
mod selection;
pub use selection::SelectionDraw2D;
mod touching_fixtures;
mod body_definition;
pub use body_definition::{BodyConstraints2D, BodyIntegration2D, PhysicsBodyDefinition2D};
mod chains;
#[cfg(test)]
mod shape_creation_tests;
pub mod definition;
mod simulate;
pub mod events;
pub mod handles;
pub mod fixture_contacts;
pub mod trigger_callbacks;
pub mod contact_callbacks;
pub mod joints;
pub mod profile;
pub mod mover;
pub mod queries;
pub mod scenes;
pub mod batches;
pub mod updates;
pub mod thresholds;
pub mod transform_events;
pub use chains::{PhysicsChainDefinition2D, PhysicsChainHandle};
mod owners;
use super::{geometry::PhysicsPose2D, *};
use anyhow::{Context, Result, ensure};
use hecs::{Entity, World};
pub use owners::{OwnedPhysicsObject, OwnerObject, PhysicsOwnerKey,PhysicsUserData2D};
use std::sync::atomic::{AtomicU64, Ordering};

static NEXT_WORLD: AtomicU64 = AtomicU64::new(1);

/// Generational handle scoped to one physics world.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct PhysicsBodyHandle {
    world: u64,
    pub(super) entity: Entity,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct PhysicsShapeHandle {
    body: PhysicsBodyHandle,
    slot: u64,
}
#[derive(Clone)]
pub(crate) struct Fixture2D {
    chain_neighbors: Option<[Vec2; 2]>,
    // Ordering index may be reused. Shape handles retain their unique lifetime slot.
    order_index: u64,
    pub(crate) is_trigger: bool,
    trigger_events: bool,
    pub(super) surface: super::defaults::ShapeSurfaceMaterial2D,
    pub(super) defined_surface: bool,
    mover_data: mover::ShapeMoverData2D,
    callbacks: contact_callbacks::ShapeContactFlags2D,
    sweep_world: Option<(u64, contact_callbacks::ShapeContactFlags2D)>,
    pub(super) rejected_slots: Option<std::sync::Arc<Vec<u64>>>,
    trigger_target: Option<std::sync::Weak<trigger_callbacks::ShapeCallbackTarget2D>>,
    pub(super) contact_filter: super::mask::ShapeContactFilter2D,
    pub(super) filter_policy: super::mask::ContactFilterPolicy2D,
    start_mass_update: bool,
    start_static_contacts: bool,
    world_drawing: bool,
    event_flags: fixture_contacts::FixtureEventFlags2D,
    categories: PhysicsMask,
    accepted_queries: PhysicsMask,
    pub(crate) geometry: geometry::PhysicsGeometry2D,
    pub(crate) density: f32,
}
impl PhysicsShapeHandle {
    pub fn body(self) -> PhysicsBodyHandle {
        self.body
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct PhysicsJointHandle {
    body: PhysicsBodyHandle,
    slot: u64,
}
pub struct PhysicsWorld2D {
    peak_capacity: definition::WorldCapacity2D,
    options: definition::WorldOptions2D,
    _registration: live_worlds::Registration,
    body_slots: body_slots::BodySlots,
    contact_cache: contacts::ContactCache,
    pub(super) default_body: PhysicsBodyDefinition2D,
    pub(super) default_shape: super::defaults::PhysicsShapeDefinition2D,
    pub contact_filter_policy: super::mask::ContactFilterPolicy2D,
    fast_bounds: std::collections::HashMap<Entity, bounds::FastBounds>,
    fixture_contacts: fixture_contacts::FixtureContacts2D,
    transform_observers: transform_events::TransformObservers2D,
    profile: profile::WorldProfile2D,
    gravity: Vec2,
    pub(super) length_units_per_meter: f32,
    continuous_allowed: bool,
    draw_axes: plane::PhysicsAxes2D,
    element_depth: f32,
    observers: events::WorldObservers2D,
    updates: Vec<updates::BodyUpdate2D>,
    thresholds: thresholds::JointThresholds2D,
    /// Reproduce Unity 6000.5.11f1's order-dependent shape query results,
    /// including the invalid separation sentinel for circle before polygon.
    /// This does not change the simulation solver. Off by default.
    pub unity_ordered_intersections: bool,
    pub auto_body_update_callbacks: bool,
    pub auto_contact_callbacks: bool,
    pub auto_trigger_callbacks: bool,
    pub contact_filter_callbacks: bool,
    pub pre_solve_callbacks: bool,
    callback_thread: std::thread::ThreadId,
    pub auto_joint_threshold_callbacks: bool,
    id: u64,
    next_shape: u64,
    vacant_shape_indices: Vec<u64>,
    next_joint: u64,
    joint_slots: joint_slots::JointSlots,
    chains: chains::Chains,
    ignored_joints: std::collections::HashMap<PhysicsJointHandle, (Entity, Entity)>,
    owners: owners::Owners,
    world: World,
    collisions: CollisionTracker2D,
    triggers: TriggerTracker2D,
}
impl Default for PhysicsWorld2D {
    fn default() -> Self {
        Self::new()
    }
}
impl PhysicsWorld2D {
    pub fn set_contact_filter_callback(&mut self, body:PhysicsBodyHandle, filter:impl Fn(policy::ContactFilterEvent2D)->bool+Send+Sync+'static)->Result<()> {
        let entity=self.entity(body)?;
        policy::set_contact_filter(&mut self.world,entity,filter)
    }
    pub fn set_pre_solve_callback(&mut self, body:PhysicsBodyHandle, callback:impl Fn(policy::PreSolveEvent2D)->bool+Send+Sync+'static)->Result<()> {
        let entity=self.entity(body)?;
        policy::set_pre_solve(&mut self.world,entity,callback)
    }
    pub fn clear_body_contact_callbacks(&mut self,body:PhysicsBodyHandle)->Result<()> {
        let entity=self.entity(body)?;
        policy::clear_contact_callbacks(&mut self.world,entity);
        Ok(())
    }
}
impl PhysicsWorld2D {
    pub fn new() -> Self {
        Self::new_registered(false)
    }
    fn new_registered(protected: bool) -> Self {
        let id = NEXT_WORLD.fetch_add(1, Ordering::Relaxed);
        Self {
            unity_ordered_intersections: false,
            peak_capacity: Default::default(),
            options: definition::WorldOptions2D::legacy(),
            _registration: live_worlds::Registration::new(id, protected),
            body_slots: Default::default(),
            contact_cache: Default::default(),
            default_body: Default::default(),
            default_shape: super::defaults::PhysicsDefaults2D::default().shape_definition(),
            contact_filter_policy: Default::default(),
            transform_observers: Default::default(),
            fast_bounds: Default::default(),
            fixture_contacts: Default::default(),
            gravity: Vec2::new(0., -9.81),
            length_units_per_meter: 1.,
            continuous_allowed: true,
            draw_axes: Default::default(),
            element_depth: 0.,
            profile: Default::default(),
            observers: Default::default(),
            updates: Vec::new(),
            thresholds: Default::default(),
            auto_body_update_callbacks: true,
            auto_contact_callbacks: false,
            auto_trigger_callbacks: false,
            contact_filter_callbacks: false,
            pre_solve_callbacks: false,
            callback_thread: std::thread::current().id(),
            auto_joint_threshold_callbacks: true,
            id,
            next_shape: 0,
            vacant_shape_indices: Vec::new(),
            next_joint: 0,
            joint_slots: Default::default(),
            chains: Default::default(),
            ignored_joints: Default::default(),
            owners: Default::default(),
            world: World::new(),
            collisions: Default::default(),
            triggers: Default::default(),
        }
    }
    /// Destructive replacement retained for existing RustyFur2D callers.
    /// Use reset_empty for Unity's non-destructive PhysicsWorld.Reset contract.
    pub fn reset(&mut self) {
        *self = Self::new();
    }
    fn entity(&self, handle: PhysicsBodyHandle) -> Result<Entity> {
        ensure!(
            handle.world == self.id && self.world.contains(handle.entity),
            "Stale or foreign body handle"
        );
        Ok(handle.entity)
    }
    pub fn contains(&self, body: PhysicsBodyHandle) -> bool {
        self.entity(body).is_ok()
    }
    /// The material used by the contact solver for this body's colliders.
    pub fn set_surface_material(&mut self, body: PhysicsBodyHandle, material: PhysicsMaterial2D) -> Result<()> {
        material.validate()?;
        self.world.insert_one(self.entity(body)?, material)?;
        Ok(())
    }
    pub fn surface_material(&self, body: PhysicsBodyHandle) -> Result<Option<PhysicsMaterial2D>> {
        Ok(self.world.get::<&PhysicsMaterial2D>(self.entity(body)?).ok().map(|m| *m))
    }
    pub fn bodies(&self) -> Vec<PhysicsBodyHandle> {
        let mut handles: Vec<_> = self
            .world
            .query::<&Rigidbody2D>()
            .iter()
            .map(|(entity, _)| PhysicsBodyHandle {
                world: self.id,
                entity,
            })
            .collect();
        handles.sort_unstable_by_key(|h| h.entity);
        handles
    }
    pub fn create_body(
        &mut self,
        body: Rigidbody2D,
        pose: PhysicsPose2D,
    ) -> Result<PhysicsBodyHandle> {
        body.validate()?;
        ensure!(
            pose.position.is_finite() && pose.radians.is_finite(),
            "Invalid body pose"
        );
        let transform = Transform {
            rotation: glam::Quat::from_rotation_z(pose.radians),
            ..Transform::at(pose.position.extend(0.))
        };
        let entity = self.world.spawn((
            body,
            transform,
            Velocity(body.initial_velocity),
            AngularVelocity2D(0.),
            BodySleep2D::default(),
            CollisionSettings2D {
                lock_rotation: false,
                follow_rotation: true,
                ..Default::default()
            },
        ));
        let handle = PhysicsBodyHandle {
            world: self.id,
            entity,
        };
        let slot = self.body_slots.insert(handle);
        self.world.insert(entity, (slot, format!("body-{}", entity.to_bits())))?;
        Ok(handle)
    }
    /// Validate every definition before creating the first body.
    pub fn create_bodies(
        &mut self,
        definitions: &[(Rigidbody2D, PhysicsPose2D)],
    ) -> Result<Vec<PhysicsBodyHandle>> {
        for (body, pose) in definitions {
            body.validate()?;
            ensure!(
                pose.position.is_finite() && pose.radians.is_finite(),
                "Invalid body pose"
            );
        }
        definitions
            .iter()
            .map(|&(body, pose)| self.create_body(body, pose))
            .collect()
    }
    pub fn destroy_body(&mut self, handle: PhysicsBodyHandle) -> Result<()> {
        ensure!(self.numeric_key_matches(OwnedPhysicsObject::Body(handle),0),"Incorrect owner key");
        self.remove_body(handle)
    }
    pub(super) fn remove_body(&mut self, handle: PhysicsBodyHandle) -> Result<()> {
        let e = self.entity(handle)?;
        self.invalidate_fixture_ids(handle);
        let target = format!("body-{}", e.to_bits());
        for (entity, rules) in self.world.query_mut::<&mut crate::motion::MotionRules>() {
            rules.0.retain(|rule| {
                if let crate::motion::MotionRule::ManagedJoint(slot, _, c, _) = rule {
                    if entity == e || c.target == target {
                        self.joint_slots.remove(*slot);
                        return false;
                    }
                }
                true
            });
        }
        let removed: Vec<_> = self
            .ignored_joints
            .iter()
            .filter(|(_, pair)| pair.0 == e || pair.1 == e)
            .map(|(&h, _)| h)
            .collect();
        for h in removed {
            self.release_ignore_joint(h)?;
        }
        self.fast_bounds.remove(&e);
        self.chains.remove_body(handle);
        policy::clear_contact_callbacks(&mut self.world,e);
        self.transform_observers.writers.remove(&e);
        let slot = *self.world.get::<&body_slots::BodySlot>(e)?;
        if let Ok(compound) = self.world.get::<&CompoundCollider2D>(e) {
            for (&slot, f) in compound.fixtures.iter().rev() {
                if f.is_trigger { self.fixture_contacts.remove_sensor(PhysicsShapeHandle { body: handle, slot }); }
            }
            self.vacant_shape_indices.extend(compound.fixtures.values().rev().map(|f| f.order_index));
        }
        self.world.despawn(e)?;
        self.body_slots.remove(slot);
        self.remove_body_tween(handle);
        self.remove_dead_owners();
        Ok(())
    }
    pub fn destroy_bodies(&mut self, handles: &[PhysicsBodyHandle]) -> Result<()> {
        let entities = handles
            .iter()
            .map(|h| {ensure!(self.numeric_key_matches(OwnedPhysicsObject::Body(*h),0),"Incorrect owner key");self.entity(*h)})
            .collect::<Result<std::collections::BTreeSet<_>>>()?;
        for e in entities {
            self.destroy_body(PhysicsBodyHandle {
                world: self.id,
                entity: e,
            })?;
        }
        Ok(())
    }
    /// Adds an independent fixture, even when another fixture uses the same geometry type.
    pub fn create_shape(
        &mut self,
        body: PhysicsBodyHandle,
        geometry: geometry::PhysicsGeometry2D,
        density: f32,
    ) -> Result<PhysicsShapeHandle> {
        let update = self.world.get::<&BodyIntegration2D>(self.entity(body)?).is_ok();
        self.create_shape_with_mass_update(body, geometry, density, update)
    }

    pub fn create_shape_with_mass_update(
        &mut self, body: PhysicsBodyHandle, geometry: geometry::PhysicsGeometry2D,
        density: f32, start_mass_update: bool,
    ) -> Result<PhysicsShapeHandle> {
        let entity = self.entity(body)?;
        geometry.mass_configuration(density)?;
        let shape = self.insert_fixture(body, geometry, density, start_mass_update)?;
        if start_mass_update {
            if let Err(error) = self.apply_mass_from_shapes(body) {
                if let Some(f) = self.world.get::<&mut CompoundCollider2D>(entity)?.fixtures.remove(&shape.slot) {
                    self.vacant_shape_indices.push(f.order_index);
                }
                return Err(error);
            }
        }
        Ok(shape)
    }

    pub fn create_defined_shape(
        &mut self, body: PhysicsBodyHandle, geometry: geometry::PhysicsGeometry2D,
        definition: super::defaults::PhysicsShapeDefinition2D,
    ) -> Result<PhysicsShapeHandle> {
        let options = definition.options;
        let shape = self.create_shape_with_mass_update(body, geometry, definition.density, options.start_mass_update)?;
        let mut compound = self.world.get::<&mut CompoundCollider2D>(body.entity)?;
        let f = compound.fixtures.get_mut(&shape.slot).context("Missing new fixture")?;
        f.apply_definition(definition);
        if options.is_trigger { self.fixture_contacts.sensor_order.push(shape); }
        Ok(shape)
    }

    pub fn create_default_shape(&mut self, body: PhysicsBodyHandle, geometry: geometry::PhysicsGeometry2D) -> Result<PhysicsShapeHandle> {
        self.create_defined_shape(body, geometry, self.default_shape)
    }

    pub fn shape_surface_material(&self, shape: PhysicsShapeHandle) -> Result<super::defaults::ShapeSurfaceMaterial2D> {
        Ok(self.fixture(shape)?.surface)
    }

    pub fn create_defined_shapes_in<A: allocator_api2::alloc::Allocator>(
        &mut self, body: PhysicsBodyHandle, geometries: &[geometry::PhysicsGeometry2D],
        definition: super::defaults::PhysicsShapeDefinition2D, allocator: A,
    ) -> Result<allocator_api2::vec::Vec<PhysicsShapeHandle, A>> {
        let entries = geometries.iter().map(|g| (g, definition.density));
        let handles = self.create_shape_entries(body, entries, definition.options.start_mass_update, allocator)?;
        if !handles.is_empty() {
            let mut compound = self.world.get::<&mut CompoundCollider2D>(body.entity)?;
            for h in &handles {
                compound.fixtures.get_mut(&h.slot).context("Missing new fixture")?.apply_definition(definition);
            }
            if definition.options.is_trigger { self.fixture_contacts.sensor_order.extend(handles.iter().copied()); }
        }
        Ok(handles)
    }
}

impl Fixture2D {
    // Only the simulation uses one-sided edges. Shape queries see the central
    // segment and must remain independent of neighbouring vertices.
    pub(super) fn simulation_geometry(&self, pose: PhysicsPose2D) -> super::paths::ConvexShape {
        let mut shape = self.geometry.transformed(pose).convex();
        shape.chain_neighbors = self.chain_neighbors.map(|ends| ends.map(|v| pose.point(v)));
        shape
    }

    fn apply_definition(&mut self, definition: super::defaults::PhysicsShapeDefinition2D) {
        let options = definition.options;
        self.is_trigger = options.is_trigger;
        self.start_static_contacts = options.start_static_contacts;
        self.world_drawing = options.world_drawing;
        self.trigger_events = options.trigger_events;
        self.surface = definition.surface_material();
        self.defined_surface = true;
        self.mover_data = mover::ShapeMoverData2D {
            push_limit: options.mover_push_limit, clip_velocity: options.mover_clip_velocity,
        };
        self.callbacks = contact_callbacks::ShapeContactFlags2D {
            filter: options.contact_filter_callbacks,
            pre_solve: options.pre_solve_callbacks,
        };
        self.contact_filter = options.contact_filter;
        self.categories = options.contact_filter.categories;
        self.accepted_queries = options.contact_filter.contacts;
        self.event_flags = fixture_contacts::FixtureEventFlags2D {
            contact: definition.contact_events, hit: definition.hit_events,
        };
    }
}

impl PhysicsWorld2D {
    fn insert_fixture(&mut self, body: PhysicsBodyHandle, geometry: geometry::PhysicsGeometry2D, density: f32, start_mass_update: bool) -> Result<PhysicsShapeHandle> {
        let entity = body.entity;
        let slot = self.next_shape;
        self.next_shape = slot
            .checked_add(1)
            .ok_or_else(|| anyhow::anyhow!("Shape IDs exhausted"))?;
        if self.world.get::<&CompoundCollider2D>(entity).is_err() {
            self.world
                .insert_one(entity, CompoundCollider2D::default())?;
        }
        self.world
            .get::<&mut CompoundCollider2D>(entity)?
            .fixtures
            .insert(
                slot,
                Fixture2D {
                    chain_neighbors: None,
                    order_index: self.vacant_shape_indices.pop().unwrap_or(slot),
                    is_trigger: false,
                    trigger_events: false,
                    surface: self.default_shape.surface_material(),
                    defined_surface: false,
                    mover_data: Default::default(),
                    callbacks: Default::default(),
                    sweep_world: None,
                    rejected_slots: None,
                    trigger_target: None,
                    filter_policy: self.contact_filter_policy,
                    contact_filter: super::mask::ShapeContactFilter2D::new(PhysicsMask(1), PhysicsMask(u64::MAX), 0),
                    start_mass_update,
                    start_static_contacts: true,
                    world_drawing: true,
                    event_flags: Default::default(),
                    geometry,
                    density,
                    categories: PhysicsMask(1),
                    accepted_queries: PhysicsMask(u64::MAX),
                },
            );
        Ok(PhysicsShapeHandle { body, slot })
    }
    pub fn shapes(&self, body: PhysicsBodyHandle) -> Result<Vec<PhysicsShapeHandle>> {
        let entity = self.entity(body)?;
        Ok(self
            .world
            .get::<&CompoundCollider2D>(entity)
            .map(|c| {
                c.fixtures
                    .keys()
                    .map(|&slot| PhysicsShapeHandle { body, slot })
                    .collect()
            })
            .unwrap_or_default())
    }
    /// Enumerates live managed shapes in attachment order, newest first.
    pub fn shapes_in<A: allocator_api2::alloc::Allocator>(
        &self, body: PhysicsBodyHandle, allocator: A,
    ) -> Result<allocator_api2::vec::Vec<PhysicsShapeHandle, A>> {
        let entity = self.entity(body)?;
        let mut result = allocator_api2::vec::Vec::new_in(allocator);
        if let Ok(compound) = self.world.get::<&CompoundCollider2D>(entity) {
            result.extend(compound.fixtures.keys().rev().map(|&slot| PhysicsShapeHandle { body, slot }));
        }
        Ok(result)
    }
    fn fixture(&self, h: PhysicsShapeHandle) -> Result<Fixture2D> {
        self.world
            .get::<&CompoundCollider2D>(self.entity(h.body)?)?
            .fixtures
            .get(&h.slot)
            .cloned()
            .ok_or_else(|| anyhow::anyhow!("Stale shape handle"))
    }
    pub fn destroy_shape(&mut self, h: PhysicsShapeHandle) -> Result<()> {
        let update = self.world.get::<&BodyIntegration2D>(self.entity(h.body)?).is_ok();
        self.destroy_shape_with_key(h,update,0)
    }
    pub fn shape_starts_static_contacts(&self, shape: PhysicsShapeHandle) -> Result<bool> {
        Ok(self.fixture(shape)?.start_static_contacts)
    }
    pub fn shape_world_drawing(&self, shape: PhysicsShapeHandle) -> Result<bool> {
        Ok(self.fixture(shape)?.world_drawing)
    }
    pub fn set_shape_world_drawing(&mut self, shape: PhysicsShapeHandle, visible: bool) -> Result<()> {
        self.world.get::<&mut CompoundCollider2D>(self.entity(shape.body)?)?
            .fixtures.get_mut(&shape.slot).context("Stale shape handle")?.world_drawing = visible;
        Ok(())
    }
    pub fn shape_starts_mass_update(&self, shape: PhysicsShapeHandle) -> Result<bool> {
        Ok(self.fixture(shape)?.start_mass_update)
    }

    pub fn destroy_shape_with_mass_update(&mut self, h: PhysicsShapeHandle, update_mass: bool) -> Result<()> {
        self.destroy_shape_with_key(h, update_mass, 0)
    }

    pub fn destroy_shape_with_key(&mut self, h: PhysicsShapeHandle, update_mass: bool, key: i32) -> Result<()> {
        ensure!(!self.chains.is_segment(h),"Remove chain segments through their owning chain");
        ensure!(self.numeric_key_matches(OwnedPhysicsObject::Shape(h),key),"Incorrect owner key");
        self.remove_shape_and_update(h, update_mass)
    }

    pub(super) fn remove_shape(&mut self, h: PhysicsShapeHandle) -> Result<()> {
        let update = self.world.get::<&BodyIntegration2D>(self.entity(h.body)?).is_ok();
        self.remove_shape_and_update(h, update)
    }

    fn remove_shape_and_update(&mut self, h: PhysicsShapeHandle, update_mass: bool) -> Result<()> {
        let mut c = self
            .world
            .get::<&mut CompoundCollider2D>(self.entity(h.body)?)?;
        let removed = c.fixtures.remove(&h.slot).context("Stale shape handle")?;
        drop(c);
        if update_mass {
            if let Err(error) = self.apply_mass_from_shapes(h.body) {
                self.world.get::<&mut CompoundCollider2D>(h.body.entity)?.fixtures.insert(h.slot,removed);
                return Err(error);
            }
        }
        self.vacant_shape_indices.push(removed.order_index);
        if removed.is_trigger { self.fixture_contacts.remove_sensor(h); }
        self.contact_cache.forget(h.body.entity);
        self.retire_fixture_contacts(|slot| slot == h.slot);
        self.chains.remove_shape(h);
        self.forget_owner(OwnedPhysicsObject::Shape(h));
        Ok(())
    }
    pub fn destroy_shapes(&mut self, handles: &[PhysicsShapeHandle]) -> Result<()> {
        let mut unique = std::collections::HashSet::new();
        for &h in handles {
            ensure!(self.numeric_key_matches(OwnedPhysicsObject::Shape(h),0),"Incorrect owner key");
            self.fixture(h)?;
            ensure!(!self.chains.is_segment(h),"Remove chain segments through their owning chain");
            unique.insert(h);
        }
        for h in unique {
            self.destroy_shape(h)?;
        }
        Ok(())
    }
    pub fn shape_geometry(&self, h: PhysicsShapeHandle) -> Result<geometry::PhysicsGeometry2D> {
        Ok(self.fixture(h)?.geometry.transformed(self.pose(h.body)?))
    }
    pub fn density(&self, h: PhysicsShapeHandle) -> Result<f32> {
        let colliders = self.world.get::<&CompoundCollider2D>(self.entity(h.body)?)?;
        Ok(colliders.fixtures.get(&h.slot).context("Stale shape handle")?.density)
    }
    pub fn set_density(&mut self, h: PhysicsShapeHandle, density: f32) -> Result<()> {
        ensure!(
            density.is_finite() && density >= 0.,
            "Invalid shape density"
        );
        let e = self.entity(h.body)?;
        let mut c = self.world.get::<&mut CompoundCollider2D>(e)?;
        c.fixtures
            .get_mut(&h.slot)
            .ok_or_else(|| anyhow::anyhow!("Stale shape handle"))?
            .density = density;
        Ok(())
    }
    /// Optionally updates mass, center of mass and inertia from all managed fixtures.
    pub fn set_density_with_mass_update(
        &mut self, shape: PhysicsShapeHandle, density: f32, update_body_mass: bool,
    ) -> Result<()> {
        if !update_body_mass {
            return self.set_density(shape, density);
        }
        let previous = self.density(shape)?;
        if density == previous { return Ok(()); }
        self.set_density(shape, density)?;
        if let Err(error) = self.apply_mass_from_shapes(shape.body) {
            self.set_density(shape, previous)?;
            return Err(error);
        }
        Ok(())
    }

    /// Tests one managed shape in world coordinates, independently of sibling fixtures.
    pub fn shape_overlap_point(&self, shape: PhysicsShapeHandle, point: Vec2) -> Result<bool> {
        let pose = self.pose(shape.body)?;
        let local = Vec2::from_angle(-pose.radians).rotate(point - pose.position);
        let colliders = self.world.get::<&CompoundCollider2D>(self.entity(shape.body)?)?;
        let geometry = &colliders.fixtures.get(&shape.slot).context("Stale shape handle")?.geometry;
        Ok(geometry.contains_closed_point(local))
    }
    pub fn set_mass_frame(&mut self,h:PhysicsBodyHandle,mass:f32,local_center:Vec2,inertia_at_center:f32)->Result<()> {
        ensure!(mass.is_finite() && mass>=0. && local_center.is_finite() && inertia_at_center.is_finite() && inertia_at_center>=0. && (mass>0. || inertia_at_center==0.),"Invalid body mass frame");
        let entity=self.entity(h)?;
        let frame=BodyMassFrame2D{local_center,inertia_per_mass:if mass>0. {inertia_at_center/mass} else {0.}};
        ensure!(frame.inertia_per_mass.is_finite() && frame.inertia_per_mass>=0.,"Invalid inertia ratio");
        let previous=world_center_of_mass(&self.world,entity)?;
        let transform=*self.world.get::<&Transform>(entity)?;
        let offset=frame.world_center(&transform)-previous;
        let (velocity,angular)=self.velocity(h)?;
        let next=velocity+offset.perp()*angular;
        ensure!(next.is_finite(),"Invalid center velocity");
        self.world.insert_one(entity,frame)?;
        self.world.get::<&mut Velocity>(entity)?.0=next;
        self.world.get::<&mut Rigidbody2D>(entity)?.mass=mass;
        Ok(())
    }
    /// All managed fixture hits, including multiple hits on a single body.
    pub fn raycast_shapes(
        &self,
        origin: Vec2,
        direction: Vec2,
        length: f32,
    ) -> Vec<(PhysicsShapeHandle, f32, Vec2)> {
        let mut hits = Vec::new();
        for (entity, (t, c)) in self
            .world
            .query::<(&Transform, &CompoundCollider2D)>().without::<&bounds::DisabledBody>()
            .iter()
        {
            let pose = PhysicsPose2D {
                position: t.position.truncate(),
                radians: t.rotation.to_euler(glam::EulerRot::XYZ).2,
            };
            for (&slot, f) in &c.fixtures {
                if let Some((at, n)) = f
                    .geometry
                    .transformed(pose)
                    .raycast(origin, direction, length)
                {
                    hits.push((
                        PhysicsShapeHandle {
                            body: PhysicsBodyHandle {
                                world: self.id,
                                entity,
                            },
                            slot,
                        },
                        at,
                        n,
                    ));
                }
            }
        }
        hits.sort_by(|a, b| a.1.total_cmp(&b.1).then(a.0.slot.cmp(&b.0.slot)));
        hits
    }

    pub fn create_shapes(
        &mut self,
        body: PhysicsBodyHandle,
        defs: &[(geometry::PhysicsGeometry2D, f32)],
    ) -> Result<Vec<PhysicsShapeHandle>> {
        let update = self.world.get::<&BodyIntegration2D>(self.entity(body)?).is_ok();
        Ok(self.create_shapes_in(body,defs,update,allocator_api2::alloc::Global)?.into_iter().collect())
    }

    /// The batch is visible only after every fixture and the optional combined mass are valid.
    pub fn create_shapes_in<A: allocator_api2::alloc::Allocator>(
        &mut self, body: PhysicsBodyHandle, defs: &[(geometry::PhysicsGeometry2D,f32)],
        start_mass_update: bool, allocator: A,
    ) -> Result<allocator_api2::vec::Vec<PhysicsShapeHandle,A>> {
        self.create_shape_entries(body, defs.iter().map(|(g, d)| (g, *d)), start_mass_update, allocator)
    }

    fn create_shape_entries<'a, A: allocator_api2::alloc::Allocator>(
        &mut self, body: PhysicsBodyHandle,
        defs: impl ExactSizeIterator<Item = (&'a geometry::PhysicsGeometry2D, f32)> + Clone,
        start_mass_update: bool, allocator: A,
    ) -> Result<allocator_api2::vec::Vec<PhysicsShapeHandle,A>> {
        let entity=self.entity(body)?;
        ensure!(self.next_shape.checked_add(defs.len() as u64).is_some(),"Too many shapes");
        for (g,d) in defs.clone() {g.mass_configuration(d)?;}
        let mut handles=allocator_api2::vec::Vec::new_in(allocator);
        handles.try_reserve_exact(defs.len()).map_err(|_| anyhow::anyhow!("Cannot allocate shape handles"))?;
        for (g,d) in defs { handles.push(self.insert_fixture(body,g.clone(),d,start_mass_update)?); }
        if start_mass_update && !handles.is_empty() {
            if let Err(error)=self.apply_mass_from_shapes(body) {
                let mut compound=self.world.get::<&mut CompoundCollider2D>(entity)?;
                for h in handles.iter().rev() {
                    if let Some(f) = compound.fixtures.remove(&h.slot) {
                        self.vacant_shape_indices.push(f.order_index);
                    }
                }
                return Err(error);
            }
        }
        Ok(handles)
    }
    pub fn shape_distance(&self, a: PhysicsShapeHandle, b: PhysicsShapeHandle) -> Result<f32> {
        Ok(self
            .shape_geometry(a)?
            .convex()
            .separation(&self.shape_geometry(b)?.convex())
            .1)
    }
    /// Replaces the convenience circle component. Managed fixtures are independent.
    pub fn set_circle(&mut self, h: PhysicsBodyHandle, center: Vec2, radius: f32) -> Result<()> {
        ensure!(
            center.is_finite() && radius.is_finite() && radius > 0.,
            "Invalid circle"
        );
        self.replace_mass_collider(h, CircleCollider2D {radius,offset:center}, ColliderKind2D::Circle)
    }
    pub fn set_box(&mut self, h: PhysicsBodyHandle, half: Vec2) -> Result<()> {
        ensure!(half.is_finite() && half.min_element() > 0., "Invalid box");
        self.replace_mass_collider(h, Collider2D { half_extents:half }, ColliderKind2D::Box)
    }
    pub fn set_polygon(&mut self, h: PhysicsBodyHandle, p: PolygonCollider2D) -> Result<()> {
        p.validate()?;
        self.replace_mass_collider(h, p, ColliderKind2D::Polygon)
    }
    fn replace_mass_collider<T: hecs::Component + Clone>(&mut self, h:PhysicsBodyHandle, shape:T, kind:ColliderKind2D) -> Result<()> {
        let e = self.entity(h)?;
        let previous = self.world.get::<&T>(e).ok().map(|old| (*old).clone());
        self.world.insert_one(e,shape)?;
        if let Err(error) = self.refresh_defined_mass(h) {
            if let Some(old) = previous { self.world.insert_one(e,old)?; } else { self.world.remove_one::<T>(e)?; }
            return Err(error);
        }
        self.invalidate_bounds_component(e,kind);
        Ok(())
    }
    pub fn pose(&self, h: PhysicsBodyHandle) -> Result<PhysicsPose2D> {
        let t = self.world.get::<&Transform>(self.entity(h)?)?;
        Ok(PhysicsPose2D {
            position: t.position.truncate(),
            radians: t.rotation.to_euler(glam::EulerRot::XYZ).2,
        })
    }
    pub fn set_pose(&mut self, h: PhysicsBodyHandle, pose: PhysicsPose2D) -> Result<()> {
        ensure!(
            pose.position.is_finite() && pose.radians.is_finite(),
            "Invalid pose"
        );
        let e = self.entity(h)?;
        let mut t = self.world.get::<&mut Transform>(e)?;
        t.position = pose.position.extend(t.position.z);
        t.rotation = glam::Quat::from_rotation_z(pose.radians);
        drop(t);
        if self.body_enabled(h)? { self.world.get::<&mut BodySleep2D>(e)?.wake(); }
        self.reset_pose_bounds(e);
        Ok(())
    }
    pub fn velocity(&self, h: PhysicsBodyHandle) -> Result<(Vec2, f32)> {
        let e = self.entity(h)?;
        Ok((
            self.world.get::<&Velocity>(e)?.0,
            self.world.get::<&AngularVelocity2D>(e)?.0,
        ))
    }
    pub fn set_velocity(&mut self, h: PhysicsBodyHandle, linear: Vec2, angular: f32) -> Result<()> {
        ensure!(
            linear.is_finite() && angular.is_finite(),
            "Invalid velocity"
        );
        let e = self.entity(h)?;
        if self.world.entity(e)?.has::<bounds::DisabledBody>() { return Ok(()); }
        self.world.get::<&mut Velocity>(e)?.0 = linear;
        self.world.get::<&mut AngularVelocity2D>(e)?.0 = angular;
        self.world.get::<&mut BodySleep2D>(e)?.wake();
        Ok(())
    }
    pub fn apply_force(
        &mut self,
        h: PhysicsBodyHandle,
        force: Vec2,
        position: Option<Vec2>,
        mode: ForceMode2D,
    ) -> Result<()> {
        let e = self.entity(h)?;
        if self.world.entity(e)?.has::<bounds::DisabledBody>() { return Ok(()); }
        if let Some(p) = position {
            add_force_at_position(&mut self.world, e, force, p, mode)
        } else {
            add_force(&mut self.world, e, force, mode)
        }
    }
    pub fn apply_torque(
        &mut self,
        h: PhysicsBodyHandle,
        torque: f32,
        mode: ForceMode2D,
    ) -> Result<()> {
        let e = self.entity(h)?;
        if self.world.entity(e)?.has::<bounds::DisabledBody>() { return Ok(()); }
        add_torque(&mut self.world, e, torque, mode)
    }
    pub fn world_point(&self,body:PhysicsBodyHandle,local:Vec2)->Result<Vec2>{Ok(self.pose(body)?.point(local))}
    pub fn local_point(&self,body:PhysicsBodyHandle,world:Vec2)->Result<Vec2>{Ok(self.pose(body)?.inverse().point(world))}
    pub fn world_vector(&self,body:PhysicsBodyHandle,local:Vec2)->Result<Vec2>{Ok(self.pose(body)?.vector(local))}
    pub fn local_vector(&self,body:PhysicsBodyHandle,world:Vec2)->Result<Vec2>{Ok(self.pose(body)?.inverse().vector(world))}
    pub fn point_velocity(&self, h: PhysicsBodyHandle, p: Vec2) -> Result<Vec2> {
        super::point_velocity(&self.world, self.entity(h)?, p)
    }
    pub fn local_point_velocity(&self, h: PhysicsBodyHandle, local: Vec2) -> Result<Vec2> {
        self.point_velocity(h, self.pose(h)?.point(local))
    }
    pub fn poses(&self, handles: &[PhysicsBodyHandle]) -> Result<Vec<PhysicsPose2D>> {
        handles.iter().map(|&h| self.pose(h)).collect()
    }
    pub fn velocities(&self, handles: &[PhysicsBodyHandle]) -> Result<Vec<(Vec2, f32)>> {
        handles.iter().map(|&h| self.velocity(h)).collect()
    }
    pub fn set_poses(&mut self, values: &[(PhysicsBodyHandle, PhysicsPose2D)]) -> Result<()> {
        for &(h, p) in values {
            self.entity(h)?;
            ensure!(
                p.position.is_finite() && p.radians.is_finite(),
                "Invalid body pose"
            );
        }
        for &(h, p) in values {
            self.set_pose(h, p)?;
        }
        Ok(())
    }
    pub fn set_velocities(&mut self, values: &[(PhysicsBodyHandle, Vec2, f32)]) -> Result<()> {
        for &(h, v, w) in values {
            self.entity(h)?;
            ensure!(v.is_finite() && w.is_finite(), "Invalid body velocity");
        }
        for &(h, v, w) in values {
            self.set_velocity(h, v, w)?;
        }
        Ok(())
    }
    pub fn create_joint(
        &mut self,
        body: PhysicsBodyHandle,
        target: Option<PhysicsBodyHandle>,
        kind: crate::motion::JointKind,
        mut config: crate::motion::Joint2D,
    ) -> Result<PhysicsJointHandle> {
        use crate::motion::{MotionRule, MotionRules};
        let e = self.entity(body)?;
        ensure!(target != Some(body) && config.valid(), "Invalid joint");
        config.target = if let Some(h) = target {
            format!("body-{}", self.entity(h)?.to_bits())
        } else {
            String::new()
        };
        let slot = self.next_joint;
        self.next_joint = slot
            .checked_add(1)
            .ok_or_else(|| anyhow::anyhow!("Joint IDs exhausted"))?;
        if kind == crate::motion::JointKind::Ignore {
            let other = self.entity(
                target.ok_or_else(|| anyhow::anyhow!("An ignore joint needs a second body"))?,
            )?;
            policy::ignore_collision(&mut self.world, e, other, true)?;
            self.ignored_joints.insert(
                PhysicsJointHandle { body, slot },
                (e.min(other), e.max(other)),
            );
        }
        if self.world.get::<&MotionRules>(e).is_err() {
            self.world.insert_one(e, MotionRules(Vec::new()))?;
        }
        self.world
            .get::<&mut MotionRules>(e)?
            .0
            .push(MotionRule::ManagedJoint(slot, kind, config, None));
        let handle = PhysicsJointHandle { body, slot };
        self.joint_slots.insert(handle);
        Ok(handle)
    }
    pub fn joint(
        &self,
        h: PhysicsJointHandle,
    ) -> Result<(crate::motion::JointKind, crate::motion::Joint2D)> {
        let rules = self
            .world
            .get::<&crate::motion::MotionRules>(self.entity(h.body)?)?;
        rules
            .0
            .iter()
            .find_map(|r| match r {
                crate::motion::MotionRule::ManagedJoint(slot, kind, c, _) if *slot == h.slot => {
                    Some((*kind, c.clone()))
                }
                _ => None,
            })
            .ok_or_else(|| anyhow::anyhow!("Stale joint handle"))
    }
    fn release_ignore_joint(&mut self, h: PhysicsJointHandle) -> Result<()> {
        if let Some(pair) = self.ignored_joints.remove(&h) {
            if !self.ignored_joints.values().any(|&v| v == pair) {
                policy::ignore_collision(&mut self.world, pair.0, pair.1, false)?;
            }
        }
        Ok(())
    }
    pub fn destroy_joint(&mut self, h: PhysicsJointHandle) -> Result<()> {
        ensure!(self.numeric_key_matches(OwnedPhysicsObject::Joint(h),0),"Incorrect owner key");
        self.remove_joint(h)
    }
    pub(super) fn remove_joint(&mut self, h: PhysicsJointHandle) -> Result<()> {
        self.joint(h)?;
        self.release_ignore_joint(h)?;
        let mut rules = self
            .world
            .get::<&mut crate::motion::MotionRules>(self.entity(h.body)?)?;
        rules.0.retain(
            |r| !matches!(r,crate::motion::MotionRule::ManagedJoint(slot,_,_, _) if *slot==h.slot),
        );
        drop(rules);
        self.joint_slots.remove(h.slot);
        self.forget_owner(OwnedPhysicsObject::Joint(h));
        Ok(())
    }
    pub fn destroy_joints(&mut self, handles: &[PhysicsJointHandle]) -> Result<()> {
        let mut unique = std::collections::HashSet::new();
        for &h in handles {
            ensure!(self.numeric_key_matches(OwnedPhysicsObject::Joint(h),0),"Incorrect owner key");
            self.joint(h)?;
            unique.insert(h);
        }
        for h in unique {
            self.destroy_joint(h)?;
        }
        Ok(())
    }
    pub fn wake_joint_bodies(&mut self, h: PhysicsJointHandle) -> Result<()> {
        let (_, c) = self.joint(h)?;
        self.world
            .get::<&mut BodySleep2D>(self.entity(h.body)?)?
            .wake();
        if !c.target.is_empty() {
            for (_, (name, sleep)) in self.world.query_mut::<(&String, &mut BodySleep2D)>() {
                if *name == c.target {
                    sleep.wake();
                    break;
                }
            }
        }
        Ok(())
    }
    pub fn clear_forces(&mut self, h: PhysicsBodyHandle) -> Result<()> {
        let e = self.entity(h)?;
        let _ = self.world.remove_one::<PendingForce2D>(e);
        super::forces::clear_torque(&mut self.world, e);
        Ok(())
    }
    pub fn bounds(&self, h: PhysicsBodyHandle) -> Result<Option<super::geometry::PhysicsBounds2D>> {
        Ok(self.query().bounds(self.entity(h)?))
    }
    pub fn distance(&self, a: PhysicsBodyHandle, b: PhysicsBodyHandle) -> Result<Option<f32>> {
        Ok(self
            .query()
            .signed_distance(self.entity(a)?, self.entity(b)?))
    }
    pub fn set_trigger(&mut self, handle: PhysicsBodyHandle, trigger: bool) -> Result<()> {
        let entity = self.entity(handle)?;
        if trigger {
            self.world.insert_one(entity, TriggerZone2D)?;
        } else {
            let _ = self.world.remove_one::<TriggerZone2D>(entity);
        }
        Ok(())
    }
    pub fn set_listeners(
        &mut self,
        body: PhysicsBodyHandle,
        listeners: super::callbacks::PhysicsListeners2D,
    ) -> Result<()> {
        self.world.insert_one(self.entity(body)?, listeners)?;
        Ok(())
    }
    /// Registered bodies involved in the most recent contact events, including exits.
    pub fn contact_callback_targets(&self) -> Vec<PhysicsBodyHandle> {
        self.callback_targets(
            self.contact_events()
                .iter()
                .flat_map(|event| [event.first, event.second]),
        )
    }
    pub fn trigger_callback_targets(&self) -> Vec<PhysicsBodyHandle> {
        self.callback_targets(
            self.trigger_events()
                .iter()
                .flat_map(|event| [event.trigger, event.other])
                .chain(self.triggers.stays().iter().flat_map(|&(a, b)| [a, b])),
        )
    }
    fn callback_targets(&self, entities: impl Iterator<Item = Entity>) -> Vec<PhysicsBodyHandle> {
        entities
            .filter(|&e| {
                self.world
                    .get::<&super::callbacks::PhysicsListeners2D>(e)
                    .is_ok()
            })
            .collect::<std::collections::BTreeSet<_>>()
            .into_iter()
            .filter_map(|e| self.handle(e))
            .collect()
    }
    pub fn contact_events(&self) -> &[CollisionEvent2D] {
        self.collisions.events()
    }
    pub fn trigger_events(&self) -> &[TriggerEvent2D] {
        self.triggers.events()
    }
    pub fn contacts(&self, h: PhysicsBodyHandle) -> Result<Vec<CollisionEvent2D>> {
        let e = self.entity(h)?;
        Ok(self
            .contact_events()
            .iter()
            .filter(|c| c.kind != CollisionEventKind2D::Exit && (c.first == e || c.second == e))
            .copied()
            .collect())
    }

    pub fn body_contact_recycling_allowed(&self, body: PhysicsBodyHandle) -> Result<bool> {
        Ok(contacts::body_allows(&self.world, self.entity(body)?))
    }
    pub fn set_body_contact_recycling_allowed(&mut self, body: PhysicsBodyHandle, allowed: bool) -> Result<()> {
        self.world.insert_one(self.entity(body)?, contacts::RecyclingOverride(allowed))?;
        Ok(())
    }

    pub fn contact_recycle_distance(&self) -> f32 { self.contact_cache.distance }
    pub fn set_contact_recycle_distance(&mut self, distance: f32) -> Result<()> {
        ensure!(distance.is_finite() && distance >= 0., "Invalid contact recycle distance");
        self.contact_cache.distance = distance;
        Ok(())
    }

    pub fn step(&mut self, dt: f32) {
        if !dt.is_finite() || dt <= 0. {
            return;
        }
        self.advance(dt,1);
    }

    fn advance(&mut self,dt:f32,substeps:u32) {
        self.invalidate_transform_tweens();
        self.contact_cache.begin();
        self.emit(events::WorldEvent2D::BeforeStep(dt));
        let started = std::time::Instant::now();
        let previous = self.snapshot_body_poses();
        let hit_velocities = self.hit_velocities();
        // The ECS solver also builds fresh proxies for integration and CCD.
        // Snapshot the world's current policy for all pieces of a compound.
        for (_, compound) in self.world.query_mut::<&mut CompoundCollider2D>() {
            for fixture in compound.fixtures.values_mut() {
                fixture.filter_policy = self.contact_filter_policy;
                fixture.rejected_slots = None;
                fixture.sweep_world = (self.contact_filter_callbacks || self.pre_solve_callbacks)
                    .then_some((self.id, contact_callbacks::ShapeContactFlags2D {
                        filter: self.contact_filter_callbacks && fixture.callbacks.filter,
                        pre_solve: self.pre_solve_callbacks && fixture.callbacks.pre_solve,
                    }));
            }
        }
        let mut touching = self.initial_fixture_contacts();
        // Keep the solver independent of broad-phase traversal order. The
        // latest fixtures on a compound body get the first velocity pass.
        touching.sort_by_key(|c|std::cmp::Reverse((c.first.slot.max(c.second.slot),c.first.slot.min(c.second.slot))));
        let h=dt/substeps as f32;
        let excluded = self.world.query::<&bounds::DisabledBody>().iter().map(|(e, _)| e).collect();
        let prepared = std::time::Instant::now();
        let (solved, contacts) = simulation_layers::with_excluded(&mut self.world, excluded, |world| {
            if self.continuous_allowed { self.triggers.begin_step(world); }
            if h>0. {
                contacts::start_fixture_step(world,&mut touching);
                let loads:Vec<_>=if substeps>1 {
                    world.query::<&Rigidbody2D>().iter().filter_map(|(e,_)|{
                        let (force,torque)=forces::pending_load(world,e);
                        (force!=Vec2::ZERO || torque!=0.).then_some((e,force,torque))
                    }).collect()
                } else {Vec::new()};
                for index in 0..substeps {
                    if index>0 {
                        contacts::next_fixture_substep(&mut touching);
                        for &(e,force,torque) in &loads {
                            forces::accumulate_load(world,e,force,torque).expect("live body with a finite load");
                        }
                    }
                    contacts::solve_speculative_fixtures(world, &mut touching, h, false, self.options.bounce_threshold,self.continuous_allowed);
                    step_bodies_with_options(world, h, self.gravity, self.continuous_allowed, Some(&mut self.contact_cache), &mut touching, &self.options);
                    contacts::solve_speculative_fixtures(world, &mut touching, h, true, self.options.bounce_threshold,self.continuous_allowed);
                }
            }
            let solved = std::time::Instant::now();
            self.collisions.update(world);
            let contacts = std::time::Instant::now();
            self.triggers.update(world);
            (solved, contacts)
        });
        self.capture_fixture_contacts(&hit_velocities, touching);
        if self.auto_contact_callbacks && self.callback_thread == std::thread::current().id() {
            self.send_contact_callbacks().expect("checked callback thread");
        }
        if self.auto_trigger_callbacks && self.callback_thread == std::thread::current().id() {
            self.send_trigger_callbacks().expect("checked callback thread");
        }
        let triggers = std::time::Instant::now();
        super::callbacks::dispatch(&self.world, &self.collisions, &self.triggers);
        self.record_capacity();
        if dt==0. {
            self.updates.clear();
            self.emit(events::WorldEvent2D::AfterStep(dt));
            return;
        }
        self.refresh_body_bounds(dt);
        self.finish_body_updates(previous);
        self.dispatch_transform_writes(transform_events::TransformWriteMode2D::Simulation);
        self.joint_slots.release_broken(&self.world);
        // Reactions contain the impulse of the last solver substep.
        self.capture_joint_thresholds(h);
        if self.auto_body_update_callbacks { self.send_body_update_callbacks(); }
        if self.auto_joint_threshold_callbacks { self.send_joint_threshold_callbacks(); }
        self.check_transform_changes();
        self.remove_dead_owners();
        let finished = std::time::Instant::now();
        self.profile = profile::WorldProfile2D {
            step: finished-started, prepare: prepared-started, solving: solved-prepared,
            contacts: contacts-solved, triggers: triggers-contacts, callbacks_and_updates: finished-triggers,
        };
        self.emit(events::WorldEvent2D::AfterStep(dt));
    }
    pub fn query(&self) -> PhysicsQuery2D {
        PhysicsQuery2D::scoped(&self.world, |w,e| w.get::<&bounds::DisabledBody>(e).is_err())
    }
    pub fn handle(&self, hit: Entity) -> Option<PhysicsBodyHandle> {
        self.world.contains(hit).then_some(PhysicsBodyHandle {
            world: self.id,
            entity: hit,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn ignore_joints_share_collision_suppression_until_last_removal() -> Result<()> {
        let mut w = PhysicsWorld2D::new();
        let a = w.create_body(Default::default(), Default::default())?;
        let b = w.create_body(Default::default(), Default::default())?;
        let j = w.create_joint(
            a,
            Some(b),
            crate::motion::JointKind::Ignore,
            Default::default(),
        )?;
        let k = w.create_joint(
            b,
            Some(a),
            crate::motion::JointKind::Ignore,
            Default::default(),
        )?;
        assert!(policy::is_collision_ignored(&w.world, a.entity, b.entity));
        w.destroy_joint(k)?;
        assert!(policy::is_collision_ignored(&w.world, a.entity, b.entity));
        w.destroy_joint(j)?;
        assert!(!policy::is_collision_ignored(&w.world, a.entity, b.entity));
        Ok(())
    }
    #[test]
    fn joints_move_dynamic_bodies_and_expire_with_the_target() -> Result<()> {
        let mut w = PhysicsWorld2D::new();
        let body = Rigidbody2D {
            gravity_scale: 0.,
            ..Default::default()
        };
        let a = w.create_body(body, PhysicsPose2D::default())?;
        let b = w.create_body(
            body,
            PhysicsPose2D {
                position: 4. * Vec2::X,
                radians: 0.,
            },
        )?;
        let j = w.create_joint(
            a,
            Some(b),
            crate::motion::JointKind::Distance,
            crate::motion::Joint2D {
                distance: 2.,
                ..Default::default()
            },
        )?;
        w.step(0.1);
        assert!(w.velocity(a)?.0.x > 0.);
        assert_eq!(w.joints(), [j]);
        w.destroy_bodies(&[b])?;
        assert!(w.joints().is_empty());
        Ok(())
    }
    #[test]
    fn multiple_fixture_handles_share_a_body_but_return_independent_hits() -> Result<()> {
        let mut w = PhysicsWorld2D::new();
        let body = w.create_body(Rigidbody2D::default(), PhysicsPose2D::default())?;
        let a = w.create_shape(
            body,
            geometry::PhysicsGeometry2D::circle(Vec2::ZERO, 0.5)?,
            1.,
        )?;
        let b = w.create_shape(
            body,
            geometry::PhysicsGeometry2D::circle(Vec2::X * 2., 0.5)?,
            2.,
        )?;
        w.apply_mass_from_shapes(body)?;
        assert_eq!(
            w.raycast_shapes(-2. * Vec2::X, Vec2::X, 10.)
                .iter()
                .map(|h| h.0)
                .collect::<Vec<_>>(),
            [a, b]
        );
        assert_eq!(
            w.query()
                .overlap_point(Vec2::ZERO, PhysicsFilter2D::default())
                .len(),
            1
        );
        w.destroy_shape(a)?;
        assert!(w.density(a).is_err());
        assert_eq!(w.shapes(body)?, [b]);
        Ok(())
    }

    #[test]
    fn body_shapes_use_caller_storage_and_report_bounds_at_the_body_origin_when_empty() -> Result<()> {
        use geometry::{PhysicsBounds2D, PhysicsGeometry2D};
        let mut world = PhysicsWorld2D::new();
        let origin = Vec2::new(3., -2.);
        let body = world.create_body(Default::default(), PhysicsPose2D::at(origin))?;
        let label = crate::memory::MemoryLabel::new("body shapes");
        assert!(world.shapes_in(body, &label)?.is_empty());
        assert_eq!(label.reserved_bytes(), 0);
        assert_eq!(world.body_aabb(body)?, PhysicsBounds2D::new(origin, origin));
        let a = world.create_shape(body, PhysicsGeometry2D::circle(Vec2::X, 1.)?, 1.)?;
        let c = world.create_shape(body, PhysicsGeometry2D::circle(Vec2::new(-4., 3.), 0.5)?, 1.)?;
        let e = world.create_shape(body, PhysicsGeometry2D::segment(Vec2::ZERO, Vec2::Y)?, 1.)?;
        let shapes = world.shapes_in(body, &label)?;
        assert_eq!(shapes.as_slice(), [e, c, a]);
        assert_eq!(label.reserved_bytes(), shapes.capacity() * std::mem::size_of::<PhysicsShapeHandle>());
        let bounds = world.body_aabb(body)?;
        assert!(bounds.min.abs_diff_eq(Vec2::new(-1.52, -3.02), 1e-5));
        assert!(bounds.max.abs_diff_eq(Vec2::new(5.02, 1.52), 1e-5));
        world.destroy_shape(c)?;
        let f = world.create_shape(body, PhysicsGeometry2D::circle(Vec2::ZERO, 0.1)?, 1.)?;
        assert_eq!(world.shapes_in(body, &label)?.as_slice(), [f, e, a]);
        assert_eq!(shapes.as_slice(), [e, c, a]);
        drop(shapes);
        assert_eq!(label.reserved_bytes(), 0);
        Ok(())
    }
    #[test]
    fn shape_point_queries_and_density_updates_use_the_selected_fixture() -> Result<()> {
        let mut world = PhysicsWorld2D::new();
        let pose = PhysicsPose2D { position: Vec2::new(3., -2.), radians: 0.6 };
        let body = world.create_body(Rigidbody2D::default(), pose)?;
        let circle = world.create_shape(body, geometry::PhysicsGeometry2D::circle(Vec2::X, 1.)?, 1.)?;
        let edge = world.create_shape(body, geometry::PhysicsGeometry2D::segment(-Vec2::X, Vec2::X)?, 1.)?;
        assert!(world.shape_overlap_point(circle, pose.point(Vec2::X))?);
        assert!(!world.shape_overlap_point(circle, pose.point(-Vec2::X))?);
        assert!(!world.shape_overlap_point(edge, pose.position)?);
        world.destroy_shape(edge)?;
        assert!(world.shape_overlap_point(edge, pose.position).is_err());
        world.set_density_with_mass_update(circle, 2., true)?;
        let mass = world.world.get::<&Rigidbody2D>(body.entity)?.mass;
        assert!((mass - 2. * std::f32::consts::PI).abs() < 1e-5);
        world.set_density_with_mass_update(circle, 3., false)?;
        assert_eq!(world.density(circle)?, 3.);
        assert_eq!(world.world.get::<&Rigidbody2D>(body.entity)?.mass, mass);
        world.set_density_with_mass_update(circle, 0., true)?;
        assert_eq!(world.density(circle)?, 0.);
        assert_eq!(world.body_mass_configuration(body)?.mass, 0.);
        Ok(())
    }
    #[test]
    fn world_scopes_handles_and_batch_operations_are_atomic() -> Result<()> {
        let mut a = PhysicsWorld2D::new();
        let mut b = PhysicsWorld2D::new();
        let body = Rigidbody2D {
            gravity_scale: 0.,
            ..Default::default()
        };
        let e = a.create_body(body, PhysicsPose2D::default())?;
        let foreign = b.create_body(body, PhysicsPose2D::default())?;
        assert!(a.destroy_bodies(&[e, foreign]).is_err());
        assert!(a.contains(e));
        a.set_circle(e, Vec2::ZERO, 1.)?;
        a.apply_force(e, Vec2::X, None, ForceMode2D::Impulse)?;
        a.step(1.);
        assert_eq!(a.pose(e)?.position, Vec2::X);
        let hit = a.query().overlap_point(Vec2::X, PhysicsFilter2D::default())[0];
        assert_eq!(a.handle(hit), Some(e));
        a.reset();
        assert!(!a.contains(e));
        Ok(())
    }
}
