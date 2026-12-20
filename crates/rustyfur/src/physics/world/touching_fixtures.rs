use super::fixture_contacts::FixtureContact2D;
use super::*;
use std::collections::HashMap;

#[derive(Clone, Copy)]
pub(super) struct ContactReference {
    offset: Vec2,
    angles: [f32; 2],
    touching: bool,
    initial_separation: [f32;2],
    flags: contact_callbacks::ShapeContactFlags2D,
    filter_allowed: bool,
    solve_allowed: bool,
    recycle: bool,
}

/// Remember which static slots existed when a moving proxy last left its
/// padded bounds. Slots increase monotonically even when order indices recycle.
#[derive(Clone, Copy)]
pub(super) struct ProxyHistory {
    bounds: (Vec2, Vec2),
    next_slot: u64,
    deferred_static: bool,
}

impl ProxyHistory {
    fn discovers(self, other: &Proxy) -> bool {
        !other.history.deferred_static || other.shape.slot < self.next_slot
    }
}

struct Proxy {
    history: ProxyHistory,
    shape: PhysicsShapeHandle,
    filter: super::super::mask::ShapeContactFilter2D,
    flags: contact_callbacks::ShapeContactFlags2D,
    geometry: paths::ConvexShape,
    bounds: (Vec2, Vec2),
    pose: PhysicsPose2D,
    extent: f32,
    kind: BodyType2D,
    defined: bool,
    recycle: bool,
    settings: CollisionSettings2D,
}

impl PhysicsWorld2D {
    pub(super) fn initial_fixture_contacts(&mut self) -> Vec<FixtureContact2D> {
        let mut proxies = Vec::new();
        // Keep the factory allocation for the first populated step.
        let prior_bounds = if self.fixture_contacts.proxy_history.is_empty() {
            HashMap::new()
        } else {
            std::mem::take(&mut self.fixture_contacts.proxy_history)
        };
        let margin = 0.05 * self.length_units_per_meter;
        for (entity, (t, rb, compound, defined)) in self
            .world
            .query::<(
                &Transform,
                &Rigidbody2D,
                &CompoundCollider2D,
                Option<&BodyIntegration2D>,
            )>()
            .without::<&bounds::DisabledBody>()
            .without::<&TriggerZone2D>()
            .iter()
        {
            let pose = PhysicsPose2D {
                position: t.position.truncate(),
                radians: t.rotation.to_euler(glam::EulerRot::XYZ).2,
            };
            let body = PhysicsBodyHandle {
                world: self.id,
                entity,
            };
            for (&slot, fixture) in &compound.fixtures {
                if fixture.is_trigger { continue; }
                let mut geometry = fixture.simulation_geometry(pose);
                geometry.surface = fixture.defined_surface.then_some(fixture.surface);
                let bounds = geometry.bounds();
                let history = prior_bounds.get(&slot).copied().filter(|old| {
                    let padding = if rb.body_type == BodyType2D::Static { 0. } else { margin };
                    bounds.0.cmpge(old.bounds.0 - Vec2::splat(padding)).all()
                        && bounds.1.cmple(old.bounds.1 + Vec2::splat(padding)).all()
                }).unwrap_or(ProxyHistory {
                    bounds,
                    next_slot: self.next_shape,
                    deferred_static: rb.body_type == BodyType2D::Static
                        && !fixture.start_static_contacts && !prior_bounds.contains_key(&slot),
                });
                self.fixture_contacts.proxy_history.insert(slot,history);
                proxies.push(Proxy {
                    history,
                    shape: PhysicsShapeHandle { body, slot },
                    filter: fixture.contact_filter,
                    flags: fixture.callbacks,
                    bounds,
                    extent: geometry.max_distance_from(pose.position),
                    geometry,
                    pose,
                    kind: rb.body_type,
                    defined: defined.is_some(),
                    recycle: contacts::body_allows(&self.world, entity),
                    settings: contacts::settings(&self.world, entity),
                });
            }
        }
        let mut prior = std::mem::take(&mut self.fixture_contacts.references);
        let mut next = if prior.is_empty() {
            std::mem::take(&mut prior)
        } else {
            HashMap::with_capacity(prior.len())
        };
        let policy = policy::snapshot(&self.world);
        let mut touching = Vec::new();
        let old_contacts:HashMap<_,_>=self.fixture_contacts.contacts.iter()
            .map(|c|((c.first.slot.min(c.second.slot),c.first.slot.max(c.second.slot)),*c)).collect();
        let reach = 0.02 + self.contact_recycle_distance();
        proxies.sort_unstable_by(|a, b| a.bounds.0.x.total_cmp(&b.bounds.0.x));
        for (n, proxy) in proxies.iter().enumerate() {
            for other in &proxies[n + 1..] {
                if other.bounds.0.x - proxy.bounds.1.x > reach {
                    break;
                }
                if other.bounds.0.y - proxy.bounds.1.y > reach
                    || proxy.bounds.0.y - other.bounds.1.y > reach
                    || other.shape.body == proxy.shape.body
                    || !proxy.filter.can_contact_with(other.filter, self.contact_filter_policy)
                    || !(other.defined && other.kind == BodyType2D::Dynamic
                        || proxy.defined && proxy.kind == BodyType2D::Dynamic)
                {
                    continue;
                }
                let (a, b) = if proxy.shape.slot < other.shape.slot {
                    (proxy, other)
                } else {
                    (other, proxy)
                };
                if !a.history.discovers(b) || !b.history.discovers(a) {
                    self.reject_shape_pair(a.shape, b.shape);
                    continue;
                }
                let key = (a.shape.slot, b.shape.slot);
                let offset = b.pose.position - a.pose.position;
                let angles = [a.pose.radians, b.pose.radians];
                let flags = contact_callbacks::ShapeContactFlags2D {
                    filter: self.contact_filter_callbacks && (a.flags.filter || b.flags.filter),
                    pre_solve: self.pre_solve_callbacks && (a.flags.pre_solve || b.flags.pre_solve),
                };
                let prior = prior.get(&key).filter(|r| r.flags == flags);
                let legacy = a.geometry.legacy_edge.is_some() || b.geometry.legacy_edge.is_some();
                let retained = prior.filter(|r| {
                    !legacy && r.recycle
                        && self.contact_recycle_distance() > 0.
                        && (r.offset.distance(offset)
                            + [a, b]
                                .iter()
                                .enumerate()
                                .map(|(i, p)| {
                                    p.extent
                                        * Vec2::from_angle(angles[i] - r.angles[i])
                                            .distance(Vec2::X)
                                })
                                .sum::<f32>())
                            <= self.contact_recycle_distance() + 1e-6
                });
                if !policy::allows(
                    policy.as_deref(),
                    a.shape.body.entity,
                    a.settings,
                    b.shape.body.entity,
                    b.settings,
                ) {
                    continue;
                }
                let filter_allowed = !flags.filter || prior.map_or_else(
                    || self.allow_shape_contact(a.shape, b.shape, None),
                    |r| r.filter_allowed,
                );
                if !filter_allowed {
                    self.reject_shape_pair(a.shape, b.shape);
                    next.insert(key, ContactReference {
                        initial_separation:[0.;2],
                        offset, angles, flags, filter_allowed, solve_allowed: false,
                        touching: false, recycle: false,
                    });
                    continue;
                }
                if !a.geometry.accepts_chain_contact(&b.geometry, Vec2::ZERO)
                    || !b.geometry.accepts_chain_contact(&a.geometry, Vec2::ZERO)
                {
                    continue;
                }
                if let Some(r) = retained.filter(|r| !r.touching) {
                    next.insert(key, *r);
                    continue;
                }
                let (normal, separation) = if legacy {
                    let Some((normal, depth)) = a.geometry.contact(&b.geometry) else { continue };
                    (normal, -depth)
                } else {
                    a.geometry.separation(&b.geometry)
                };
                let mut r = retained.copied().unwrap_or(ContactReference {
                    initial_separation:[0.;2],
                    flags, filter_allowed, solve_allowed: true,
                    offset,
                    angles,
                    touching: separation <= 0.02 + 1e-6,
                    recycle: prior.map_or(a.recycle && b.recycle, |r| r.recycle),
                });
                if r.touching {
                    let rank = |g: &super::super::paths::ConvexShape| match g.core() {
                        ([_], _) => 0,
                        ([_,_], r) if r>0. => 1,
                        ([_,_], _) => 3,
                        _ => 2,
                    };
                    let (a,b,mut normal) = if rank(&a.geometry) < rank(&b.geometry)
                        || (!legacy && rank(&a.geometry)==rank(&b.geometry)
                            && b.kind == BodyType2D::Static && a.kind != BodyType2D::Static) {
                        (b,a,-normal)
                    } else { (a,b,normal) };
                    if !legacy && rank(&a.geometry)>0 && separation + a.geometry.core().1 + b.geometry.core().1 <= 1e-6 {
                        normal = geometry::GeometryManifold2D::penetration_axis([&a.geometry,&b.geometry]);
                    }
                    let mut manifold = ContactManifold2D::new(
                        &a.geometry,
                        &b.geometry,
                        normal,
                        -separation,
                        [Vec2::ZERO; 2],
                    );
                    let mut details = if !legacy && rank(&a.geometry)==1 && rank(&b.geometry)==1 {
                        geometry::GeometryManifold2D::segment_pair([&a.geometry,&b.geometry],
                            [a.pose.position,b.pose.position],normal,separation)
                    }else{geometry::GeometryManifold2D::clipped_faces(
                        [&a.geometry, &b.geometry],
                        [a.pose.position, b.pose.position],
                        normal,
                    )
                    .unwrap_or_else(|| {
                        geometry::GeometryManifold2D::from_contact(
                            &manifold,
                            [a.pose.position, b.pose.position],
                            [a.geometry.core().0, b.geometry.core().0],
                        )
                    })};
                    if let Some(old)=retained.and_then(|_|old_contacts.get(&key))
                        .filter(|old|old.first==a.shape && old.second==b.shape) {
                        // Recycled contacts keep their original world points and anchors.
                        // Project the relative displacement of the two witnesses onto
                        // the original normal, including rotation about each origin.
                        details=old.details;
                        details.rolling_impulse=0.;
                        let sign=if a.shape.slot==key.0{1.}else{-1.};
                        let [da,db]=[0,1].map(|i|Vec2::from_angle(angles[i]-r.angles[i]));
                        let [ra,rb]=if sign>0.{[da,db]}else{[db,da]};
                        manifold.normal=details.normal;
                        manifold.depth=f32::NEG_INFINITY;
                        for i in 0..details.active_points().len(){
                            let p=&mut details.points[i];
                            let shift=(offset-r.offset)*sign + (rb.rotate(p.anchor_b)-p.anchor_b)
                                - (ra.rotate(p.anchor_a)-p.anchor_a);
                            p.separation=r.initial_separation[i]+details.normal.dot(shift);
                            manifold.depth=manifold.depth.max(-p.separation);
                            p.total_normal_impulse=0.;
                            p.normal_velocity=0.;
                        }
                    } else {
                        r.initial_separation=details.points.map(|p|p.separation);
                    }
                    manifold.set_witness_points(&details);
                    if flags.pre_solve && retained.is_none() {
                        r.solve_allowed = self.allow_shape_contact(a.shape, b.shape, Some(&manifold));
                    }
                    if !r.solve_allowed {
                        self.reject_shape_pair(a.shape, b.shape);
                        next.insert(key, r);
                        continue;
                    }
                    touching.push(FixtureContact2D {
                        id: Default::default(),
                        first: a.shape,
                        second: b.shape,
                        manifold,
                        details,
                    });
                }
                next.insert(key, r);
            }
        }
        self.fixture_contacts.references = next;
        touching
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use allocator_api2::alloc::Global;

    #[test]
    fn static_activation_after_an_existing_step_uses_the_moving_proxy_margin() -> Result<()> {
        use crate::physics::defaults::PhysicsDefaults2D;
        for start in [false,true] {
            for order in 0..3 {
                let mut w=PhysicsWorld2D::new();
                w.set_gravity(Vec2::ZERO)?;
                let a=w.create_default_body()?;
                let b=w.create_defined_body(PhysicsBodyDefinition2D {
                    body: Rigidbody2D {body_type: BodyType2D::Dynamic,..Default::default()},
                    pose: PhysicsPose2D::at(Vec2::X * 1.75),
                    ..Default::default()
                })?;
                let mut def=PhysicsDefaults2D::default().shape_definition();
                def.options.start_static_contacts=start;
                def.options.world_drawing=false;
                let circle=geometry::PhysicsGeometry2D::circle(Vec2::ZERO,1.)?;
                if order==0 {w.create_defined_shape(a,circle.clone(),def)?;}
                let y=w.create_default_shape(b,circle.clone())?;
                if order==2 {w.step(1./60.);}
                if order!=0 {w.create_defined_shapes_in(a,&[circle],def,Global)?;}
                let x=w.shapes(a)?[0];
                assert_eq!(w.shape_starts_static_contacts(x)?,start);
                let lines=w.draw_world(16,Default::default())?.lines().len();
                assert!(lines>0);
                w.set_shape_world_drawing(x,true)?;
                assert_eq!(w.draw_world(16,Default::default())?.lines().len(),lines*2);
                for (i,delta) in [0.,0.01,0.05,0.05001].into_iter().enumerate() {
                    w.set_pose(b,PhysicsPose2D::at(Vec2::X*(1.75-delta)))?;
                    w.step(1./60.);
                    let active = start || order!=2 || i==3;
                    assert_eq!(!w.shape_contacts(y)?.is_empty(),active,"{start} {order} {delta}");
                    assert_eq!(w.pose(b)?.position.x>1.75-delta,active);
                }
            }
        }
        Ok(())
    }

    #[test]
    fn solid_filter_modes_match_unity_contacts_and_response_direction() -> Result<()> {
        use crate::physics::defaults::PhysicsDefaults2D;
        use crate::physics::mask::{ContactFilterMode2D::*, ContactFilterGroupMode2D::*, ContactFilterPolicy2D};
        for row in include_str!("testdata/unity_solid_filters.txt").lines() {
            let fields: Vec<_> = row.split_whitespace().collect();
            let mut project = PhysicsDefaults2D::default();
            project.contact_filter_policy = ContactFilterPolicy2D {
                mode: if fields[0] == "Both" { Both } else { Either },
                groups: if fields[1] == "Group" { Group } else { Filtering },
            };
            let group = fields[2].parse::<i32>()?;
            let mut world = project.create_world()?;
            world.set_gravity(Vec2::ZERO)?;
            let a = world.create_default_body()?;
            let b = world.create_defined_body(PhysicsBodyDefinition2D {
                body: Rigidbody2D { body_type: BodyType2D::Dynamic, ..Default::default() },
                pose: PhysicsPose2D::at(Vec2::X * 1.75),
                ..Default::default()
            })?;
            let mut settings = project.shape_definition();
            settings.contact_events = true;
            settings.options.contact_filter.group_index = group;
            let circle = geometry::PhysicsGeometry2D::circle(Vec2::ZERO, 1.)?;
            let x = world.create_defined_shape(a, circle.clone(), settings)?;
            if group == 2 { settings.options.contact_filter.group_index = 1; }
            settings.options.contact_filter.contacts = PhysicsMask(u64::from(fields[3] == "True"));
            let y = world.create_defined_shape(b, circle, settings)?;
            assert!(world.shape_distance(x,y)? < 0.);
            world.step(1./60.);
            let count = fields[5].parse::<usize>()?;
            assert_eq!(world.shape_contacts(x)?.len(), count, "{row}");
            assert_eq!(world.shape_contacts(y)?.len(), count, "{row}");
            assert_eq!(world.fixture_contact_events().len(), count, "{row}");
            assert_eq!(world.pose(b)?.position.x > 1.75, fields[6].parse::<f32>()? > 1.75, "{row}");
        }
        Ok(())
    }

    #[test]
    fn mixed_fixture_masks_do_not_let_a_rejected_deeper_contact_win() -> Result<()> {
        use crate::physics::defaults::PhysicsDefaults2D;
        use crate::physics::mask::ContactFilterMode2D;
        let mut world = PhysicsWorld2D::new();
        world.set_gravity(Vec2::ZERO)?;
        let a = world.create_default_body()?;
        let b = world.create_defined_body(PhysicsBodyDefinition2D {
            body: Rigidbody2D { body_type: BodyType2D::Dynamic, ..Default::default() },
            ..Default::default()
        })?;
        let mut def = PhysicsDefaults2D::default().shape_definition();
        def.options.contact_filter.categories = PhysicsMask(1 << 63);
        def.options.contact_filter.contacts = PhysicsMask(0);
        let circle = |x| geometry::PhysicsGeometry2D::circle(Vec2::X * x, 1.);
        let rejected = world.create_defined_shapes_in(a, &[circle(1.)?], def, Global)?[0];
        def.options.contact_filter.contacts = PhysicsMask(1 << 63);
        let accepted = world.create_defined_shape(a, circle(-1.9)?, def)?;
        world.create_defined_shape(b, circle(0.)?, def)?;
        world.step(1./60.);
        assert!(world.pose(b)?.position.x > 0.);
        assert!(world.shape_contacts(rejected)?.is_empty());
        assert_eq!(world.shape_contacts(accepted)?.len(), 1);
        world.contact_filter_policy.mode = ContactFilterMode2D::Either;
        world.step(1./60.);
        assert_eq!(world.shape_contacts(rejected)?.len(), 1);
        world.contact_filter_policy.mode = ContactFilterMode2D::Both;
        world.step(1./60.);
        assert!(world.shape_contacts(rejected)?.is_empty());
        Ok(())
    }

    #[test]
    fn chain_joint_contacts_reach_fixture_queries_with_individual_depths() -> Result<()> {
        let mut world = PhysicsWorld2D::new();
        world.set_gravity(Vec2::ZERO)?;
        let ground = world.create_default_body()?;
        let mut group = super::super::super::shape_group::ShapeGroup2D::default();
        group.add_edges_with_adjacent(
            &[Vec2::ZERO, Vec2::X], 0., [true, false],
            [Vec2::from_angle(2.0056274), Vec2::ZERO],
        )?;
        let edge = group.attach(&mut world, ground, 0.)?[0];
        let body = world.create_defined_body(PhysicsBodyDefinition2D {
            body: Rigidbody2D { body_type: BodyType2D::Dynamic, ..Default::default() },
            pose: PhysicsPose2D { position: Vec2::new(0.02165947, 0.007217837), radians: 4.753928 },
            ..Default::default()
        })?;
        world.create_shape(body, geometry::PhysicsGeometry2D::rectangle(Vec2::new(0.135, 0.09))?, 1.)?;
        world.step(0.001);
        let hits = world.shape_contacts(edge)?;
        assert_eq!(hits.len(), 1);
        let points = hits[0].details.active_points();
        assert_eq!(points.len(), 2);
        for (position, separation) in [(Vec2::new(0.1172, -0.0620), -0.1439), (Vec2::new(0., -0.0644), -0.1488)] {
            assert!(points.iter().any(|p| p.point.abs_diff_eq(position, 0.0001)
                && (p.separation - separation).abs() < 0.0001), "{points:?}");
        }
        world.set_pose(body, PhysicsPose2D::at(Vec2::splat(3.)))?;
        world.step(0.001);
        assert!(world.shape_contacts(edge)?.is_empty());
        Ok(())
    }

    #[test]
    fn tilted_faces_keep_separate_signed_distances() -> Result<()> {
        let mut world = PhysicsWorld2D::new();
        world.set_gravity(Vec2::ZERO)?;
        let a = world.create_default_body()?;
        let b = world.create_defined_body(PhysicsBodyDefinition2D {
            body: Rigidbody2D {
                body_type: BodyType2D::Dynamic,
                ..Default::default()
            },
            pose: PhysicsPose2D {
                position: Vec2::X * 0.99,
                radians: 2_f32.to_radians(),
            },
            ..Default::default()
        })?;
        let square = geometry::PhysicsGeometry2D::polygon(vec![
            Vec2::new(-0.5, -0.5),
            Vec2::new(0.5, -0.5),
            Vec2::new(0.5, 0.5),
            Vec2::new(-0.5, 0.5),
        ])?;
        world.create_shape(a, square.clone(), 1.)?;
        world.create_shape(b, square, 1.)?;
        world.step(1. / 60.);
        let c = world.body_contacts_in(a, Global)?[0];
        let points = c.details.active_points();
        assert_eq!(points.len(), 2);
        for (p, (id, separation, point)) in points.iter().zip([
            (256, 0.0072, Vec2::new(0.5036, -0.5)),
            (515, -0.0271, Vec2::new(0.4864, 0.4822)),
        ]) {
            assert_eq!(p.id, id);
            assert!((p.separation - separation).abs() < 0.0001);
            assert!(p.point.abs_diff_eq(point, 0.0001));
        }
        Ok(())
    }

    #[test]
    fn approach_velocity_uses_the_remaining_gap_after_integration() -> Result<()> {
        let mut w = PhysicsWorld2D::new();
        w.set_gravity(Vec2::ZERO)?;
        let a = w.create_default_body()?;
        let b = w.create_defined_body(PhysicsBodyDefinition2D {
            body: Rigidbody2D {
                body_type: BodyType2D::Dynamic,
                initial_velocity: -Vec2::X,
                ..Default::default()
            },
            pose: PhysicsPose2D::at(Vec2::X * 1.0199),
            ..Default::default()
        })?;
        let circle = geometry::PhysicsGeometry2D::circle(Vec2::ZERO, 0.5)?;
        w.create_shape(a, circle.clone(), 1.)?;
        w.create_shape(b, circle, 1.)?;
        w.apply_mass_from_shapes(b)?;
        w.step(1. / 60.);
        assert!((w.pose(b)?.position.x - 1.003233).abs() < 2e-5);
        assert!((w.velocity(b)?.0.x + 0.194).abs() < 2e-4);
        let point = w.body_contacts_in(a, Global)?[0].details.active_points()[0];
        assert!((point.separation - 0.0199).abs() < 1e-5);
        assert!((point.normal_impulse - 0.6330).abs() < 2e-4);
        w.step(1. / 60.);
        assert!(w.velocity(b)?.0.x.abs() < 2e-4);
        Ok(())
    }

    #[test]
    fn native_witness_order_anchors_and_point_ids_for_faces_and_circles() -> Result<()> {
        for first_box in [false, true] {
            for second_box in [false, true] {
                let mut world = PhysicsWorld2D::new();
                world.set_gravity(Vec2::ZERO)?;
                let a = world.create_default_body()?;
                let b = world.create_defined_body(PhysicsBodyDefinition2D {
                    body: Rigidbody2D {
                        body_type: BodyType2D::Dynamic,
                        ..Default::default()
                    },
                    pose: PhysicsPose2D::at(Vec2::X * 1.01),
                    ..Default::default()
                })?;
                let shape = |is_box| {
                    if is_box {
                        geometry::PhysicsGeometry2D::polygon(vec![
                            Vec2::new(-0.5, -0.5),
                            Vec2::new(0.5, -0.5),
                            Vec2::new(0.5, 0.5),
                            Vec2::new(-0.5, 0.5),
                        ])
                    } else {
                        geometry::PhysicsGeometry2D::circle(Vec2::ZERO, 0.5)
                    }
                };
                let sa = world.create_shape(a, shape(first_box)?, 1.)?;
                let sb = world.create_shape(b, shape(second_box)?, 1.)?;
                for step in 0..2 {
                    world.step(1. / 60.);
                    let c = world.body_contacts_in(a, Global)?[0];
                    let reverse = !first_box && second_box;
                    assert_eq!(
                        (c.first, c.second),
                        if reverse { (sb, sa) } else { (sa, sb) }
                    );
                    assert_eq!(c.details.normal, if reverse { -Vec2::X } else { Vec2::X });
                    let points = c.details.active_points();
                    let ids = points.iter().map(|p| p.id).collect::<Vec<_>>();
                    assert_eq!(
                        ids,
                        if first_box && second_box {
                            vec![256, 515]
                        } else {
                            vec![0]
                        }
                    );
                    for p in points {
                        assert!(
                            (p.point.x - 0.505).abs() < 1e-5 && (p.separation - 0.01).abs() < 1e-5
                        );
                        assert!((p.anchor_a.x - c.details.normal.x * 0.505).abs() < 1e-5);
                        assert!((p.anchor_b.x + c.details.normal.x * 0.505).abs() < 1e-5);
                        assert_eq!(p.persisted, step == 1);
                    }
                }
            }
        }
        Ok(())
    }

    #[test]
    fn circles_report_pre_step_separation_and_retain_speculative_points() -> Result<()> {
        for (gap, velocity, expected) in [
            (0.0199, 0., vec![Some(0.0199); 5]),
            (0.0201, 0., vec![None; 5]),
            (
                0.01,
                -1.,
                vec![Some(0.01), Some(0.), Some(0.), Some(0.), Some(0.)],
            ),
            (
                0.01,
                1.,
                vec![
                    Some(0.01),
                    Some(0.0266667),
                    Some(0.0433333),
                    Some(0.06),
                    None,
                ],
            ),
        ] {
            let mut world = PhysicsWorld2D::new();
            world.set_gravity(Vec2::ZERO)?;
            let a = world.create_default_body()?;
            let b = world.create_defined_body(PhysicsBodyDefinition2D {
                body: Rigidbody2D {
                    body_type: BodyType2D::Dynamic,
                    initial_velocity: Vec2::X * velocity,
                    ..Default::default()
                },
                pose: PhysicsPose2D::at(Vec2::X * (1. + gap)),
                ..Default::default()
            })?;
            let shape = geometry::PhysicsGeometry2D::circle(Vec2::ZERO, 0.5)?;
            world.create_shape(a, shape.clone(), 1.)?;
            world.create_shape(b, shape, 1.)?;
            assert!(world.body_contacts_in(a, Global)?.is_empty());
            for (step, expected) in expected.into_iter().enumerate() {
                world.step(1. / 60.);
                let contacts = world.body_contacts_in(b, Global)?;
                assert_eq!(
                    contacts.len(),
                    usize::from(expected.is_some()),
                    "gap={gap} velocity={velocity} step={step}"
                );
                if let Some(separation) = expected {
                    assert!((contacts[0].manifold.depth + separation).abs() < 2e-5);
                }
                if velocity < 0. {
                    assert!((world.pose(b)?.position.x - 1.).abs() < 2e-5);
                }
            }
        }
        Ok(())
    }
}
