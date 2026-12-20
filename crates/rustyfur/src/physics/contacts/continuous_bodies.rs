use super::*;

pub(super) struct DeferredImpact(Entity, pub(super) f32);

pub(super) fn sweep_angle(full: f32, fraction: f32) -> f32 {
    let v = Vec2::X.lerp(Vec2::from_angle(full), fraction);
    v.y.atan2(v.x)
}

pub(super) mod rotating;

pub(in crate::physics) fn resolve_deferred_impacts(world: &mut World, bounce_threshold:f32) {
    let pending: Vec<_> = world
        .query::<&DeferredImpact>()
        .iter()
        .map(|(e, p)| (e, p.0))
        .collect();
    if pending.is_empty() {
        return;
    }
    let involved: BTreeSet<_> = pending.iter().flat_map(|&(a, b)| [a, b]).collect();
    let shapes: HashMap<_, _> = geometry_matching(world, None, |e| involved.contains(&e))
        .into_iter()
        .map(|g| (g.entity, g))
        .collect();
    let policy = super::super::policy::snapshot(world);
    for (body, target) in pending {
        let _ = world.remove_one::<DeferredImpact>(body);
        let (Some(a), Some(b)) = (shapes.get(&body), shapes.get(&target)) else {
            continue;
        };
        if a.trigger
            || b.trigger
            || !super::super::policy::allows(
                policy.as_deref(),
                body,
                a.settings,
                target,
                b.settings,
            )
        {
            continue;
        }
        let nearest = a
            .pieces
            .iter()
            .flat_map(|source| {
                b.pieces.iter().filter_map(move |dest| {
                    if !source.simulation_allows(dest)
                        || !source.accepts_edge_contact(dest, Vec2::ZERO)
                        || !dest.accepts_edge_contact(source, Vec2::ZERO)
                    {
                        return None;
                    }
                    let (normal, separation) = source.separation(dest);
                    (separation <= 0.00501).then(|| {
                        ContactManifold2D::new(
                            source,
                            dest,
                            normal,
                            (-separation).max(0.),
                            [Vec2::ZERO; 2],
                        )
                    })
                })
            })
            .max_by(|a, b| a.depth.total_cmp(&b.depth));
        if let Some(mut contact) = nearest {
            if super::super::policy::should_solve(policy.as_deref(), body, target, contact) {
                resolve_pair(world, a, b, &mut contact, bounce_threshold);
            }
        }
    }
}

pub(super) fn limit_travel(
    world: &mut World,
    previous: &HashMap<Entity, Transform>,
    dt: f32,
    defined: &BTreeSet<Entity>,
) -> BTreeSet<(Entity, Entity)> {
    let mut fast = BTreeSet::new();
    PhysicsQuery2D::visit_fast_bodies(world, dt, |body| {
        if defined.contains(&body) {
            fast.insert(body);
        }
    });
    let mut impacts = BTreeSet::new();
    if fast.is_empty() {
        return impacts;
    }
    let policy = super::super::policy::snapshot(world);
    let sources = geometry_matching(world, Some(previous), |e| fast.contains(&e));
    let targets = geometry(world, None);
    let travel: HashMap<_, _> = previous
        .iter()
        .filter_map(|(&e, t)| {
            world
                .get::<&Transform>(e)
                .ok()
                .map(|end| (e, (end.position - t.position).truncate()))
        })
        .collect();
    let bullet = |e| {
        world
            .get::<&crate::physics::world::BodyIntegration2D>(e)
            .is_ok_and(|settings| settings.fast_collisions_allowed)
    };
    let mut limits = Vec::new();
    for a in sources.iter().filter(|a| !a.trigger) {
        let displacement = travel[&a.entity];
        let angle = world
            .get::<&AngularVelocity2D>(a.entity)
            .map_or(0., |omega| {
                if a.settings.lock_rotation {
                    return 0.;
                }
                let mut step = omega.0 * dt * (-a.settings.angular_damping * dt).exp();
                if !world
                    .get::<&crate::physics::world::BodyIntegration2D>(a.entity)
                    .is_ok_and(|settings| settings.fast_rotation_allowed)
                {
                    let cap = std::f32::consts::FRAC_PI_4;
                    step = step.clamp(-cap, cap);
                }
                step.atan()
            });
        let pivot = world
            .get::<&crate::physics::BodyMassFrame2D>(a.entity)
            .map_or(a.position, |m| m.world_center(&previous[&a.entity]));
        let mut earliest = 1.;
        let mut target = None;
        for b in &targets {
            if b.entity == a.entity
                || b.trigger
                || bullet(b.entity)
                || (!bullet(a.entity) && previous.contains_key(&b.entity))
                || !super::super::policy::allows(
                    policy.as_deref(),
                    a.entity,
                    a.settings,
                    b.entity,
                    b.settings,
                )
            {
                continue;
            }
            for source in &a.pieces {
                for dest in &b.pieces {
                    let probe;
                    let moving = if source.vetoed(dest) && source.contact(dest).is_some() {
                        probe = source.center_probe();
                        if probe.contact(dest).is_some() {
                            continue;
                        }
                        &probe
                    } else {
                        if !source.simulation_allows(dest) || source.contact(dest).is_some() {
                            continue;
                        }
                        source
                    };
                    let hit = if angle != 0. {
                        rotating::impact(moving, dest, pivot, displacement, angle, earliest)
                    } else {
                        moving
                            .time_of_impact(dest, displacement)
                            .filter(|(_, normal)| displacement.dot(*normal) > 0.)
                    };
                    if let Some((t, normal)) = hit {
                        if t >= earliest {
                            continue;
                        }
                        let rotated = (angle != 0.)
                            .then(|| moving.repositioned(pivot, pivot, sweep_angle(angle, t)));
                        let patch = ContactManifold2D::new(
                            rotated.as_ref().unwrap_or(moving),
                            dest,
                            normal,
                            0.,
                            [displacement * t, Vec2::ZERO],
                        );
                        if !super::super::world::contact_callbacks::allow_impact(
                            world,
                            (a.entity, source.fixture_slot()),
                            (b.entity, dest.fixture_slot()),
                            patch,
                        ) {
                            continue;
                        }
                        if super::super::policy::should_solve(
                            policy.as_deref(),
                            a.entity,
                            b.entity,
                            patch,
                        ) {
                            earliest = t;
                            target = Some(b.entity);
                        }
                    }
                }
            }
        }
        if let Some(other) = target {
            limits.push((a.entity, other, displacement * earliest, earliest));
        }
    }
    for (body, target, delta, fraction) in limits {
        if let Ok(mut t) = world.get::<&mut Transform>(body) {
            t.position = previous[&body].position + delta.extend(0.);
        }
        let _ = world.insert_one(body, DeferredImpact(target, fraction));
        impacts.insert((body, target));
    }
    impacts
}
