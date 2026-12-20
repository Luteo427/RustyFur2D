use super::*;
#[path = "compound_response.rs"]
mod compound_response;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TouchingSelection2D {
    Body(Entity),
    Collider(ColliderKey2D),
}
impl TouchingSelection2D {
    fn accepts(self, side: Side) -> bool {
        match self {
            Self::Body(body) => body == side.body,
            Self::Collider(collider) => collider == side.key,
        }
    }
}
#[derive(Clone, Copy)]
struct Side {
    body: Entity,
    key: ColliderKey2D,
    layer: u8,
    depth: f32,
}
pub(super) struct TouchPair {
    sides: [Side; 2],
    normal: Vec2,
    sensor: bool,
    manifold: Option<ContactManifold2D>,
}
impl TouchPair {
    pub(super) fn selected(&self, include: &impl Fn(Entity) -> bool) -> bool {
        self.sides.iter().all(|side| include(side.key.entity))
    }
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ColliderContactPoint2D {
    pub own: ColliderKey2D,
    pub other: ColliderKey2D,
    pub position: Vec2,
    pub normal: Vec2,
    pub separation: f32,
    pub normal_impulse: f32,
    pub tangent_impulse: f32,
    pub relative_velocity: Vec2,
}
/// One event per component pair, including all convex pieces of a compound collider.
/// Contacts are oriented for the first receiver. Velocity is other minus receiver.
#[derive(Debug)]
pub struct ColliderCollisionEvent2D {
    pub kind: CollisionEventKind2D,
    pub first: ColliderKey2D,
    pub second: ColliderKey2D,
    pub contacts: Vec<ColliderContactPoint2D>,
}

impl CollisionTracker2D {
    pub fn component_events(&self) -> &[ColliderCollisionEvent2D] {
        &self.component_events
    }

    pub(super) fn refresh_component_events(&mut self) {
        let mut current = BTreeSet::new();
        self.component_events.clear();
        // record_components emits all pieces of a pair consecutively.
        for pair in &self.touches {
            let Some(m) = pair.manifold else { continue };
            let first = pair.sides[0].key;
            let second = pair.sides[1].key;
            let key = (first, second);
            if current.insert(key) {
                let kind = if self.active_components.remove(&key) {
                    CollisionEventKind2D::Stay
                } else {
                    CollisionEventKind2D::Enter
                };
                self.component_events.push(ColliderCollisionEvent2D {
                    kind,
                    first,
                    second,
                    contacts: Vec::with_capacity(m.count),
                });
            }
            let event = self.component_events.last_mut().unwrap();
            debug_assert_eq!((event.first, event.second), key);
            for (position, response) in m.points().iter().zip(m.responses()) {
                event.contacts.push(ColliderContactPoint2D {
                    own: first,
                    other: second,
                    position: *position,
                    normal: -m.normal,
                    separation: -m.depth,
                    normal_impulse: response.normal,
                    tangent_impulse: response.tangent,
                    relative_velocity: response.relative_velocity,
                });
            }
        }
        let active = self.component_events.len();
        self.component_events
            .extend(self.active_components.iter().map(|&(first, second)| {
                ColliderCollisionEvent2D {
                    kind: CollisionEventKind2D::Exit,
                    first,
                    second,
                    contacts: Vec::new(),
                }
            }));
        self.component_events.rotate_left(active);
        self.active_components = current;
    }
}

impl CollisionTracker2D {
    /// Reads the last completed physics contact frame, including triggers.
    pub fn is_touching(&self, own: TouchingSelection2D, other: Option<ColliderKey2D>) -> bool {
        self.is_touching_filtered(
            own,
            other,
            PhysicsFilter2D {
                include_triggers: true,
                ..Default::default()
            },
            Default::default(),
        )
    }
    pub fn is_touching_layers(&self, own: TouchingSelection2D, mask: u32) -> bool {
        self.is_touching_filtered(
            own,
            None,
            PhysicsFilter2D {
                mask,
                include_triggers: true,
                ignore: None,
            },
            Default::default(),
        )
    }
    pub fn is_touching_filtered(
        &self,
        own: TouchingSelection2D,
        other: Option<ColliderKey2D>,
        filter: PhysicsFilter2D,
        ranges: ContactRanges2D,
    ) -> bool {
        self.matching(own, other, filter, ranges).next().is_some()
    }
    fn matching(
        &self,
        own: TouchingSelection2D,
        other: Option<ColliderKey2D>,
        filter: PhysicsFilter2D,
        ranges: ContactRanges2D,
    ) -> impl Iterator<Item = (&TouchPair, usize)> {
        self.touches.iter().filter_map(move |pair| {
            if filter.filters_trigger(pair.sensor) {
                return None;
            }
            (0..2)
                .find(|&index| {
                    let side = pair.sides[1 - index];
                    own.accepts(pair.sides[index])
                        && other.is_none_or(|key| key == side.key)
                        && filter.ignore != Some(side.key.entity)
                        && !filter.filters_layer(side.layer)
                        && !ranges.filters_depth(side.depth)
                        && (pair.sensor
                            || !ranges.filters_normal(if index == 0 {
                                -pair.normal
                            } else {
                                pair.normal
                            }))
                })
                .map(|i| (pair, i))
        })
    }
    pub fn contacting_colliders(
        &self,
        own: TouchingSelection2D,
        other: Option<ColliderKey2D>,
        filter: PhysicsFilter2D,
        ranges: ContactRanges2D,
    ) -> impl Iterator<Item = ColliderKey2D> + '_ {
        let mut seen = std::collections::HashSet::new();
        self.matching(own, other, filter, ranges)
            .filter_map(move |(pair, i)| {
                let key = pair.sides[1 - i].key;
                seen.insert(key).then_some(key)
            })
    }
    pub fn contact_points(
        &self,
        own: TouchingSelection2D,
        other: Option<ColliderKey2D>,
        filter: PhysicsFilter2D,
        ranges: ContactRanges2D,
    ) -> impl Iterator<Item = ColliderContactPoint2D> + '_ {
        self.matching(own, other, filter, ranges)
            .filter_map(|(p, i)| Some((p, i, p.manifold?)))
            .flat_map(|(p, i, m)| {
                let sign = if i == 0 { -1. } else { 1. };
                (0..m.count).map(move |j| ColliderContactPoint2D {
                    own: p.sides[i].key,
                    other: p.sides[1 - i].key,
                    position: m.points[j],
                    normal: m.normal * sign,
                    separation: -m.depth,
                    normal_impulse: m.response[j].normal,
                    tangent_impulse: m.response[j].tangent,
                    relative_velocity: m.response[j].relative_velocity * -sign,
                })
            })
    }
    /// Fill a caller-owned buffer without changing any element after the returned count.
    pub fn contact_points_into(
        &self,
        own: TouchingSelection2D,
        other: Option<ColliderKey2D>,
        filter: PhysicsFilter2D,
        ranges: ContactRanges2D,
        out: &mut [ColliderContactPoint2D],
    ) -> usize {
        let mut count = 0;
        for (slot, value) in out
            .iter_mut()
            .zip(self.contact_points(own, other, filter, ranges))
        {
            *slot = value;
            count += 1;
        }
        count
    }

    /// Reuse an existing list, including its allocation, for this contact frame.
    pub fn fill_contact_points(
        &self,
        own: TouchingSelection2D,
        other: Option<ColliderKey2D>,
        filter: PhysicsFilter2D,
        ranges: ContactRanges2D,
        out: &mut Vec<ColliderContactPoint2D>,
    ) -> usize {
        out.clear();
        out.extend(self.contact_points(own, other, filter, ranges));
        out.len()
    }
    pub fn contact_points_in<A: allocator_api2::alloc::Allocator>(
        &self,
        own: TouchingSelection2D,
        other: Option<ColliderKey2D>,
        filter: PhysicsFilter2D,
        ranges: ContactRanges2D,
        allocator: A,
    ) -> allocator_api2::vec::Vec<ColliderContactPoint2D, A> {
        let mut out = allocator_api2::vec::Vec::new_in(allocator);
        out.extend(self.contact_points(own, other, filter, ranges));
        out
    }
    pub fn contacting_colliders_in<A: allocator_api2::alloc::Allocator>(
        &self,
        own: TouchingSelection2D,
        other: Option<ColliderKey2D>,
        filter: PhysicsFilter2D,
        ranges: ContactRanges2D,
        allocator: A,
    ) -> allocator_api2::vec::Vec<ColliderKey2D, A> {
        let mut out = allocator_api2::vec::Vec::new_in(allocator);
        out.extend(self.contacting_colliders(own, other, filter, ranges));
        out
    }
}
pub(super) fn record_components(
    world: &World,
    policy: Option<&crate::physics::policy::CollisionPolicy>,
    first: &Geometry,
    second: &Geometry,
    out: &mut Vec<TouchPair>,
) -> Option<ContactManifold2D> {
    let first_body = first.contact_owner;
    let second_body = second.contact_owner;
    if first_body == second_body {
        return None;
    }
    let first_patch = out.len();
    let mut deepest: Option<ContactManifold2D> = None;
    let solved = world
        .get::<&SolvedContactPatches>(first.entity)
        .ok()
        .and_then(|saved| saved.0.get(&second.entity).copied());
    let legacy = !world
        .entity(first_body)
        .is_ok_and(|e| e.has::<crate::physics::world::BodyIntegration2D>())
        && !world
            .entity(second_body)
            .is_ok_and(|e| e.has::<crate::physics::world::BodyIntegration2D>());
    for (a, parts) in first.components() {
        for (b, others) in second.components() {
            if !crate::physics::policy::components_allow(
                policy,
                a,
                first.settings,
                b,
                second.settings,
            ) {
                continue;
            }
            let sensor = first.settings.collider_is_trigger(a.kind, first.trigger)
                || second.settings.collider_is_trigger(b.kind, second.trigger);
            for part in parts {
                for other in others {
                    if !part.simulation_allows(other) {
                        continue;
                    }
                    let Some((normal, depth)) = part.contact(other) else {
                        continue;
                    };
                    let manifold = (!sensor).then(|| {
                        let mut m =
                            ContactManifold2D::new(part, other, normal, depth, [Vec2::ZERO; 2]);
                        for i in 0..m.count {
                            m.response[i].relative_velocity =
                                point_velocity(world, second_body, m.points[i])
                                    - point_velocity(world, first_body, m.points[i]);
                        }
                        if let Some(body) = solved {
                            m.apply_body_responses(&body);
                        }
                        if legacy {
                            // Existing edge contacts already carry the pair's polygon skin.
                            let extra = |a: &ConvexShape, b: &ConvexShape| {
                                let (v, r) = a.core();
                                if v.len() >= 3 || (v.len() == 2 && r == 0.) {
                                    0.01 - a.legacy_contact_skin(b)
                                } else {
                                    0.
                                }
                            };
                            let left = extra(part, other);
                            let right = extra(other, part);
                            m.depth += left + right;
                            for point in &mut m.points[..m.count] {
                                *point += normal * ((left - right) * 0.5);
                            }
                        }
                        m
                    });
                    if let Some(m) =
                        manifold.filter(|m| deepest.is_none_or(|old| m.depth >= old.depth))
                    {
                        deepest = Some(m);
                    }
                    out.push(TouchPair {
                        sides: [
                            Side {
                                body: first_body,
                                key: a,
                                layer: first.settings.layer,
                                depth: first.depth,
                            },
                            Side {
                                body: second_body,
                                key: b,
                                layer: second.settings.layer,
                                depth: second.depth,
                            },
                        ],
                        normal,
                        manifold,
                        sensor,
                    });
                }
            }
        }
    }
    // A solved body contact belongs to just one fixture, even when multiple
    // component shapes share its exact point. Preserve the incoming velocity
    // on all the witnesses while consuming each impulse only once.
    if let Some(body) = solved {
        if legacy && compound_response::distribute(world, first, second, &body, &mut out[first_patch..]) {
            return deepest;
        }
        let mut used = [false; 2];
        for pair in out[first_patch..].iter_mut().rev() {
            let Some(m) = &mut pair.manifold else {
                continue;
            };
            for i in 0..m.count {
                let response = &mut m.response[i];
                if response.normal == 0. && response.tangent == 0. {
                    continue;
                }
                let closest = (0..body.count).min_by(|&a, &b| {
                    m.points[i]
                        .distance_squared(body.points[a])
                        .total_cmp(&m.points[i].distance_squared(body.points[b]))
                });
                if let Some(index) = closest {
                    if used[index] {
                        response.normal = 0.;
                        response.tangent = 0.;
                    }
                    used[index] = true;
                }
            }
        }
    }
    deepest
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn sensor_ignores_normal_filters_and_moves_only_after_the_next_physics_snapshot(
    ) -> anyhow::Result<()> {
        let mut world = World::new();
        let body = world.spawn((
            Transform::default(),
            Rigidbody2D::default(),
            Collider2D {
                half_extents: Vec2::ONE,
            },
        ));
        let sensor = world.spawn((
            Transform::at(Vec2::X.extend(0.)),
            Collider2D {
                half_extents: Vec2::ONE,
            },
            TriggerZone2D,
        ));
        let own = TouchingSelection2D::Body(body);
        let target = Some(ColliderKey2D {
            entity: sensor,
            kind: ColliderKind2D::Box,
        });
        let mut frame = CollisionTracker2D::default();
        assert!(!frame.is_touching(own, target));
        frame.update(&world);
        assert!(frame.is_touching(own, target));
        let mut ranges = ContactRanges2D::default();
        ranges.set_normal_angle(89., 91.)?;
        assert!(!frame.is_touching_filtered(own, target, Default::default(), ranges));
        assert!(frame.is_touching_filtered(
            own,
            target,
            PhysicsFilter2D {
                include_triggers: true,
                ..Default::default()
            },
            ranges
        ));
        let include = PhysicsFilter2D {
            include_triggers: true,
            ..Default::default()
        };
        assert_eq!(
            frame
                .contacting_colliders(own, target, include, ranges)
                .count(),
            1
        );
        assert_eq!(
            frame.contact_points(own, target, include, ranges).count(),
            0
        );
        world.remove_one::<TriggerZone2D>(sensor)?;
        frame.update(&world);
        let points = frame.contact_points_in(
            own,
            target,
            include,
            Default::default(),
            allocator_api2::alloc::Global,
        );
        assert_eq!(points.len(), 2);
        assert_eq!(points[0].normal, -Vec2::X);
        assert_eq!(points[0].other.entity, sensor);
        world.get::<&mut Transform>(sensor)?.position.x = 22.;
        assert!(frame.is_touching(own, target));
        frame.update(&world);
        assert!(!frame.is_touching(own, target));
        Ok(())
    }
}
