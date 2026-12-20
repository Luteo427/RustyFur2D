use super::*;

/// A world-scoped identity. Reusing the slot starts a new generation.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct PhysicsContactId2D {
    world: u64,
    pub index: usize,
    pub generation: u64,
    created: u64,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FixtureContact2D {
    pub id: PhysicsContactId2D,
    pub first: PhysicsShapeHandle,
    pub second: PhysicsShapeHandle,
    pub manifold: ContactManifold2D,
    pub details: geometry::GeometryManifold2D,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct FixtureEventFlags2D {
    pub contact: bool,
    pub hit: bool,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FixtureHit2D {
    pub contact: FixtureContact2D,
    pub point: Vec2,
    pub approach_speed: f32,
}

type MotionSnapshot = std::collections::HashMap<Entity, (Vec2, Vec2, f32)>;
#[derive(Default)]
pub(super) struct FixtureContacts2D {
    pub(super) sensor_order: Vec<PhysicsShapeHandle>,
    removed_sensors: Vec<PhysicsShapeHandle>,
    pub(super) proxy_history: std::collections::HashMap<u64, touching_fixtures::ProxyHistory>,
    pub(super) references: std::collections::HashMap<(u64,u64), touching_fixtures::ContactReference>,
    generations: Vec<u64>,
    free: Vec<usize>,
    retired: Vec<FixtureContact2D>,
    serial: u64,
    contact_events: Vec<(CollisionEventKind2D, FixtureContact2D)>,
    hits: Vec<FixtureHit2D>,
    pub(super) contacts: Vec<FixtureContact2D>,
    visitors: Vec<(PhysicsShapeHandle, PhysicsShapeHandle)>,
    pub(super) trigger_begins: Vec<trigger_callbacks::ShapeTriggerEvent2D>,
    pub(super) trigger_ends: Vec<trigger_callbacks::ShapeTriggerEvent2D>,
}

fn shape_pair(a: PhysicsShapeHandle, b: PhysicsShapeHandle) -> (u64, u64) {
    (a.slot.min(b.slot), a.slot.max(b.slot))
}

impl FixtureContacts2D {
    pub(super) fn remove_sensor(&mut self, shape: PhysicsShapeHandle) {
        if let Some(i) = self.sensor_order.iter().position(|&s| s == shape) {
            self.sensor_order.swap_remove(i);
            self.removed_sensors.push(shape);
        }
    }
    fn allocate_id(&mut self, world: u64) -> PhysicsContactId2D {
        let index = self.free.pop().unwrap_or_else(|| {
            self.generations.push(0);
            self.generations.len()
        });
        let generation = &mut self.generations[index - 1];
        *generation += 1;
        self.serial += 1;
        PhysicsContactId2D { world, index, generation: *generation, created: self.serial }
    }
}

impl PhysicsWorld2D {
    pub(super) fn invalidate_fixture_ids(&mut self, body: PhysicsBodyHandle) {
        let slots: std::collections::HashSet<_> = self.shapes(body).unwrap_or_default().into_iter().map(|s| s.slot).collect();
        self.retire_fixture_contacts(|s| slots.contains(&s));
    }

    pub(super) fn retire_fixture_contacts(&mut self, removed: impl Fn(u64) -> bool) {
        let frame = &mut self.fixture_contacts;
        let start = frame.retired.len();
        frame.contacts.retain(|c| {
            if removed(c.first.slot) || removed(c.second.slot) {
                frame.retired.push(*c);
                false
            } else { true }
        });
        frame.retired[start..].sort_unstable_by_key(|c| std::cmp::Reverse(c.id.created));
        frame.free.extend(frame.retired[start..].iter().map(|c| c.id.index));
        frame.references.retain(|(a,b),_| !removed(*a) && !removed(*b));
    }
    pub fn shape_event_flags(&self, shape: PhysicsShapeHandle) -> Result<FixtureEventFlags2D> {
        self.world
            .get::<&CompoundCollider2D>(self.entity(shape.body)?)?
            .fixtures
            .get(&shape.slot)
            .map(|fixture| fixture.event_flags)
            .ok_or_else(|| anyhow::anyhow!("Stale fixture"))
    }
    pub fn set_shape_event_flags(
        &mut self,
        shape: PhysicsShapeHandle,
        flags: FixtureEventFlags2D,
    ) -> Result<()> {
        self.world
            .get::<&mut CompoundCollider2D>(self.entity(shape.body)?)?
            .fixtures
            .get_mut(&shape.slot)
            .ok_or_else(|| anyhow::anyhow!("Stale fixture"))?
            .event_flags = flags;
        Ok(())
    }
    fn edit_body_event_flags(
        &mut self,
        body: PhysicsBodyHandle,
        edit: impl Fn(&mut FixtureEventFlags2D),
    ) -> Result<()> {
        let entity = self.entity(body)?;
        if let Ok(mut compound) = self.world.get::<&mut CompoundCollider2D>(entity) {
            for fixture in compound.fixtures.values_mut() {
                edit(&mut fixture.event_flags);
            }
        }
        Ok(())
    }
    pub fn set_body_contact_events(
        &mut self,
        body: PhysicsBodyHandle,
        enabled: bool,
    ) -> Result<()> {
        self.edit_body_event_flags(body, |f| f.contact = enabled)
    }
    pub fn set_body_hit_events(&mut self, body: PhysicsBodyHandle, enabled: bool) -> Result<()> {
        self.edit_body_event_flags(body, |f| f.hit = enabled)
    }
    pub fn fixture_contact_events(&self) -> &[(CollisionEventKind2D, FixtureContact2D)] {
        &self.fixture_contacts.contact_events
    }
    pub fn fixture_hit_events(&self) -> &[FixtureHit2D] {
        &self.fixture_contacts.hits
    }

    pub(super) fn hit_velocities(&self) -> MotionSnapshot {
        if !self
            .world
            .query::<&CompoundCollider2D>()
            .iter()
            .any(|(_, c)| c.fixtures.values().any(|f| f.event_flags.hit))
        {
            return Default::default();
        }
        self.world
            .query::<(&Transform, &Velocity, &AngularVelocity2D)>()
            .iter()
            .map(|(e, (t, v, w))| (e, (world_center_of_mass(&self.world,e).unwrap_or(t.position.truncate()), v.0, w.0)))
            .collect()
    }
    /// Captures the witness geometry while the two body poses still represent this step.
    pub(super) fn capture_fixture_contacts(&mut self, velocities: &MotionSnapshot, touching: Vec<FixtureContact2D>) {
        let mut frame = std::mem::take(&mut self.fixture_contacts);
        let mut previous: std::collections::HashMap<_, _> = frame
            .contacts
            .drain(..)
            .map(|c| (shape_pair(c.first, c.second), c))
            .collect();
        frame.contact_events.clear();
        frame.hits.clear();
        let previous_visitors = std::mem::take(&mut frame.visitors);
        let visit = |a,
                     b,
                     send: &mut dyn FnMut(
            PhysicsShapeHandle,
            PhysicsShapeHandle,
            ContactManifold2D,
        )| {
            let Some(first) = self.handle(a) else { return };
            let Some(second) = self.handle(b) else { return };
            let (Ok(left), Ok(right)) = (self.shapes(first), self.shapes(second)) else {
                return;
            };
            for one in left {
                let Ok(geometry) = self.shape_geometry(one) else {
                    continue;
                };
                for &two in &right {
                    let Ok(other) = self.shape_geometry(two) else {
                        continue;
                    };
                    if let Some(manifold) = geometry.manifold(&other) {
                        send(one, two, manifold);
                    }
                }
            }
        };
        for event in self
            .contact_events()
            .iter()
            .filter(|e| e.kind != CollisionEventKind2D::Exit)
        {
            visit(event.first, event.second, &mut |first, second, mut manifold| {
                let (Ok(a), Ok(b)) = (self.fixture(first), self.fixture(second)) else { return };
                if a.is_trigger || b.is_trigger
                    || a.rejected_slots.as_ref().is_some_and(|s| s.contains(&second.slot))
                    || b.rejected_slots.as_ref().is_some_and(|s| s.contains(&first.slot))
                    || !a.contact_filter.can_contact_with(b.contact_filter, self.contact_filter_policy) {
                    return;
                }
                if let Some(body)=event.manifold {manifold.apply_body_responses(&body);}
                frame.contacts.push(FixtureContact2D {
                    id: Default::default(),
                    details: geometry::GeometryManifold2D::from_contact(&manifold, [first.body,second.body].map(|b| self.pose(b).unwrap_or_default().position), [&[],&[]]),
                    first,
                    second,
                    manifold,
                })
            });
        }
        // Low-level definitions report the manifold at the start of the solver step.
        let mut impulses: std::collections::HashMap<_,_> = frame.contacts.iter().map(|c| (shape_pair(c.first,c.second), (c.first,c.manifold))).collect();
        frame.contacts.retain(|c| ![c.first,c.second].iter().any(|s| {
            self.world.get::<&BodyIntegration2D>(s.body.entity).is_ok() && self.world.get::<&Rigidbody2D>(s.body.entity).is_ok_and(|b| b.body_type == BodyType2D::Dynamic)
        }));
        for mut c in touching {
            if let Some((first, solved)) = impulses.remove(&shape_pair(c.first,c.second)) {
                c.manifold.accumulate_fixture_responses(&solved, first != c.first);
            }
            frame.contacts.push(c);
        }
        for (sensor, body) in self.triggers.active_pairs() {
            visit(sensor, body, &mut |first, second, _| {
                frame.visitors.push((first, second))
            });
        }
        self.collect_shape_trigger_visitors(&mut frame.visitors);
        let sensor_indices: std::collections::HashMap<_,_> = frame.sensor_order.iter().enumerate()
            .map(|(i, &shape)| (shape, i)).collect();
        frame.visitors.sort_by_cached_key(|(sensor, visitor)| {
            let index = self.world.get::<&CompoundCollider2D>(visitor.body.entity).ok()
                .and_then(|c| c.fixtures.get(&visitor.slot).map(|f| f.order_index));
            (sensor_indices.get(sensor).copied().unwrap_or(usize::MAX), sensor.slot, index)
        });
        frame.visitors.dedup();
        let previous_pairs: std::collections::HashSet<_> = previous_visitors.iter().copied().collect();
        let current_pairs: std::collections::HashSet<_> = frame.visitors.iter().copied().collect();
        frame.trigger_begins.clear();
        frame.trigger_ends.clear();
        frame.trigger_begins.extend(frame.visitors.iter().filter(|p| !previous_pairs.contains(*p))
            .map(|&(trigger, visitor)| trigger_callbacks::ShapeTriggerEvent2D { trigger, visitor }));
        frame.trigger_ends.extend(previous_visitors.into_iter().filter(|p| !current_pairs.contains(p))
            .map(|(trigger, visitor)| trigger_callbacks::ShapeTriggerEvent2D { trigger, visitor }));
        let removed_indices: std::collections::HashMap<_,_> = frame.removed_sensors.drain(..)
            .enumerate().map(|(i, shape)| (shape, i)).collect();
        frame.trigger_ends.sort_by_key(|event| {
            if let Some(&i) = removed_indices.get(&event.trigger) { (0, i) }
            else { (1, sensor_indices.get(&event.trigger).copied().unwrap_or(usize::MAX)) }
        });
        let mut new: Vec<_> = frame.contacts.iter().enumerate().filter_map(|(i, c)| {
            let pair = shape_pair(c.first, c.second);
            (!previous.contains_key(&pair)).then_some((pair, i))
        }).collect();
        new.sort_unstable();
        for (_, i) in new {
            let id = frame.allocate_id(self.id);
            frame.contacts[i].id = id;
        }
        for c in &mut frame.contacts {
            c.details.record_responses(&c.manifold);
            if let Some(old) = previous.get(&shape_pair(c.first, c.second)) {
                c.id = old.id;
                c.details.mark_persisted(&old.details);
            }
        }
        for &c in &frame.contacts {
            let is_new = previous.remove(&shape_pair(c.first, c.second)).is_none();
            let a = self.shape_event_flags(c.first).unwrap_or_default();
            let b = self.shape_event_flags(c.second).unwrap_or_default();
            if is_new && (a.contact || b.contact) {
                frame.contact_events.push((CollisionEventKind2D::Enter, c));
            }
            if a.hit || b.hit {
                let velocity_at = |e, point: Vec2| {
                    velocities
                        .get(&e)
                        .map_or(Vec2::ZERO, |&(center, linear, angular)| {
                            linear + (point - center).perp() * angular
                        })
                };
                let fastest = c
                    .manifold
                    .points()
                    .iter()
                    .map(|&point| {
                        let rel = velocity_at(c.first.body.entity, point)
                            - velocity_at(c.second.body.entity, point);
                        (point, rel.dot(c.manifold.normal))
                    })
                    .max_by(|a, b| a.1.total_cmp(&b.1));
                if let Some((point, approach_speed)) = fastest.filter(|(_, speed)| *speed > self.options.contact_hit_event_threshold) {
                    frame.hits.push(FixtureHit2D {
                        contact: c,
                        point,
                        approach_speed,
                    });
                }
            }
        }
        let mut ended: Vec<_> = previous.into_values().collect();
        ended.sort_by_key(|c| (c.first.slot, c.second.slot));
        frame.free.extend(ended.iter().map(|c| c.id.index));
        ended.append(&mut frame.retired);
        for c in ended {
            if [c.first, c.second]
                .iter()
                .any(|&h| self.shape_event_flags(h).is_ok_and(|f| f.contact))
            {
                frame.contact_events.push((CollisionEventKind2D::Exit, c));
            }
        }
        self.fixture_contacts = frame;
    }

    pub(super) fn fixture_contact_counts(&self) -> (usize, usize, usize) {
        let live = |shape: PhysicsShapeHandle| self.world.get::<&CompoundCollider2D>(shape.body.entity)
            .is_ok_and(|c| c.fixtures.contains_key(&shape.slot));
        let awake = |body: PhysicsBodyHandle| {
            self.world.get::<&Rigidbody2D>(body.entity).is_ok_and(|b| b.body_type != BodyType2D::Static)
                && self.world.get::<&BodySleep2D>(body.entity).is_ok_and(|s| !s.is_sleeping())
        };
        let mut contacts = 0;
        let mut awake_contacts = 0;
        for pair in &self.fixture_contacts.contacts {
            if live(pair.first) && live(pair.second) {
                contacts += 1;
                awake_contacts += usize::from(awake(pair.first.body) || awake(pair.second.body));
            }
        }
        let triggers = self.fixture_contacts.visitors.iter().filter(|(a,b)| live(*a) && live(*b)).count();
        (contacts, awake_contacts, triggers)
    }

    fn live_fixture_contacts(&self) -> impl Iterator<Item = FixtureContact2D> + '_ {
        let live = |shape: PhysicsShapeHandle| self.world.get::<&CompoundCollider2D>(shape.body.entity)
            .is_ok_and(|compound| compound.fixtures.contains_key(&shape.slot));
        self.fixture_contacts.contacts.iter().copied().filter(move |c| live(c.first) && live(c.second))
    }

    pub fn body_contacts_in<A: allocator_api2::alloc::Allocator>(
        &self, body: PhysicsBodyHandle, allocator: A,
    ) -> Result<allocator_api2::vec::Vec<FixtureContact2D, A>> {
        self.entity(body)?;
        let mut contacts = allocator_api2::vec::Vec::new_in(allocator);
        contacts.extend(self.live_fixture_contacts().filter(|c| c.first.body == body || c.second.body == body));
        contacts.sort_unstable_by_key(|c| std::cmp::Reverse(c.id.created));
        Ok(contacts)
    }

    pub fn contact_by_id(&self, id: PhysicsContactId2D) -> Option<FixtureContact2D> {
        if id.world != self.id { return None; }
        self.live_fixture_contacts().find(|c| c.id == id)
    }

    pub fn shape_contacts_in<A: allocator_api2::alloc::Allocator>(
        &self, shape: PhysicsShapeHandle, allocator: A,
    ) -> Result<allocator_api2::vec::Vec<FixtureContact2D, A>> {
        self.fixture(shape)?;
        let mut contacts = allocator_api2::vec::Vec::new_in(allocator);
        contacts.extend(self.live_fixture_contacts().filter(|c| c.first == shape || c.second == shape));
        contacts.sort_unstable_by_key(|c| std::cmp::Reverse(c.id.created));
        Ok(contacts)
    }

    pub fn shape_contacts(&self, shape: PhysicsShapeHandle) -> Result<Vec<FixtureContact2D>> {
        Ok(self.shape_contacts_in(shape, allocator_api2::alloc::Global)?.into_iter().collect())
    }

    pub fn shape_trigger_visitors(
        &self,
        shape: PhysicsShapeHandle,
    ) -> Result<Vec<PhysicsShapeHandle>> {
        Ok(self.shape_trigger_visitors_in(shape, allocator_api2::alloc::Global)?.into_iter().collect())
    }

    pub fn shape_trigger_events_enabled(&self, shape: PhysicsShapeHandle) -> Result<bool> {
        Ok(self.fixture(shape)?.trigger_events)
    }

    pub fn set_shape_trigger_events(&mut self, shape: PhysicsShapeHandle, enabled: bool) -> Result<()> {
        let mut compound = self.world.get::<&mut CompoundCollider2D>(self.entity(shape.body)?)?;
        compound.fixtures.get_mut(&shape.slot).context("Stale shape handle")?.trigger_events = enabled;
        Ok(())
    }

    pub fn shape_trigger_visitors_in<A: allocator_api2::alloc::Allocator>(
        &self, shape: PhysicsShapeHandle, allocator: A,
    ) -> Result<allocator_api2::vec::Vec<PhysicsShapeHandle, A>> {
        self.fixture(shape)?;
        let mut result = allocator_api2::vec::Vec::new_in(allocator);
        result.extend(self.fixture_contacts.visitors.iter().filter_map(|&(sensor, visitor)|
            (sensor == shape).then_some(visitor)));
        Ok(result)
    }

    fn collect_shape_trigger_visitors(&self, visits: &mut Vec<(PhysicsShapeHandle, PhysicsShapeHandle)>) {
        struct Candidate {
            handle: PhysicsShapeHandle,
            sensor: bool,
            filter: crate::physics::mask::ShapeContactFilter2D,
            min: Vec2,
            max: Vec2,
            geometry: paths::ConvexShape,
        }
        // Unity includes positive gaps below ten single-precision epsilons.
        const REACH: f32 = 10. * f32::EPSILON;
        let mut shapes = Vec::new();
        for (entity, (transform, compound)) in self.world.query::<(&Transform, &CompoundCollider2D)>()
            .without::<&bounds::DisabledBody>().iter()
        {
            let body = PhysicsBodyHandle { world: self.id, entity };
            let pose = PhysicsPose2D {
                position: transform.position.truncate(),
                radians: transform.rotation.to_euler(glam::EulerRot::XYZ).2,
            };
            for (&slot, f) in &compound.fixtures {
                if f.trigger_events {
                    let geometry = f.geometry.transformed(pose).convex();
                    let (min, max) = geometry.bounds();
                    shapes.push(Candidate {
                        handle: PhysicsShapeHandle { body, slot }, sensor: f.is_trigger,
                        filter: f.contact_filter, min, max, geometry,
                    });
                }
            }
        }
        shapes.sort_unstable_by(|a, b| a.min.x.total_cmp(&b.min.x));
        for (i, a) in shapes.iter().enumerate() {
            for b in &shapes[i+1..] {
                if b.min.x - a.max.x > REACH { break; }
                if a.handle.body == b.handle.body || b.min.y - a.max.y > REACH ||
                    a.min.y - b.max.y > REACH || !a.filter.can_contact_with(b.filter, self.contact_filter_policy) {
                    continue;
                }
                let a_visits = a.sensor && a.filter.contacts.any(b.filter.categories);
                let b_visits = b.sensor && b.filter.contacts.any(a.filter.categories);
                if (a_visits || b_visits) && a.geometry.separation(&b.geometry).1 < REACH {
                    if a_visits { visits.push((a.handle, b.handle)); }
                    if b_visits { visits.push((b.handle, a.handle)); }
                }
            }
        }
    }
}

/// Select every fixture on a body, a single fixture, or one ordered fixture pair.
#[derive(Clone, Copy, Debug)]
pub enum ContactSource2D {
    Body(PhysicsBodyHandle),
    Shape(PhysicsShapeHandle),
    Pair(PhysicsShapeHandle, PhysicsShapeHandle),
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FixturePoint2D {
    pub own: PhysicsShapeHandle,
    pub other: PhysicsShapeHandle,
    pub position: Vec2,
    /// Surface normal directed from the other fixture toward the selected fixture.
    pub normal: Vec2,
    pub separation: f32,
    pub normal_impulse:f32,
    pub tangent_impulse:f32,
    pub relative_velocity:Vec2,
}
impl PhysicsWorld2D {
    fn selected_contacts(
        &self,
        source: ContactSource2D,
        filter: PhysicsFilter2D,
        ranges: ContactRanges2D,
    ) -> Result<
        impl Iterator<
            Item = (
                PhysicsShapeHandle,
                PhysicsShapeHandle,
                Vec2,
                &ContactManifold2D,
            ),
        > + '_,
    > {
        match source {
            ContactSource2D::Body(b) => {
                self.entity(b)?;
            }
            ContactSource2D::Shape(h) => {
                self.shape_event_flags(h)?;
            }
            ContactSource2D::Pair(a, b) => {
                self.shape_event_flags(a)?;
                self.shape_event_flags(b)?;
            }
        }
        Ok(self.fixture_contacts.contacts.iter().filter_map(move |c| {
            let matches = |own: PhysicsShapeHandle, other: PhysicsShapeHandle| match source {
                ContactSource2D::Body(b) => own.body == b,
                ContactSource2D::Shape(h) => own == h,
                ContactSource2D::Pair(a, b) => own == a && other == b,
            };
            let (own, other, normal) = if matches(c.first, c.second) {
                (c.first, c.second, -c.manifold.normal)
            } else if matches(c.second, c.first) {
                (c.second, c.first, c.manifold.normal)
            } else {
                return None;
            };
            if self.shape_event_flags(own).is_err() || self.shape_event_flags(other).is_err() {
                return None;
            }
            let entity = other.body.entity;
            let depth = self.world.get::<&Transform>(entity).ok()?.position.z;
            if filter.ignore == Some(entity)
                || filter.filters_entity_layer(&self.world, entity)
                || ranges.filters_depth(depth)
                || ranges.filters_normal(normal)
            {
                return None;
            }
            Some((own, other, normal, &c.manifold))
        }))
    }
    pub fn fixture_contact_points(
        &self,
        source: ContactSource2D,
        filter: PhysicsFilter2D,
        ranges: ContactRanges2D,
    ) -> Result<impl Iterator<Item = FixturePoint2D> + '_> {
        Ok(self.selected_contacts(source, filter, ranges)?.flat_map(
            |(own, other, normal, manifold)| {
                manifold
                    .points()
                    .iter()
                    .enumerate().map(move |(i,&position)| FixturePoint2D {
                        own,
                        other,
                        normal,
                        position,
                        separation: -manifold.depth,
                        normal_impulse:manifold.responses()[i].normal,
                        tangent_impulse:manifold.responses()[i].tangent,
                        relative_velocity:manifold.responses()[i].relative_velocity * normal.dot(manifold.normal),
                    })
            },
        ))
    }
    pub fn contact_points_in<A: allocator_api2::alloc::Allocator>(
        &self,
        source: ContactSource2D,
        filter: PhysicsFilter2D,
        ranges: ContactRanges2D,
        allocator: A,
    ) -> Result<allocator_api2::vec::Vec<FixturePoint2D, A>> {
        let mut points = allocator_api2::vec::Vec::new_in(allocator);
        points.extend(self.fixture_contact_points(source, filter, ranges)?);
        Ok(points)
    }
    pub fn contacting_fixtures_in<A: allocator_api2::alloc::Allocator>(
        &self,
        source: ContactSource2D,
        filter: PhysicsFilter2D,
        ranges: ContactRanges2D,
        allocator: A,
    ) -> Result<allocator_api2::vec::Vec<PhysicsShapeHandle, A>> {
        let mut hits = allocator_api2::vec::Vec::new_in(allocator);
        hits.extend(self.contacting_fixtures(source, filter, ranges)?);
        Ok(hits)
    }
    pub fn contacting_fixtures(
        &self,
        source: ContactSource2D,
        filter: PhysicsFilter2D,
        ranges: ContactRanges2D,
    ) -> Result<impl Iterator<Item = PhysicsShapeHandle> + '_> {
        let mut seen = std::collections::HashSet::new();
        Ok(self
            .selected_contacts(source, filter, ranges)?
            .filter_map(move |(_, other, _, _)| seen.insert(other).then_some(other)))
    }
}
/// Overwrite at most the available slots. Use Vec::clear and Vec::extend with
/// the same iterator to reuse a growable result list.
pub fn write_contact_results<T>(results: impl Iterator<Item = T>, slots: &mut [T]) -> usize {
    slots
        .iter_mut()
        .zip(results)
        .map(|(slot, v)| *slot = v)
        .count()
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn project_filter_modes_match_native_visits_and_filter_queries() -> Result<()> {
        use crate::physics::defaults::PhysicsDefaults2D;
        use crate::physics::mask::{ContactFilterMode2D::*, ContactFilterGroupMode2D::*, ContactFilterPolicy2D};
        for (mode, groups, expected) in [(Both,Group,0b10111000u8), (Both,Filtering,0b00101010),
            (Either,Group,0b11111100), (Either,Filtering,0b00111111)] {
            let mut project = PhysicsDefaults2D::default();
            project.contact_filter_policy = ContactFilterPolicy2D { mode, groups };
            project.shape_options.is_trigger = true;
            project.shape_options.trigger_events = true;
            for (i, group) in [-1,0,1,2].into_iter().enumerate() {
                for reverse in [false,true] {
                    project.shape_options.contact_filter.group_index = group;
                    let mut world = project.create_world()?;
                    let a = world.create_default_body()?;
                    let b = world.create_default_body()?;
                    let circle = geometry::PhysicsGeometry2D::circle(Vec2::ZERO, 1.)?;
                    let x = world.create_default_shape(a, circle.clone())?;
                    let mut visitor = project.shape_definition();
                    visitor.options.is_trigger = false;
                    visitor.options.contact_filter.contacts = PhysicsMask(u64::from(reverse));
                    if group == 2 { visitor.options.contact_filter.group_index = 1; }
                    let y = world.create_defined_shape(b, circle, visitor)?;
                    let native = expected & (1 << (i*2 + usize::from(reverse))) != 0;
                    assert_eq!(project.shape_options.contact_filter.can_contact_with(visitor.options.contact_filter, project.contact_filter_policy), native);
                    world.step(1./60.);
                    assert_eq!(world.shape_trigger_visitors(x)?, if native { vec![y] } else { vec![] });
                }
            }
        }
        Ok(())
    }

    #[test]
    fn sensor_visitor_order_reuses_destroyed_shape_indices() -> Result<()> {
        use crate::physics::defaults::PhysicsDefaults2D;
        let mut world = PhysicsWorld2D::new();
        let sensor_body = world.create_default_body()?;
        let other_body = world.create_default_body()?;
        let circle = geometry::PhysicsGeometry2D::circle(Vec2::ZERO, 1.)?;
        let mut def = PhysicsDefaults2D::default().shape_definition();
        def.options.trigger_events = true;
        def.options.is_trigger = true;
        let sensor = world.create_defined_shape(sensor_body, circle.clone(), def)?;
        def.options.is_trigger = false;
        let group = world.create_defined_shapes_in(other_body, &[circle.clone(), circle.clone()], def, allocator_api2::alloc::Global)?;
        let (first, second) = (group[0], group[1]);
        assert!(world.bounds(sensor_body)?.unwrap().contains_point(Vec2::X));
        world.step(1./60.);
        assert_eq!(world.shape_trigger_visitors(sensor)?, [first, second]);
        world.destroy_shape(first)?;
        let replacement = world.create_defined_shape(other_body, circle, def)?;
        assert_ne!(replacement, first);
        assert_eq!(world.shape_trigger_visitors(sensor)?, [first, second]);
        world.step(1./60.);
        assert_eq!(world.shape_trigger_visitors(sensor)?, [replacement, second]);
        world.set_shape_trigger_events(second, false)?;
        assert!(!world.shape_trigger_events_enabled(second)?);
        world.step(1./60.);
        assert_eq!(world.shape_trigger_visitors(sensor)?, [replacement]);
        Ok(())
    }

    #[test]
    fn static_sensor_filters_are_directional_and_include_submicron_gaps() -> Result<()> {
        use crate::physics::defaults::PhysicsDefaults2D;
        let mut world = PhysicsWorld2D::new();
        let a = world.create_default_body()?;
        let b = world.create_default_body()?;
        let mut definition = PhysicsDefaults2D::default().shape_definition();
        definition.options.is_trigger = true;
        definition.options.trigger_events = true;
        definition.options.contact_filter.group_index = 1;
        let circle = geometry::PhysicsGeometry2D::circle(Vec2::ZERO, 1.)?;
        let x = world.create_defined_shape(a, circle.clone(), definition)?;
        definition.options.contact_filter.contacts = PhysicsMask(0);
        let y = world.create_defined_shape(b, circle.clone(), definition)?;
        world.create_defined_shape(a, circle, definition)?;
        for (distance, expected) in [(2., true), (2.000001, true), (2.0000012, false)] {
            world.set_pose(b, PhysicsPose2D::at(Vec2::X * distance))?;
            world.step(1./60.);
            assert_eq!(world.shape_trigger_visitors(x)?, if expected { vec![y] } else { vec![] });
            assert!(world.shape_trigger_visitors(y)?.is_empty());
        }
        Ok(())
    }

    #[test]
    fn native_trigger_event_combinations_and_snapshot_lifetime() -> Result<()> {
        use crate::physics::defaults::PhysicsDefaults2D;
        for mask in 0..16 {
            let mut world = PhysicsWorld2D::new();
            world.set_gravity(Vec2::ZERO)?;
            let a = world.create_default_body()?;
            let b = world.create_defined_body(PhysicsBodyDefinition2D {
                body: Rigidbody2D::default(), ..Default::default()
            })?;
            let circle = geometry::PhysicsGeometry2D::circle(Vec2::ZERO, 1.)?;
            let mut definition = PhysicsDefaults2D::default().shape_definition();
            let sa = mask & 1 != 0;
            let sb = mask & 2 != 0;
            let events = mask & 12 == 12;
            definition.options.is_trigger = sa;
            definition.options.trigger_events = mask & 4 != 0;
            let x = world.create_defined_shape(a, circle.clone(), definition)?;
            definition.options.is_trigger = sb;
            definition.options.trigger_events = mask & 8 != 0;
            let y = world.create_defined_shape(b, circle, definition)?;
            world.step(1./60.);
            assert_eq!(world.shape_trigger_visitors(x)?, if sa && events { vec![y] } else { vec![] });
            assert_eq!(world.shape_trigger_visitors(y)?, if sb && events { vec![x] } else { vec![] });
            assert_eq!(world.shape_contacts(x)?.is_empty(), sa || sb);
            assert!((world.body_mass_configuration(b)?.mass - std::f32::consts::PI).abs() < 1e-6);
            world.destroy_shape(y)?;
            let snapshot = world.shape_trigger_visitors_in(x, allocator_api2::alloc::Global)?;
            assert_eq!(snapshot.len(), usize::from(sa && events));
            if let Some(&old) = snapshot.first() {
                assert_eq!(old, y);
                assert!(world.shape_geometry(old).is_err());
            }
            world.step(1./60.);
            assert!(world.shape_trigger_visitors(x)?.is_empty());
        }
        Ok(())
    }
    #[test]
    fn reconnecting_a_shape_reuses_its_slot_and_prepends_the_new_contact() -> Result<()> {
        use allocator_api2::alloc::Global;
        let mut world = PhysicsWorld2D::new();
        world.set_gravity(Vec2::ZERO)?;
        let center = world.create_default_body()?;
        world.create_shape(center, geometry::PhysicsGeometry2D::circle(Vec2::ZERO, 1.)?, 1.)?;
        let mut bodies = Vec::new();
        for dir in [Vec2::Y, Vec2::X, -Vec2::Y, -Vec2::X] {
            let b = world.create_defined_body(PhysicsBodyDefinition2D {
                body: Rigidbody2D { body_type: BodyType2D::Dynamic, ..Default::default() },
                pose: PhysicsPose2D::at(dir * 1.49),
                ..Default::default()
            })?;
            world.create_shape(b, geometry::PhysicsGeometry2D::circle(Vec2::ZERO, 0.5)?, 1.)?;
            bodies.push(b);
        }
        world.step(1./60.);
        let first = world.body_contacts_in(center, Global)?;
        assert_eq!(first.iter().map(|c| c.id.index).collect::<Vec<_>>(), [4, 3, 2, 1]);
        let old = first[2].id;
        assert!(PhysicsWorld2D::new().contact_by_id(old).is_none());
        world.step(1./60.);
        assert_eq!(world.body_contacts_in(center, Global)?[2].id, old);
        world.set_pose(bodies[1], PhysicsPose2D::at(Vec2::X * 5.))?;
        world.step(1./60.);
        assert!(world.contact_by_id(old).is_none());
        world.set_pose(bodies[1], PhysicsPose2D::at(Vec2::X * 1.49))?;
        world.step(1./60.);
        let next = world.body_contacts_in(center, Global)?;
        assert_eq!(next.iter().map(|c| c.id.index).collect::<Vec<_>>(), [2, 4, 3, 1]);
        assert_eq!(next[0].id.generation, old.generation + 1);
        assert!(world.contact_by_id(old).is_none());
        assert_eq!(world.contact_by_id(next[0].id), Some(next[0]));
        world.set_body_enabled(bodies[1], false)?;
        assert!(world.contact_by_id(next[0].id).is_none());
        world.set_body_enabled(bodies[1], true)?;
        assert!(world.contact_by_id(next[0].id).is_none());
        assert_eq!(world.body_contacts_in(center, Global)?.len(), 3);
        Ok(())
    }

    #[test]
    fn body_event_switches_update_only_current_shapes_and_report_impact_speed() -> Result<()> {
        let mut world = PhysicsWorld2D::new();
        world.set_gravity(Vec2::ZERO)?;
        let a = world.create_body(
            Rigidbody2D {
                body_type: BodyType2D::Static,
                ..Default::default()
            },
            Default::default(),
        )?;
        let b = world.create_body(
            Rigidbody2D {
                body_type: BodyType2D::Kinematic,
                ..Default::default()
            },
            geometry::PhysicsPose2D::at(Vec2::X),
        )?;
        let shape = geometry::PhysicsGeometry2D::circle(Vec2::ZERO, 0.5)?;
        let first = world.create_shape(a, shape.clone(), 1.)?;
        let second = world.create_shape(b, shape.clone(), 1.)?;
        world.set_body_contact_events(a, true)?;
        world.set_body_hit_events(a, true)?;
        let far = world.create_shape(
            a,
            shape.transformed(geometry::PhysicsPose2D::at(Vec2::Y * 8.)),
            1.,
        )?;
        assert_eq!(
            world.shape_event_flags(far)?,
            FixtureEventFlags2D::default()
        );
        world.set_velocity(b, -Vec2::X, 0.)?;
        world.step(0.01);
        assert_eq!(world.fixture_contact_events().len(), 1);
        assert_eq!(
            world.fixture_contact_events()[0].0,
            CollisionEventKind2D::Enter
        );
        assert!(
            world
                .fixture_hit_events()
                .iter()
                .any(|e| (e.approach_speed - 1.).abs() < 1e-4)
        );
        let src = ContactSource2D::Pair(first, second);
        let filter = PhysicsFilter2D::default();
        let ranges = ContactRanges2D::default();
        let p = world
            .fixture_contact_points(src, filter, ranges)?
            .next()
            .unwrap();
        assert_eq!((p.own, p.other), (first, second));
        let reverse = world
            .fixture_contact_points(ContactSource2D::Shape(second), filter, ranges)?
            .next()
            .unwrap();
        assert_eq!(p.normal, -reverse.normal);
        let mut slots = [far, far];
        assert_eq!(
            write_contact_results(
                world.contacting_fixtures(ContactSource2D::Body(a), filter, ranges)?,
                &mut slots
            ),
            1
        );
        assert_eq!(slots, [second, far]);
        let mut outside = ranges;
        outside.set_depth(2., 3.)?;
        assert_eq!(
            world.fixture_contact_points(src, filter, outside)?.count(),
            0
        );
        assert_eq!(world.counters().awake_contacts, 1);
        assert_eq!(world.counters().contacts, 1);
        let snapshot = world.body_contacts_in(a, allocator_api2::alloc::Global)?;
        assert_eq!(&snapshot[..], &world.shape_contacts_in(first, allocator_api2::alloc::Global)?[..]);
        assert_eq!(snapshot.len(), 1);
        assert!(PhysicsWorld2D::new().body_contacts_in(a, allocator_api2::alloc::Global).is_err());
        assert_eq!(world.shape_contacts(second)?.len(), 1);
        world.set_pose(b, geometry::PhysicsPose2D::at(Vec2::X * 4.))?;
        world.step(0.01);
        assert_eq!(
            world.fixture_contact_events()[0].0,
            CollisionEventKind2D::Exit
        );
        assert!(world.body_contacts_in(a, allocator_api2::alloc::Global)?.is_empty());
        assert_eq!(snapshot.len(), 1);
        Ok(())
    }

    #[test]
    fn sensor_visitors_distinguish_attached_shapes_and_survive_pose_edits_until_step() -> Result<()>
    {
        let mut world = PhysicsWorld2D::new();
        let a = world.create_body(Default::default(), Default::default())?;
        let b = world.create_body(
            Rigidbody2D {
                body_type: BodyType2D::Dynamic,
                ..Default::default()
            },
            Default::default(),
        )?;
        world.set_gravity(Vec2::ZERO)?;
        world.set_trigger(a, true)?;
        let circle = geometry::PhysicsGeometry2D::circle(Vec2::ZERO, 0.5)?;
        let sensor = world.create_shape(a, circle.clone(), 1.)?;
        let near = world.create_shape(b, circle.clone(), 1.)?;
        let far = world.create_shape(
            b,
            circle.transformed(geometry::PhysicsPose2D::at(Vec2::X * 5.)),
            1.,
        )?;
        world.step(0.01);
        assert_eq!(world.shape_trigger_visitors(sensor)?, [near]);
        assert!(world.shape_contacts(far)?.is_empty());
        world.set_pose(b, geometry::PhysicsPose2D::at(Vec2::Y * 5.))?;
        assert_eq!(world.shape_trigger_visitors(sensor)?, [near]);
        world.step(0.01);
        assert!(world.shape_trigger_visitors(sensor)?.is_empty());
        world.create_shape(b, geometry::PhysicsGeometry2D::circle(Vec2::ZERO, 0.25)?, 1.)?;
        world.set_pose(b, Default::default())?;
        world.step(0.01);
        assert_eq!(world.counters().triggers, 2);
        world.destroy_shape(near)?;
        assert_eq!(world.counters().triggers, 1);
        Ok(())
    }
}
