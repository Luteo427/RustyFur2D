use super::{CollisionShape2D, paths::ConvexShape, shapes};
use crate::{
    components::{
        CapsuleCollider2D, CircleCollider2D, Collider2D, EdgeCollider2D, PolygonCollider2D,
        Rigidbody2D, Transform, TriggerZone2D, Velocity,
    },
    tiles::{Grid2D, Tilemap2D},
};
use glam::Vec2;
use hecs::{Entity, World};
use std::collections::{BTreeSet, HashMap};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TriggerEventKind2D {
    Enter,
    Exit,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TriggerEvent2D {
    pub kind: TriggerEventKind2D,
    pub trigger: Entity,
    pub other: Entity,
}

/// Reports entity pairs after each fixed step. At least one entity in a pair
/// has a Rigidbody2D or Velocity. Compound shapes report one event per pair.
#[derive(Default)]
pub struct TriggerTracker2D {
    active: BTreeSet<(Entity, Entity)>,
    stays: Vec<(Entity, Entity)>,
    events: Vec<TriggerEvent2D>,
    previous: HashMap<Entity, Transform>,
}

impl TriggerTracker2D {
    pub fn active_pairs(&self) -> impl ExactSizeIterator<Item=(Entity,Entity)> + '_ {
        self.active.iter().copied()
    }
    pub fn events(&self) -> &[TriggerEvent2D] {
        &self.events
    }
    /// Call before moving objects to also report crossings with no overlap at the end.
    pub fn begin_step(&mut self, world: &World) {
        self.previous.clear();
        if world.query::<&TriggerZone2D>().iter().next().is_some() {
            self.previous.extend(
                world
                    .query::<&Transform>()
                    .iter()
                    .map(|(entity, transform)| (entity, *transform)),
            );
        }
    }

    pub fn update(&mut self, world: &World) -> &[TriggerEvent2D] {
        self.update_selected(world, |_| true)
    }
    pub(super) fn retain_domain(&mut self, include: impl Fn(Entity) -> bool) {
        self.active.retain(|&(a,b)|include(a) && include(b));
    }
    pub(super) fn update_selected(&mut self, world: &World, include: impl Fn(Entity) -> bool) -> &[TriggerEvent2D] {
        let selected = |&(a,b): &(Entity, Entity)| include(a) && include(b);
        let mut next = collect_pairs(world);
        next.retain(selected);
        next.extend(self.active.iter().filter(|pair| !selected(pair)).copied());
        self.stays.clear();
        self.stays.extend(next.intersection(&self.active).copied().filter(selected));
        self.events.clear();
        self.events.extend(
            self.active
                .difference(&next)
                .map(|&(trigger, other)| TriggerEvent2D {
                    kind: TriggerEventKind2D::Exit,
                    trigger,
                    other,
                }),
        );
        self.events.extend(
            next.difference(&self.active)
                .map(|&(trigger, other)| TriggerEvent2D {
                    kind: TriggerEventKind2D::Enter,
                    trigger,
                    other,
                }),
        );
        for (trigger, other) in super::contacts::swept_trigger_pairs(world, &self.previous) {
            if selected(&(trigger, other)) && !self.active.contains(&(trigger, other)) && !next.contains(&(trigger, other)) {
                self.events.push(TriggerEvent2D {
                    kind: TriggerEventKind2D::Enter,
                    trigger,
                    other,
                });
                self.events.push(TriggerEvent2D {
                    kind: TriggerEventKind2D::Exit,
                    trigger,
                    other,
                });
            }
        }
        self.previous.clear();
        self.active = next;
        &self.events
    }

    pub fn stays(&self) -> &[(Entity, Entity)] {
        &self.stays
    }
    pub fn is_overlapping(&self, trigger: Entity, other: Entity) -> bool {
        self.active.contains(&(trigger, other))
    }

    /// Discard pairs without emitting exits when a play session or world ends.
    pub fn reset(&mut self) {
        self.active.clear();
        self.stays.clear();
        self.events.clear();
        self.previous.clear();
    }
}

fn collect_pairs(world: &World) -> BTreeSet<(Entity, Entity)> {
    let mut trigger_query =
        world.query::<(&TriggerZone2D, Option<&Rigidbody2D>, Option<&Velocity>)>();
    let mut zones = trigger_query.iter();
    let Some((_, (_, body, velocity))) = zones.next() else {
        return BTreeSet::new();
    };
    let moving_trigger = body.is_some()
        || velocity.is_some()
        || zones.any(|(_, (_, body, velocity))| body.is_some() || velocity.is_some());

    let mut objects = Vec::new();
    let mut geometry = world.query::<(
        &Transform,
        Option<&Collider2D>,
        Option<&CircleCollider2D>,
        Option<&CapsuleCollider2D>,
        Option<&PolygonCollider2D>,
        Option<&EdgeCollider2D>,
        Option<&crate::object_components::CompoundCollider2D>,
        Option<(&Grid2D, &Tilemap2D)>,
        Option<&TriggerZone2D>,
        Option<&Rigidbody2D>,
        Option<&Velocity>,
    )>();
    for (
        entity,
        (
            transform,
            box_collider,
            circle,
            capsule,
            polygon,
            edge,
            compound,
            tilemap,
            zone,
            body,
            velocity,
        ),
    ) in geometry.iter()
    {
        let moving = body.is_some() || velocity.is_some();
        if zone.is_none() && !moving && !moving_trigger {
            continue;
        }
        let position = transform.position.truncate();
        let settings = super::contacts::settings(world, entity);
        let mut pieces = shapes(box_collider, circle, capsule)
            .map(|shape| {
                if settings.follow_rotation {
                    Piece::Contour(ConvexShape::rotated_primitive(
                        *transform,
                        Vec2::ZERO,
                        shape,
                    ))
                } else {
                    Piece::Primitive(position, shape)
                }
            })
            .chain(ConvexShape::attached(*transform, Vec2::ZERO, polygon, edge).map(Piece::Contour))
            .chain(ConvexShape::compound(*transform, Vec2::ZERO, compound, false).map(Piece::Contour))
            .collect::<Vec<_>>();
        if let Some((grid, tilemap)) = tilemap {
            pieces.extend(
                tilemap
                    .obstacles(*grid, *transform)
                    .map(|(center, shape)| Piece::Primitive(center, shape.into())),
            );
            for polygon in tilemap.cell_contours(*grid) {
                pieces.extend(
                    ConvexShape::attached(*transform, Vec2::ZERO, Some(&polygon), None)
                        .map(Piece::Contour),
                );
            }
        }
        if let Some(bounds) = pieces.iter().map(Piece::bounds).reduce(Bounds::union) {
            objects.push(ObjectGeometry {
                entity,
                zone: zone.is_some(),
                moving,
                bounds,
                pieces,
                settings,
            });
        }
    }

    let policy = super::policy::snapshot(world);
    let mut overlaps = BTreeSet::new();
    for zone in objects.iter().filter(|object| object.zone) {
        for other in &objects {
            if zone.entity != other.entity
                && (zone.moving || other.moving)
                && zone.bounds.intersects(other.bounds)
                && super::policy::allows(
                    policy.as_deref(),
                    zone.entity,
                    zone.settings,
                    other.entity,
                    other.settings,
                )
                && zone
                    .pieces
                    .iter()
                    .any(|a| other.pieces.iter().any(|b| a.overlaps(b)))
            {
                overlaps.insert((zone.entity, other.entity));
            }
        }
    }
    overlaps
}

struct ObjectGeometry {
    entity: Entity,
    zone: bool,
    moving: bool,
    bounds: Bounds,
    pieces: Vec<Piece>,
    settings: super::contacts::CollisionSettings2D,
}

enum Piece {
    Primitive(Vec2, CollisionShape2D),
    Contour(ConvexShape),
}

impl Piece {
    fn bounds(&self) -> Bounds {
        match self {
            Self::Primitive(center, shape) => {
                let center = *center + shape.offset;
                let extent = shape.half_extents + Vec2::splat(shape.radius);
                Bounds {
                    min: center - extent,
                    max: center + extent,
                }
            }
            Self::Contour(shape) => {
                let (min, max) = shape.bounds();
                Bounds { min, max }
            }
        }
    }

    fn overlaps(&self, other: &Self) -> bool {
        if !self.bounds().intersects(other.bounds()) {
            return false;
        }
        match (self, other) {
            (Self::Contour(a), Self::Contour(b)) => a.overlaps(b),
            (Self::Primitive(center, a), Self::Contour(b))
            | (Self::Contour(b), Self::Primitive(center, a)) => {
                ConvexShape::primitive(*center, *a).overlaps(b)
            }
            (Self::Primitive(a_center, a), Self::Primitive(b_center, b)) => {
                let delta = (*a_center + a.offset - *b_center - b.offset).abs();
                let excess = (delta - a.half_extents - b.half_extents).max(Vec2::ZERO);
                let radius = a.radius + b.radius;
                excess.length_squared() <= radius * radius
            }
        }
    }
}

#[derive(Clone, Copy)]
struct Bounds {
    min: Vec2,
    max: Vec2,
}

impl Bounds {
    fn union(self, other: Self) -> Self {
        Self {
            min: self.min.min(other.min),
            max: self.max.max(other.max),
        }
    }

    fn intersects(self, other: Self) -> bool {
        self.min.cmple(other.max).all() && other.min.cmple(self.max).all()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        physics::{WorldObstacles2D, move_shape_in_world, step_bodies},
        tiles::Tile2D,
    };

    #[test]
    fn compound_trigger_emits_one_enter_and_one_exit_without_stopping_the_mover() {
        let mut world = World::new();
        let trigger = world.spawn((
            Transform::default(),
            TriggerZone2D,
            Collider2D {
                half_extents: Vec2::ONE,
            },
            CircleCollider2D {
                radius: 1.0,
                offset: Vec2::ZERO,
            },
        ));
        let shape = Collider2D {
            half_extents: Vec2::splat(0.2),
        };
        let actor = world.spawn((
            Transform::at(Vec2::NEG_X.extend(0.0) * 2.0),
            shape,
            Velocity(Vec2::X),
        ));
        world.spawn((Transform::default(), shape)); // stationary scenery should not emit events
        let mut tracker = TriggerTracker2D::default();
        assert!(tracker.update(&world).is_empty());

        let start = Vec2::new(-2.0, 0.0);
        let obstacles = WorldObstacles2D::for_entity(&world, actor);
        let end = move_shape_in_world(start, shape, Vec2::new(0.9, 0.0), &obstacles);
        assert_eq!(end, Vec2::new(-1.1, 0.0));
        world.get::<&mut Transform>(actor).unwrap().position = end.extend(0.0);
        assert_eq!(
            tracker.update(&world),
            &[TriggerEvent2D {
                kind: TriggerEventKind2D::Enter,
                trigger,
                other: actor
            }]
        );
        assert!(tracker.is_overlapping(trigger, actor));
        assert!(tracker.update(&world).is_empty());

        world.get::<&mut Transform>(actor).unwrap().position.x = 2.0;
        assert_eq!(
            tracker.update(&world),
            &[TriggerEvent2D {
                kind: TriggerEventKind2D::Exit,
                trigger,
                other: actor
            }]
        );
        assert!(!tracker.is_overlapping(trigger, actor));
        assert!(tracker.update(&world).is_empty());
    }

    #[test]
    fn concave_trigger_ignores_the_empty_notch_and_reports_overlap_with_an_arm() {
        let mut world = World::new();
        let trigger = world.spawn((
            Transform::default(),
            TriggerZone2D,
            PolygonCollider2D {
                extra_paths: Vec::new(),
                no_paths: false,
                points: vec![
                    Vec2::ZERO,
                    Vec2::new(4.0, 0.0),
                    Vec2::new(4.0, 1.0),
                    Vec2::ONE,
                    Vec2::new(1.0, 4.0),
                    Vec2::new(0.0, 4.0),
                ],
            },
        ));
        let actor = world.spawn((
            Transform::at(glam::vec3(2.5, 2.5, 0.0)),
            CircleCollider2D {
                radius: 0.35,
                offset: Vec2::ZERO,
            },
            Rigidbody2D::default(),
        ));
        let mut tracker = TriggerTracker2D::default();
        assert!(tracker.update(&world).is_empty());
        world.get::<&mut Transform>(actor).unwrap().position.x = 1.2;
        assert_eq!(
            tracker.update(&world),
            &[TriggerEvent2D {
                kind: TriggerEventKind2D::Enter,
                trigger,
                other: actor
            }]
        );
        world.despawn(actor).unwrap();
        assert_eq!(
            tracker.update(&world),
            &[TriggerEvent2D {
                kind: TriggerEventKind2D::Exit,
                trigger,
                other: actor
            }]
        );
    }

    #[test]
    fn tilemap_trigger_detects_only_enabled_cells() {
        let mut tiles = Tilemap2D {
            collider: true,
            ..Default::default()
        };
        tiles.cells.insert([0, 0], Tile2D::default());
        let mut world = World::new();
        let trigger = world.spawn((
            Transform::default(),
            TriggerZone2D,
            Grid2D::default(),
            tiles,
        ));
        let actor = world.spawn((
            Transform::at(glam::vec3(0.5, 0.5, 0.0)),
            Collider2D {
                half_extents: Vec2::splat(0.1),
            },
            Velocity(Vec2::ZERO),
        ));
        let mut tracker = TriggerTracker2D::default();
        assert_eq!(
            tracker.update(&world),
            &[TriggerEvent2D {
                kind: TriggerEventKind2D::Enter,
                trigger,
                other: actor
            }]
        );
        world.get::<&mut Tilemap2D>(trigger).unwrap().collider = false;
        assert_eq!(
            tracker.update(&world),
            &[TriggerEvent2D {
                kind: TriggerEventKind2D::Exit,
                trigger,
                other: actor
            }]
        );
        tracker.reset();
        assert!(tracker.update(&world).is_empty());
    }

    #[test]
    fn moving_trigger_passes_through_a_static_box() {
        let mut world = World::new();
        let collider = Collider2D {
            half_extents: Vec2::splat(0.25),
        };
        let obstacle = world.spawn((Transform::default(), collider));
        let trigger = world.spawn((
            Transform::at(glam::vec3(-1.0, 0.0, 0.0)),
            collider,
            TriggerZone2D,
            Rigidbody2D {
                gravity_scale: 0.0,
                ..Default::default()
            },
            Velocity(Vec2::X),
        ));
        let mut tracker = TriggerTracker2D::default();
        step_bodies(&mut world, 1.0);
        assert_eq!(world.get::<&Transform>(trigger).unwrap().position.x, 0.0);
        assert_eq!(
            tracker.update(&world),
            &[TriggerEvent2D {
                kind: TriggerEventKind2D::Enter,
                trigger,
                other: obstacle
            }]
        );
        step_bodies(&mut world, 1.0);
        assert_eq!(world.get::<&Transform>(trigger).unwrap().position.x, 1.0);
        assert_eq!(
            tracker.update(&world),
            &[TriggerEvent2D {
                kind: TriggerEventKind2D::Exit,
                trigger,
                other: obstacle
            }]
        );
    }
}
