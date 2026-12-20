mod legacy_distance;
mod target_rotation;
pub(super) use target_rotation::sweep_rotation_target;
use super::{paths::ConvexShape, shapes};
use crate::{
    components::{
        BodyType2D, CapsuleCollider2D, CircleCollider2D, Collider2D, EdgeCollider2D,
        PolygonCollider2D, Rigidbody2D, Transform, TriggerZone2D, Velocity,
    },
    network::RemoteAuthority2D,
    object_components::CompoundCollider2D,
    tiles::{Grid2D, Tilemap2D},
};
use glam::{Quat, Vec2};
use hecs::{Entity, World};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeSet, HashMap};

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ColliderOffsets2D {
    pub box_offset: Vec2,
    pub polygon: Vec2,
    pub edge: Vec2,
    pub compound: Vec2,
    pub tilemap: Vec2,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct CollisionSettings2D {
    pub friction_combine: Option<super::MaterialCombine2D>,
    pub bounce_combine: Option<super::MaterialCombine2D>,
    pub layer: u8,
    pub mask: u32,
    pub group_index: i32,
    pub friction: f32,
    pub restitution: f32,
    pub initial_angular_velocity: f32,
    pub angular_damping: f32,
    pub lock_rotation: bool,
    pub follow_rotation: bool,
    pub full_kinematic_contacts: bool,
    pub body_include_layers: u32,
    pub body_exclude_layers: u32,
    pub offsets: ColliderOffsets2D,
    pub trigger_by_kind: [Option<bool>; 7],
    pub disabled_colliders: u8,
}

impl Default for CollisionSettings2D {
    fn default() -> Self {
        Self {
            layer: 0,
            friction_combine: None,
            bounce_combine: None,
            mask: u32::MAX,
            group_index: 0,
            friction: 0.0,
            restitution: 0.0,
            initial_angular_velocity: 0.0,
            angular_damping: 0.0,
            lock_rotation: true,
            follow_rotation: false,
            full_kinematic_contacts: false,
            body_include_layers: 0,
            body_exclude_layers: 0,
            offsets: Default::default(),
            trigger_by_kind: [None; 7],
            disabled_colliders: 0,
        }
    }
}

impl CollisionSettings2D {
    pub fn set_collider_enabled(&mut self, kind: ColliderKind2D, enabled: bool) {
        let bit = 1 << kind as usize;
        if enabled { self.disabled_colliders &= !bit; } else { self.disabled_colliders |= bit; }
    }

    pub fn set_collider_trigger(&mut self, kind: ColliderKind2D, value: Option<bool>) {
        self.trigger_by_kind[kind as usize] = value;
    }

    pub fn collider_is_trigger(&self, kind: ColliderKind2D, entity_trigger: bool) -> bool {
        self.trigger_by_kind[kind as usize].unwrap_or(entity_trigger)
    }

    pub fn validate(self) -> anyhow::Result<()> {
        anyhow::ensure!(
            [self.offsets.box_offset, self.offsets.polygon, self.offsets.edge, self.offsets.compound, self.offsets.tilemap].iter().all(|v| v.is_finite())
                && self.layer < 32
                && (0.0..=1.0).contains(&self.friction)
                && (0.0..=1.0).contains(&self.restitution)
                && (-1000.0..=1000.0).contains(&self.initial_angular_velocity)
                && (0.0..=100.0).contains(&self.angular_damping),
            "Invalid 2D collision settings"
        );
        Ok(())
    }

    pub(super) fn allows(self, other: Self) -> bool {
        let filter = |s: Self| {
            super::ShapeContactFilter2D::new(
                super::PhysicsMask(1 << s.layer.min(31)),
                s.mask.into(),
                s.group_index,
            )
        };
        filter(self).can_contact(filter(other))
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct AngularVelocity2D(pub f32);

pub(super) struct CollisionThreshold(pub f32);

#[derive(Clone, Copy, Debug, Default)]
pub struct BodySleep2D {
    pub(super) quiet: f32,
    pub(super) forced: bool,
    pub(super) threshold: Option<f32>,
    pub(super) auto_sleep_disabled: bool,
}

impl BodySleep2D {
    pub fn threshold(self) -> f32 {
        self.threshold.unwrap_or(0.05)
    }
    pub fn is_sleeping(self) -> bool {
        self.quiet >= 0.5
    }
    pub fn wake(&mut self) {
        self.forced = false;
        self.quiet = 0.0;
    }
}

pub(super) fn settings(world: &World, entity: Entity) -> CollisionSettings2D {
    world
        .get::<&CollisionSettings2D>(entity)
        .map_or_else(|_| CollisionSettings2D::default(), |settings| *settings)
}

mod touching;
mod continuous_bodies;
mod soft;
mod recycling;
mod surface;
pub(super) use recycling::{ContactCache, RecyclingOverride, body_allows};
pub(super) use continuous_bodies::resolve_deferred_impacts;
pub use touching::{ColliderCollisionEvent2D,TouchingSelection2D,ColliderContactPoint2D};
mod collider_queries;
mod shape_hash;
mod tile_cache;
mod inspection;
pub use inspection::{BodyCast2D, ColliderInspection2D, ColliderShapeSet2D, ShapeBounds3};
mod overlap_regions;
mod region_casts;
pub use region_casts::{RegionCast2D, RegionCastHit2D};
pub use overlap_regions::OverlapRegion2D;
pub use collider_queries::{ColliderDistance2D, ColliderHit2D, ColliderKey2D, ColliderKind2D, ColliderRayOptions2D};

use crate::hierarchy::component_lookup::ComponentRevisions;
use crate::object_reference::JsonObjectRef;

/// A tilemap collider depends on both the cells and their grid.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct ColliderRevision(JsonObjectRef, JsonObjectRef);

impl ColliderRevision {
    fn read(revisions: &ComponentRevisions, kind: ColliderKind2D) -> Self {
        use std::any::type_name;
        let name = match kind {
            ColliderKind2D::Box => type_name::<Collider2D>(),
            ColliderKind2D::Circle => type_name::<CircleCollider2D>(),
            ColliderKind2D::Capsule => type_name::<CapsuleCollider2D>(),
            ColliderKind2D::Polygon => type_name::<PolygonCollider2D>(),
            ColliderKind2D::Edge => type_name::<EdgeCollider2D>(),
            ColliderKind2D::Compound => type_name::<CompoundCollider2D>(),
            ColliderKind2D::Tilemap => type_name::<Tilemap2D>(),
        };
        let grid = if kind == ColliderKind2D::Tilemap {
            revisions.current(type_name::<Grid2D>(), None)
        } else {
            JsonObjectRef::default()
        };
        Self(revisions.current(name, None), grid)
    }

    fn matches(self, key: ColliderKey2D, world: &World) -> bool {
        key.exists(world) && self == world.get::<&ComponentRevisions>(key.entity)
            .map(|r| Self::read(&r, key.kind)).unwrap_or_default()
    }
}

impl Geometry {
    fn revision(&self, kind: ColliderKind2D) -> ColliderRevision {
        self.revisions.as_deref().map(|r| ColliderRevision::read(r, kind)).unwrap_or_default()
    }
}

struct Geometry {
    revisions: Option<Box<ComponentRevisions>>,
    position: Vec2,
    rotation: f32,
    depth: f32,
    entity: Entity,
    pieces: Vec<ConvexShape>,
    component_ends: [usize; 7],
    trigger: bool,
    has_body: bool,
    contact_body_type: BodyType2D,
    contact_owner:Entity,
    moving: bool,
    settings: CollisionSettings2D,
}

/// A child collider inherits contact mode and body-level masks from its nearest rigid body.
fn contact_body_settings(
    world: &World,
    entity: Entity,
    body: Option<&Rigidbody2D>,
    settings: &mut CollisionSettings2D,
) -> (Entity,BodyType2D) {
    if let Some(body) = body {
        return (entity,body.body_type);
    }
    settings.full_kinematic_contacts = false;
    settings.body_include_layers = 0;
    settings.body_exclude_layers = 0;
    let mut cursor = entity;
    let mut seen = std::collections::HashSet::new();
    while let Ok(parent) = world.get::<&crate::components::SceneParent>(cursor) {
        cursor = parent.0;
        if !seen.insert(cursor) {
            break;
        }
        if let Ok(body) = world.get::<&Rigidbody2D>(cursor) {
            if let Ok(parent_settings) = world.get::<&CollisionSettings2D>(cursor) {
                settings.full_kinematic_contacts = parent_settings.full_kinematic_contacts;
                settings.body_include_layers = parent_settings.body_include_layers;
                settings.body_exclude_layers = parent_settings.body_exclude_layers;
            }
            return (cursor,body.body_type);
        }
    }
    (entity,BodyType2D::Static)
}

pub(super) fn attached_parts(world:&World)->Vec<(Entity,Entity,Vec<ConvexShape>)>{
    geometry(world,None).into_iter().filter(|o|o.contact_owner!=o.entity).map(|o|{
        let mut parts=Vec::new();
        for (key,shapes) in o.components(){
            if !o.settings.collider_is_trigger(key.kind,o.trigger){
                parts.extend(shapes.iter().map(|p|p.repositioned(Vec2::ZERO,Vec2::ZERO,0.)));
            }
        }
        (o.entity,o.contact_owner,parts)
    }).collect()
}

fn geometry(world: &World, previous: Option<&HashMap<Entity, Transform>>) -> Vec<Geometry> {
    geometry_matching(world, previous, |_| true)
}

fn geometry_matching(world: &World, previous: Option<&HashMap<Entity, Transform>>, include: impl FnMut(Entity)->bool) -> Vec<Geometry> {
    geometry_with_triggers(world, previous, false, include)
}

fn geometry_with_triggers(
    world: &World,
    previous: Option<&HashMap<Entity, Transform>>,
    include_triggers: bool,
    include: impl FnMut(Entity) -> bool,
) -> Vec<Geometry> {
    geometry_and_ray_origins(world, previous, include_triggers, include, None,None)
}

fn geometry_and_ray_origins(
    world: &World,
    previous: Option<&HashMap<Entity, Transform>>,
    include_triggers: bool,
    mut include: impl FnMut(Entity) -> bool,
    mut ray_origins: Option<&mut HashMap<ColliderKey2D, Vec2>>,
    tile_override:Option<&Tilemap2D>,
) -> Vec<Geometry> {
    let mut query = world
        .query::<(
            &Transform,
            Option<&Collider2D>,
            Option<&CircleCollider2D>,
            Option<&CapsuleCollider2D>,
            Option<&PolygonCollider2D>,
            Option<&EdgeCollider2D>,
            Option<&CompoundCollider2D>,
            Option<(&Grid2D, &Tilemap2D)>,
            Option<&TriggerZone2D>,
            Option<&Rigidbody2D>,
            Option<&Velocity>,
            Option<&CollisionSettings2D>,
        )>()
        .without::<&crate::motion::InactiveSceneObject>();
    let mut output = Vec::new();
    for (
        entity,
        (t, a, b, c, polygon, edge, compound, tilemap, trigger, body, velocity, settings),
    ) in query.iter()
    {
        if !include(entity) {
            continue;
        }
        let children=body.and_then(|_|world.get::<&super::simulation_layers::AttachedBodyParts>(entity).ok());
        if children.is_none() && a.is_none()
            && b.is_none()
            && c.is_none()
            && polygon.is_none()
            && edge.is_none()
            && compound.is_none()
            && tilemap.is_none()
        {
            continue;
        }
        let t = previous
            .and_then(|positions| positions.get(&entity))
            .unwrap_or(t);
        let center = t.position.truncate();
        let mut settings = settings.copied().unwrap_or_default();
        let (contact_owner,contact_body_type) = contact_body_settings(world, entity, body, &mut settings);
        let offsets = settings.offsets;
        let matrix = t.matrix();
        let world_offsets = [
            offsets.box_offset,
            b.map_or(Vec2::ZERO, |v| v.offset),
            c.map_or(Vec2::ZERO, |v| v.offset),
            offsets.polygon,
            offsets.edge,
            offsets.compound,
            offsets.tilemap,
        ]
        .map(|v| matrix.transform_vector3(v.extend(0.)).truncate());
        if let Some(origins) = ray_origins.as_deref_mut() {
            use ColliderKind2D::*;
            for (kind, present) in [
                (Box, a.is_some()),
                (Circle, b.is_some()),
                (Capsule, c.is_some()),
                (Polygon, polygon.is_some()),
                (Edge, edge.is_some()),
                (Compound, compound.is_some()),
                (Tilemap, tilemap.is_some()),
            ] {
                if present {
                    origins.insert(
                        ColliderKey2D { entity, kind },
                        center + world_offsets[kind as usize],
                    );
                }
            }
        }
        let mut pieces = shapes(a, b, c)
            .map(|shape| {
                if settings.follow_rotation {
                    ConvexShape::rotated_primitive(*t, Vec2::ZERO, shape)
                } else {
                    ConvexShape::primitive(center, shape)
                }
            })
            .collect::<Vec<_>>();
        let boxes = usize::from(a.is_some());
        let circles = boxes + usize::from(b.is_some());
        let capsules = pieces.len();
        pieces.extend(ConvexShape::attached(*t, Vec2::ZERO, polygon, None));
        let polygons = pieces.len();
        pieces.extend(ConvexShape::attached(*t, Vec2::ZERO, None, edge));
        let edges = pieces.len();
        pieces.extend(ConvexShape::compound(
            *t,
            Vec2::ZERO,
            compound,
            include_triggers,
        ));
        if let Some(children)=children{
            pieces.extend(children.at(*t,world_offsets[ColliderKind2D::Compound as usize]));
        }
        let compounds = pieces.len();
        if let Some((grid, tilemap)) = tilemap {
            let tilemap=tile_override.unwrap_or(tilemap);
            pieces.extend(
                tilemap
                    .obstacles(*grid, *t)
                    .map(|(position, shape)| ConvexShape::primitive(position, shape.into())),
            );
            for polygon in tilemap.cell_contours(*grid) {
                pieces.extend(ConvexShape::attached(*t, Vec2::ZERO, Some(&polygon), None));
            }
        }
        if !pieces.is_empty() {
            let mut component_ends = [
                boxes,
                circles,
                capsules,
                polygons,
                edges,
                compounds,
                pieces.len(),
            ];
            let mut start = 0;
            for (kind, &end) in component_ends.iter().enumerate() {
                // Circle and capsule geometry constructors already apply their authored offsets.
                if kind != ColliderKind2D::Circle as usize
                    && kind != ColliderKind2D::Capsule as usize
                    && world_offsets[kind] != Vec2::ZERO
                {
                    for piece in &mut pieces[start..end] {
                        piece.translate(world_offsets[kind]);
                    }
                }
                start = end;
            }
            if settings.disabled_colliders != 0 {
                for kind in (0..component_ends.len()).rev() {
                    if settings.disabled_colliders & (1 << kind) != 0 {
                        let first = if kind == 0 {
                            0
                        } else {
                            component_ends[kind - 1]
                        };
                        let count = component_ends[kind] - first;
                        pieces.drain(first..component_ends[kind]);
                        for end in &mut component_ends[kind..] {
                            *end -= count;
                        }
                    }
                }
                if pieces.is_empty() {
                    continue;
                }
            }
            output.push(Geometry {
                revisions: world.get::<&ComponentRevisions>(entity).ok().map(|r| Box::new((*r).clone())),
                position: center,
                rotation: t.rotation.to_euler(glam::EulerRot::XYZ).2,
                depth: t.position.z,
                entity,
                component_ends,
                pieces,
                trigger: trigger.is_some(),
                has_body: body.is_some(),
                contact_body_type,
                contact_owner,
                moving: body.map_or(velocity.is_some(), |body| {
                    body.body_type != BodyType2D::Static
                }),
                settings,
            });
        }
    }
    output.sort_unstable_by_key(|object| object.entity);
    output
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RayHit2D {
    revision: ColliderRevision,
    pub entity: Entity,
    pub kind: ColliderKind2D,
    pub distance: f32,
    pub fraction: f32,
    pub point: Vec2,
    pub normal: Vec2,
}
impl RayHit2D {
    fn cast_fraction(distance: f32, limit: f32) -> f32 {
        if limit.is_infinite() || limit == 0. {
            distance
        } else {
            distance / limit
        }
    }

    pub fn has_collider(self, world: &World) -> bool {
        self.revision.matches(ColliderKey2D { entity: self.entity, kind: self.kind }, world)
    }

    /// Unity-style comparison, including the positive result for two stale hits.
    pub fn compare_to(self, other: Self, world: &World) -> i32 {
        compare_hit_fractions(self.has_collider(world).then_some(self.fraction),
            other.has_collider(world).then_some(other.fraction))
    }
}
fn compare_hit_fractions(first: Option<f32>, second: Option<f32>) -> i32 {
    let Some(a) = first else { return 1; };
    let Some(b) = second else { return -1; };
    match a.partial_cmp(&b) {
        Some(std::cmp::Ordering::Less) => -1,
        Some(std::cmp::Ordering::Greater) => 1,
        Some(std::cmp::Ordering::Equal) => 0,
        None => b.is_nan() as i32 - a.is_nan() as i32,
    }
}

#[derive(Clone, Copy, Debug)]
pub struct PhysicsFilter2D {
    pub mask: u32,
    pub include_triggers: bool,
    pub ignore: Option<Entity>,
}

impl PhysicsFilter2D {
    pub fn clear_layer_mask(&mut self) {
        self.mask = u32::MAX;
    }

    pub fn filters_layer(self, layer: u8) -> bool {
        self.mask & (1 << layer.min(31)) == 0
    }

    pub fn filters_entity_layer(self, world: &World, entity: Entity) -> bool {
        self.filters_layer(settings(world, entity).layer)
    }

    pub fn filters_trigger(self, is_trigger: bool) -> bool {
        is_trigger && !self.include_triggers
    }

    pub fn filters_entity_trigger(self, world: &World, entity: Entity) -> bool {
        self.filters_trigger(world.get::<&TriggerZone2D>(entity).is_ok())
    }
}
impl Default for PhysicsFilter2D {
    fn default() -> Self {
        Self {
            mask: u32::MAX,
            include_triggers: false,
            ignore: None,
        }
    }
}

/// Optional query ranges. Overlap queries use depth only because they have no hit normal.
#[derive(Clone, Copy, Debug, Default)]
pub struct ContactRanges2D {
    depth: Option<[f32; 2]>,
    normal: Option<[f32; 2]>,
    pub outside_depth: bool,
    pub outside_normal: bool,
}

impl ContactRanges2D {
    pub fn set_depth(&mut self, min: f32, max: f32) -> anyhow::Result<()> {
        anyhow::ensure!(
            !min.is_nan() && !max.is_nan() && min <= max,
            "Invalid depth range"
        );
        self.depth = Some([min, max]);
        Ok(())
    }
    pub fn clear_depth(&mut self) {
        self.depth = None;
    }
    pub fn filters_depth(self, z: f32) -> bool {
        self.depth
            .is_some_and(|[lo, hi]| (lo..=hi).contains(&z) == self.outside_depth)
    }
    /// Inclusive counterclockwise interval in degrees from +X. An interval crossing zero is supported.
    pub fn set_normal_angle(&mut self, min: f32, max: f32) -> anyhow::Result<()> {
        anyhow::ensure!(min.is_finite() && max.is_finite(), "Invalid normal range");
        self.normal = Some(if (max - min).abs() >= 360. {
            [0., 360.]
        } else {
            [min.rem_euclid(360.), max.rem_euclid(360.)]
        });
        Ok(())
    }
    pub fn clear_normal_angle(&mut self) {
        self.normal = None;
    }
    pub fn filters_normal_angle(self, degrees: f32) -> bool {
        self.normal.is_some_and(|[lo, hi]| {
            let a = degrees.rem_euclid(360.);
            let inside = if lo <= hi {
                (lo..=hi).contains(&a)
            } else {
                a >= lo || a <= hi
            };
            inside == self.outside_normal
        })
    }
    pub fn filters_normal(self, n: Vec2) -> bool {
        self.filters_normal_angle(n.y.atan2(n.x).to_degrees())
    }
}

/// Planar collider mesh. Entity-wide geometry can also contain line segments.
#[derive(Clone, Debug, Default)]
pub struct ColliderMesh2D {
    pub vertices: Vec<Vec2>,
    pub triangles: Vec<[usize; 3]>,
    pub edges: Vec<[usize; 2]>,
}

mod mesh_union;
mod ray_order;
impl ColliderMesh2D {
    fn append_outline(&mut self, outline: Vec<Vec2>, use_delaunay: bool) {
        let start = self.vertices.len();
        if outline.len() == 2 {
            self.edges.push([start, start + 1]);
        }
        if use_delaunay && outline.len() > 3 {
            let mut triangles: Vec<_> = outline[1..].windows(2)
                .map(|pair| [outline[0], pair[0], pair[1]]).collect();
            crate::polygon::refine_delaunay(&mut triangles);
            let key = |p: Vec2| p.to_array().map(f32::to_bits);
            let indices: HashMap<_, _> = outline.iter().enumerate()
                .map(|(i, &p)| (key(p), start + i)).collect();
            self.triangles.extend(triangles.into_iter().map(|t| t.map(|p| indices[&key(p)])));
        } else {
            for i in 2..outline.len() {
                self.triangles.push([start, start + i - 1, start + i]);
            }
        }
        self.vertices.extend(outline);
    }
}

pub struct PhysicsQuery2D {
    tile_cache:tile_cache::TileCache,
    scope: Option<Box<dyn Fn(&World,Entity)->bool + Send + Sync>>,
    policy: Option<std::sync::Arc<super::policy::CollisionPolicy>>,
    pub ranges: ContactRanges2D,
    pub queries_hit_triggers: bool,
    ray_origins: HashMap<ColliderKey2D, Vec2>,
    objects: Vec<Geometry>,
    ray_order: std::sync::OnceLock<ray_order::RayOrder>,
    indices_by_depth: std::sync::OnceLock<Vec<usize>>,
}

impl PhysicsQuery2D {
    pub(super) fn visit_fast_bodies(world: &World, dt: f32, mut visit: impl FnMut(Entity)) {
        let speeds = world.query::<(&Rigidbody2D, &Velocity, &AngularVelocity2D)>()
            .iter().filter_map(|(e, (body, linear, angular))| {
                (body.body_type == BodyType2D::Dynamic && (linear.0 != Vec2::ZERO || angular.0 != 0.))
                    .then_some((e, (linear.0.length(), angular.0.abs())))
            }).collect::<HashMap<_, _>>();
        if speeds.is_empty() { return; }
        for object in geometry_with_triggers(world, None, true, |e| speeds.contains_key(&e)) {
            let (linear, angular) = speeds[&object.entity];
            let center = super::world_center_of_mass(world, object.entity).unwrap_or(object.position);
            let min = object.pieces.iter().map(ConvexShape::min_extent).fold(f32::INFINITY, f32::min);
            let max = if angular > 0. {
                object.pieces.iter().map(|p| p.max_distance_from(center)).fold(0., f32::max)
            } else { 0. };
            // Even a zero-thickness segment has a minimum travel threshold of one linear slop.
            let fraction = world.get::<&CollisionThreshold>(object.entity).map_or(0.5, |value| value.0);
            let threshold = (fraction * min).max(0.005);
            if dt * (linear + angular * max) > threshold.next_up() {
                visit(object.entity);
            }
        }
    }

    pub(super) fn body_proxy_bounds(
        &self, entity: Entity, mut proxy_margin: impl FnMut(ColliderKind2D, usize, usize) -> Option<f32>,
    ) -> Option<super::geometry::PhysicsBounds2D> {
        let mut result: Option<super::geometry::PhysicsBounds2D> = None;
        for (key, pieces) in self.object(entity)?.components() {
            for (i, piece) in pieces.iter().enumerate() {
                let bounds = if let Some(margin) = proxy_margin(key.kind, i, pieces.len()) {
                    let (min, max) = piece.bounds();
                    super::geometry::PhysicsBounds2D::new(min - Vec2::splat(margin), max + Vec2::splat(margin))
                } else {
                    super::geometry::PhysicsBounds2D::new(Vec2::ZERO, Vec2::ZERO)
                };
                result = Some(result.map_or(bounds, |previous| previous.union(bounds)));
            }
        }
        result
    }

    pub(super) fn body_extent(world: &World, entity: Entity, world_center: Vec2) -> f32 {
        geometry_with_triggers(world, None, true, |id| id == entity).iter()
            .flat_map(|g| &g.pieces)
            .map(|part| part.max_distance_from(world_center))
            .fold(0., f32::max)
    }
    /// Captures collider geometry for making several queries without rebuilding it.
    pub fn new(world: &World) -> Self {
        let mut ray_origins = HashMap::new();
        let objects = geometry_and_ray_origins(world,None,true,|_|true,Some(&mut ray_origins),None);
        Self {
            tile_cache:tile_cache::TileCache::snapshot(world),
            ray_origins,
            scope: None,
            objects,
            ray_order: Default::default(),
            indices_by_depth: Default::default(),
            policy: super::policy::snapshot(world),
            ranges: Default::default(),
            queries_hit_triggers: true,
        }
    }
    pub(crate) fn scoped(world:&World, include:impl Fn(&World,Entity)->bool + Send + Sync + 'static) -> Self {
        let mut ray_origins = HashMap::new();
        let objects = geometry_and_ray_origins(world,None,true,|e| include(world,e),Some(&mut ray_origins),None);
        Self {
            tile_cache:tile_cache::TileCache::snapshot(world),
            objects, ray_origins,
            scope: Some(Box::new(include)),
            ray_order: Default::default(),
            indices_by_depth: Default::default(),
            policy: super::policy::snapshot(world),
            ranges: Default::default(),
            queries_hit_triggers: true,
        }
    }

    /// Refresh this query snapshot after changing transforms, colliders or layer rules.
    pub fn sync_transforms(&mut self, world: &World) {
        self.ray_origins.clear();
        self.objects = geometry_and_ray_origins(world,None,true, |e| self.scope.as_ref().is_none_or(|f| f(world,e)), Some(&mut self.ray_origins),None);
        self.tile_cache=tile_cache::TileCache::snapshot(world);
        self.indices_by_depth.take();
        if let Some(previous) = self.ray_order.take() {
            self.ray_order = previous.refresh(&self.objects,world).into();
        }
        self.policy = super::policy::snapshot(world);
    }
    /// Rebuild the selected tilemap's query geometry after painting, clearing, or disabling its collider.
    pub fn process_tilemap_changes(&mut self, world:&World, owner:Entity) {
        self.ray_origins.retain(|key,_| key.entity != owner);
        let projected=self.tile_cache.process(world,owner);
        let fresh = geometry_and_ray_origins(world,None,true,
            |e| e == owner && self.scope.as_ref().is_none_or(|f|f(world,e)),Some(&mut self.ray_origins),projected.as_ref()).pop();
        match (self.objects.binary_search_by_key(&owner, |o|o.entity),fresh) {
            (Ok(i), Some(object)) => self.objects[i] = object,
            (Ok(i), None) => { self.objects.remove(i); }
            (Err(i), Some(object)) => self.objects.insert(i, object),
            (Err(_), None) => return,
        }
        self.indices_by_depth.take();
        if let Some(previous) = self.ray_order.take() {
            self.ray_order = previous.refresh(&self.objects,world).into();
        }
    }

    fn filtered(&self, filter: PhysicsFilter2D) -> impl Iterator<Item = &Geometry> {
        self.objects.iter().filter(move |object| self.accepts(object,filter))
    }

    fn accepts(&self, object:&Geometry, filter:PhysicsFilter2D) -> bool {
        !self.ranges.filters_depth(object.depth)
                && !filter.filters_trigger(object.trigger)
                && filter.ignore != Some(object.entity)
                && !filter.filters_layer(object.settings.layer)
    }

    fn object(&self, entity: Entity) -> Option<&Geometry> {
        let index = self
            .objects
            .binary_search_by_key(&entity, |o| o.entity)
            .ok()?;
        self.objects.get(index)
    }

    pub fn bounds(&self, e: Entity) -> Option<super::geometry::PhysicsBounds2D> {
        self.object(e)?
            .pieces
            .iter()
            .map(|p| {
                let (min, max) = p.bounds();
                super::geometry::PhysicsBounds2D { min, max }
            })
            .reduce(|a, b| a.union(b))
    }
    pub fn collider_mesh(&self, entity: Entity, round_segments: usize) -> Option<ColliderMesh2D> {
        if !(3..=256).contains(&round_segments) {
            return None;
        }
        let mut mesh = ColliderMesh2D::default();
        for part in &self.object(entity)?.pieces {
            mesh.append_outline(part.mesh_outline(round_segments), false);
        }
        Some(mesh)
    }

    /// Builds filled triangles for one collider. Geometry without a rigid body
    /// is already in world space. Round outlines use the given segment count.
    pub fn component_mesh(
        &self,
        key: ColliderKey2D,
        use_body_position: bool,
        use_body_rotation: bool,
        round_segments: usize,
    ) -> Option<ColliderMesh2D> {
        self.component_mesh_with_triangulation(
            key, use_body_position, use_body_rotation, round_segments, true,
        )
    }

    /// Optionally refines the triangulation of each convex outline using edge flips.
    pub fn component_mesh_with_triangulation(
        &self,
        key: ColliderKey2D,
        use_body_position: bool,
        use_body_rotation: bool,
        round_segments: usize,
        use_delaunay: bool,
    ) -> Option<ColliderMesh2D> {
        if !(3..=256).contains(&round_segments) {
            return None;
        }
        let object = self.object(key.entity)?;
        let (_, pieces) = object.components().find(|(component, _)| *component == key)?;
        let mut mesh = ColliderMesh2D::default();
        if key.kind == ColliderKind2D::Edge {
            let first = pieces.first()?.core().0.first()?;
            let last = pieces.last()?.core().0.last()?;
            let radius = pieces[0].core().1;
            if first != last {
                if radius == 0. {return None;}
                mesh.append_union(pieces, round_segments, use_delaunay);
            } else {
                let points = pieces.iter().flat_map(|p| p.core().0.iter().copied()).collect();
                let hull = ConvexShape::new(super::paths::convex_hull(points), radius);
                mesh.append_outline(hull.mesh_outline(round_segments), use_delaunay);
            }
        } else if key.kind == ColliderKind2D::Compound {
            mesh.append_union(pieces, round_segments, use_delaunay);
        } else {
            for part in pieces {
                let outline = part.mesh_outline(round_segments);
                if outline.len() >= 3 {
                    mesh.append_outline(outline, use_delaunay);
                }
            }
        }
        if mesh.triangles.is_empty() {
            return None;
        }
        // Unity meshes use clockwise front faces in the collider XY plane.
        for triangle in &mut mesh.triangles {
            triangle.swap(1, 2);
        }
        if object.has_body && !(use_body_position && use_body_rotation) {
            let inverse_rotation = Vec2::from_angle(-object.rotation);
            for vertex in &mut mesh.vertices {
                let relative = *vertex - object.position;
                *vertex = if use_body_rotation { relative } else { inverse_rotation.rotate(relative) };
                if use_body_position {
                    *vertex += object.position;
                }
            }
        }
        Some(mesh)
    }

    pub fn closest_point(&self, entity: Entity, point: Vec2) -> Option<Vec2> {
        if !point.is_finite() {
            return None;
        }
        self.object(entity)?
            .pieces
            .iter()
            .map(|s| s.closest_point(point))
            .min_by(|a, b| {
                a.distance_squared(point)
                    .total_cmp(&b.distance_squared(point))
            })
    }

    /// Positive separation, zero at contact, negative penetration. For a compound
    /// collider this is the minimum over pairs of convex pieces.
    pub fn signed_distance(&self, first: Entity, second: Entity) -> Option<f32> {
        if first == second {
            return None;
        }
        let (a, b) = (self.object(first)?, self.object(second)?);
        a.pieces
            .iter()
            .flat_map(|s| b.pieces.iter().map(move |t| s.separation(t).1))
            .min_by(f32::total_cmp)
    }

    pub fn overlap_collider(&self, entity: Entity, filter: PhysicsFilter2D) -> Vec<Entity> {
        let Some(source) = self.object(entity) else {
            return Vec::new();
        };
        self.filtered(filter)
            .filter(|o| {
                o.entity != entity
                    && source
                        .pieces
                        .iter()
                        .any(|a| o.pieces.iter().any(|b| a.contact(b).is_some()))
            })
            .map(|o| o.entity)
            .collect()
    }

    pub fn overlap_circle(
        &self,
        center: Vec2,
        radius: f32,
        filter: PhysicsFilter2D,
    ) -> Vec<Entity> {
        if !center.is_finite() || !radius.is_finite() || radius < 0.0 {
            return Vec::new();
        }
        let circle = ConvexShape::primitive(
            center,
            super::CollisionShape2D {
                half_extents: Vec2::ZERO,
                radius,
                offset: Vec2::ZERO,
            },
        );
        self.overlap_shape(&circle, filter)
    }

    pub fn overlap_point(&self, point: Vec2, filter: PhysicsFilter2D) -> Vec<Entity> {
        self.overlap_circle(point, 0.0, filter)
    }

    /// The box size is its full width and height in world units.
    pub fn overlap_box(
        &self,
        center: Vec2,
        size: Vec2,
        radians: f32,
        filter: PhysicsFilter2D,
    ) -> Vec<Entity> {
        self.overlap_rounded_box(center, size, radians, 0.0, filter)
    }

    /// Capsule axis follows the longer dimension before rotation.
    pub fn overlap_capsule(
        &self,
        center: Vec2,
        size: Vec2,
        radians: f32,
        filter: PhysicsFilter2D,
    ) -> Vec<Entity> {
        self.overlap_rounded_box(center, size, radians, size.min_element() * 0.5, filter)
    }

    pub fn overlap_area(&self, a: Vec2, b: Vec2, filter: PhysicsFilter2D) -> Vec<Entity> {
        self.overlap_box(a * 0.5 + b * 0.5, (b - a).abs(), 0.0, filter)
    }

    fn overlap_rounded_box(
        &self,
        center: Vec2,
        size: Vec2,
        radians: f32,
        radius: f32,
        filter: PhysicsFilter2D,
    ) -> Vec<Entity> {
        let Some(shape) = Self::rounded_box(center, size, radians, radius) else {
            return Vec::new();
        };
        self.overlap_shape(&shape, filter)
    }

    fn rounded_box(center: Vec2, size: Vec2, radians: f32, radius: f32) -> Option<ConvexShape> {
        if !center.is_finite()
            || !size.is_finite()
            || size.min_element() < 0.0
            || !radians.is_finite()
        {
            return None;
        }
        let mut transform = Transform::at(center.extend(0.0));
        transform.rotation = Quat::from_rotation_z(radians);
        Some(ConvexShape::rotated_primitive(
            transform,
            Vec2::ZERO,
            super::CollisionShape2D {
                half_extents: size * 0.5 - Vec2::splat(radius),
                radius,
                offset: Vec2::ZERO,
            },
        ))
    }

    fn overlap_shape(&self, query: &ConvexShape, filter: PhysicsFilter2D) -> Vec<Entity> {
        self.filtered(filter)
            .filter(|object| {
                object
                    .pieces
                    .iter()
                    .any(|shape| shape.contact(query).is_some())
            })
            .map(|object| object.entity)
            .collect()
    }

    /// Reuses caller storage, keeping the nearest hits in distance/entity order even if full.
    /// No hit-list allocation. Geometry routines can allocate their own temporary hulls.
    pub fn circle_cast_into(
        &self,
        origin: Vec2,
        radius: f32,
        direction: Vec2,
        length: f32,
        filter: PhysicsFilter2D,
        output: &mut [RayHit2D],
    ) -> usize {
        Self::write_hits(
            self.cast_hits(origin, radius, direction, length, filter),
            output,
        )
    }
    pub fn raycast_into(
        &self,
        origin: Vec2,
        direction: Vec2,
        length: f32,
        filter: PhysicsFilter2D,
        output: &mut [RayHit2D],
    ) -> usize {
        self.circle_cast_into(origin, 0., direction, length, filter, output)
    }
    pub fn linecast_into(
        &self,
        a: Vec2,
        b: Vec2,
        filter: PhysicsFilter2D,
        output: &mut [RayHit2D],
    ) -> usize {
        let d = b - a;
        self.raycast_into(a, d, d.length(), filter, output)
    }
    fn write_hits(hits: impl Iterator<Item = RayHit2D>, output: &mut [RayHit2D]) -> usize {
        Self::write_ordered_hits(hits, output, false)
    }
    fn write_ordered_hits(hits: impl Iterator<Item = RayHit2D>, output: &mut [RayHit2D], stable: bool) -> usize {
        if output.is_empty() {
            return 0;
        }
        let mut len = 0;
        for hit in hits {
            let at = output[..len].partition_point(|other| {
                other
                    .distance
                    .total_cmp(&hit.distance)
                    .then_with(|| if stable { std::cmp::Ordering::Equal } else { other.entity.cmp(&hit.entity) })
                    .is_le()
            });
            if at >= output.len() {
                continue;
            }
            let end = len.min(output.len() - 1);
            output.copy_within(at..end, at + 1);
            output[at] = hit;
            len = (len + 1).min(output.len());
        }
        len
    }

    /// Returns overlaps in increasing scene depth, breaking ties by entity.
    pub fn overlap_geometry_into(
        &self,
        shape: &super::geometry::PhysicsGeometry2D,
        filter: PhysicsFilter2D,
        output: &mut [Entity],
    ) -> usize {
        if output.is_empty() {
            return 0;
        }
        let query = shape.convex();
        let mut len = 0;
        for object in self
            .filtered(filter)
            .filter(|o| o.pieces.iter().any(|p| p.contact(&query).is_some()))
        {
            let at = output[..len].partition_point(|&e| {
                let previous = self
                    .object(e)
                    .expect("output entries originate from this snapshot");
                previous
                    .depth
                    .total_cmp(&object.depth)
                    .then(e.cmp(&object.entity))
                    .is_le()
            });
            if at >= output.len() {
                continue;
            }
            let end = len.min(output.len() - 1);
            output.copy_within(at..end, at + 1);
            output[at] = object.entity;
            len = (len + 1).min(output.len());
        }
        len
    }
    /// Sweep every convex piece of the collider and keep the first contact per target.
    pub fn cast_collider_hits(
        &self,
        entity: Entity,
        direction: Vec2,
        length: f32,
        filter: PhysicsFilter2D,
    ) -> impl Iterator<Item = RayHit2D> + '_ {
        let moving = self.object(entity);
        let direction = direction.try_normalize().filter(|_| length >= 0.0);
        self.filtered(filter)
            .filter(move |o| o.entity != entity)
            .filter_map(move |o| {
                let direction = direction?;
                let (kind, (distance, normal, point)) = moving?
                    .pieces
                    .iter()
                    .flat_map(|source| {
                        o.tagged_pieces().filter_map(move |(kind, target)| {
                            Some((kind, target.cast_shape(source, Vec2::ZERO, direction, length)?))
                        })
                    })
                    .filter(|(_, (_, n, _))| !self.ranges.filters_normal(*n))
                    .min_by(|(_, a), (_, b)| a.0.total_cmp(&b.0))?;
                Some(RayHit2D {
                    revision: o.revision(kind),
                    entity: o.entity,
                    kind,
                    distance,
                    fraction: RayHit2D::cast_fraction(distance, length),
                    normal,
                    point,
                })
            })
    }

    pub fn cast_collider_into(
        &self,
        entity: Entity,
        direction: Vec2,
        length: f32,
        filter: PhysicsFilter2D,
        output: &mut [RayHit2D],
    ) -> usize {
        Self::write_hits(
            self.cast_collider_hits(entity, direction, length, filter),
            output,
        )
    }

    pub fn cast_collider(
        &self,
        entity: Entity,
        direction: Vec2,
        length: f32,
        filter: PhysicsFilter2D,
    ) -> Vec<RayHit2D> {
        let mut hits: Vec<_> = self
            .cast_collider_hits(entity, direction, length, filter)
            .collect();
        hits.sort_by(|a, b| {
            a.distance
                .total_cmp(&b.distance)
                .then(a.entity.cmp(&b.entity))
        });
        hits
    }
    pub fn cast_geometry_into(
        &self,
        moving: &super::geometry::PhysicsGeometry2D,
        direction: Vec2,
        length: f32,
        filter: PhysicsFilter2D,
        output: &mut [RayHit2D],
    ) -> usize {
        let Some(unit) = direction.try_normalize() else {
            return 0;
        };
        if length.is_nan() || length < 0. {
            return 0;
        }
        let moving = moving.convex();
        let hits = self.filtered(filter).filter_map(|obj| {
            let (kind, (distance, normal, point)) = obj.tagged_pieces()
                .filter_map(|(kind, target)| Some((kind, target.cast_shape(&moving, Vec2::ZERO, unit, length)?)))
                .filter(|(_, (_, normal, _))| !self.ranges.filters_normal(*normal))
                .min_by(|(_, a), (_, b)| a.0.total_cmp(&b.0))?;
            Some(RayHit2D {
                revision: obj.revision(kind),
                entity: obj.entity,
                kind,
                distance,
                fraction: RayHit2D::cast_fraction(distance, length),
                normal,
                point,
            })
        });
        Self::write_hits(hits, output)
    }

    pub fn circle_cast(
        &self,
        origin: Vec2,
        radius: f32,
        direction: Vec2,
        distance: f32,
        filter: PhysicsFilter2D,
    ) -> Option<RayHit2D> {
        self.cast_hits(origin, radius, direction, distance, filter)
            .min_by(|a, b| a.distance.total_cmp(&b.distance))
    }

    pub fn raycast(
        &self,
        origin: Vec2,
        direction: Vec2,
        distance: f32,
        filter: PhysicsFilter2D,
    ) -> Option<RayHit2D> {
        self.circle_cast(origin, 0.0, direction, distance, filter)
    }

    pub fn raycast_all(
        &self,
        origin: Vec2,
        direction: Vec2,
        distance: f32,
        filter: PhysicsFilter2D,
    ) -> Vec<RayHit2D> {
        self.circle_cast_all(origin, 0.0, direction, distance, filter)
    }

    pub fn linecast(&self, start: Vec2, end: Vec2, filter: PhysicsFilter2D) -> Option<RayHit2D> {
        let delta = end - start;
        self.raycast(start, delta, delta.length(), filter)
    }

    pub fn linecast_all(&self, start: Vec2, end: Vec2, filter: PhysicsFilter2D) -> Vec<RayHit2D> {
        let delta = end - start;
        self.raycast_all(start, delta, delta.length(), filter)
    }

    /// One nearest hit per entity, ordered by distance and then entity.
    pub fn circle_cast_all(
        &self,
        origin: Vec2,
        radius: f32,
        direction: Vec2,
        distance: f32,
        filter: PhysicsFilter2D,
    ) -> Vec<RayHit2D> {
        let mut hits: Vec<_> = self
            .cast_hits(origin, radius, direction, distance, filter)
            .collect();
        hits.sort_by(|a, b| {
            a.distance
                .total_cmp(&b.distance)
                .then(a.entity.cmp(&b.entity))
        });
        hits
    }

    pub fn box_cast_all(
        &self,
        origin: Vec2,
        size: Vec2,
        radians: f32,
        direction: Vec2,
        distance: f32,
        filter: PhysicsFilter2D,
    ) -> Vec<RayHit2D> {
        self.rounded_box_cast(origin, size, radians, 0.0, direction, distance, filter)
    }
    pub fn box_cast(
        &self,
        origin: Vec2,
        size: Vec2,
        radians: f32,
        direction: Vec2,
        distance: f32,
        filter: PhysicsFilter2D,
    ) -> Option<RayHit2D> {
        self.box_cast_all(origin, size, radians, direction, distance, filter)
            .into_iter()
            .next()
    }
    pub fn capsule_cast_all(
        &self,
        origin: Vec2,
        size: Vec2,
        radians: f32,
        direction: Vec2,
        distance: f32,
        filter: PhysicsFilter2D,
    ) -> Vec<RayHit2D> {
        self.rounded_box_cast(
            origin,
            size,
            radians,
            size.min_element() * 0.5,
            direction,
            distance,
            filter,
        )
    }
    pub fn capsule_cast(
        &self,
        origin: Vec2,
        size: Vec2,
        radians: f32,
        direction: Vec2,
        distance: f32,
        filter: PhysicsFilter2D,
    ) -> Option<RayHit2D> {
        self.capsule_cast_all(origin, size, radians, direction, distance, filter)
            .into_iter()
            .next()
    }
    fn rounded_box_cast(
        &self,
        origin: Vec2,
        size: Vec2,
        radians: f32,
        radius: f32,
        direction: Vec2,
        distance: f32,
        filter: PhysicsFilter2D,
    ) -> Vec<RayHit2D> {
        let Some(direction) = direction.try_normalize() else {
            return Vec::new();
        };
        let Some(moving) = Self::rounded_box(Vec2::ZERO, size, radians, radius) else {
            return Vec::new();
        };
        if !origin.is_finite() || distance.is_nan() || distance < 0.0 {
            return Vec::new();
        }
        let mut hits: Vec<_> = self
            .filtered(filter)
            .filter_map(|obj| {
                let (kind, (at, normal, point)) = obj.tagged_pieces()
                    .filter_map(|(kind, shape)| Some((kind, shape.cast_shape(&moving, origin, direction, distance)?)))
                    .filter(|(_, (_, normal, _))| !self.ranges.filters_normal(*normal))
                    .min_by(|(_, a), (_, b)| a.0.total_cmp(&b.0))?;
                Some(RayHit2D {
                    revision: obj.revision(kind),
                    entity: obj.entity,
                    kind,
                    distance: at,
                    fraction: RayHit2D::cast_fraction(at, distance),
                    normal,
                    point,
                })
            })
            .collect();
        hits.sort_by(|a, b| {
            a.distance
                .total_cmp(&b.distance)
                .then(a.entity.cmp(&b.entity))
        });
        hits
    }

    fn cast_hits(
        &self,
        origin: Vec2,
        radius: f32,
        direction: Vec2,
        distance: f32,
        filter: PhysicsFilter2D,
    ) -> impl Iterator<Item = RayHit2D> + '_ {
        let unit = direction.try_normalize().filter(|_| {
            origin.is_finite()
                && !distance.is_nan()
                && distance >= 0.0
                && radius.is_finite()
                && radius >= 0.0
        });
        self.filtered(filter).filter_map(move |object| {
            let direction = unit?;
            let (kind, (at, normal)) = object.tagged_pieces()
                .filter_map(|(kind, shape)| Some((kind, shape.raycast_expanded(origin, direction, distance, radius)?)))
                .filter(|(_, (_, normal))| !self.ranges.filters_normal(*normal))
                .min_by(|(_, a), (_, b)| a.0.total_cmp(&b.0))?;
            Some(RayHit2D {
                revision: object.revision(kind),
                entity: object.entity,
                kind,
                distance: at,
                fraction: RayHit2D::cast_fraction(at, distance),
                point: origin + direction * at - normal * radius,
                normal,
            })
        })
    }
}

/// Returns the nearest hit, including hits starting inside geometry at distance zero.
pub fn raycast_2d(
    world: &World,
    origin: Vec2,
    direction: Vec2,
    distance: f32,
    mask: u32,
    include_triggers: bool,
) -> Option<RayHit2D> {
    PhysicsQuery2D::new(world).circle_cast(
        origin,
        0.0,
        direction,
        distance,
        PhysicsFilter2D {
            mask,
            include_triggers,
            ignore: None,
        },
    )
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CollisionEventKind2D {
    Enter,
    Stay,
    Exit,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CollisionEvent2D {
    pub kind: CollisionEventKind2D,
    pub first: Entity,
    pub second: Entity,
    pub manifold: Option<ContactManifold2D>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CollisionPoint2D {
    pub first: Entity,
    pub second: Entity,
    pub position: Vec2,
    pub normal: Vec2,
    pub separation: f32,
    pub normal_impulse:f32,
    pub tangent_impulse:f32,
    pub relative_velocity:Vec2,
}
impl CollisionEvent2D {
    pub fn contacts(&self) -> impl Iterator<Item = CollisionPoint2D> + '_ {
        self.manifold.iter().flat_map(move |m| {
            m.points().iter().enumerate().map(move |(i,&position)| CollisionPoint2D {
                first: self.first,
                second: self.second,
                position,
                normal: m.normal,
                separation: -m.depth,
                normal_impulse:m.response[i].normal,
                tangent_impulse:m.response[i].tangent,
                relative_velocity:m.response[i].relative_velocity,
            })
        })
    }
    pub fn contact(&self, index: usize) -> Option<CollisionPoint2D> {
        self.contacts().nth(index)
    }
    pub fn contacts_into(&self, output: &mut [CollisionPoint2D]) -> usize {
        output
            .iter_mut()
            .zip(self.contacts())
            .map(|(slot, point)| *slot = point)
            .count()
    }
    pub fn contacts_list(&self, output: &mut Vec<CollisionPoint2D>) -> usize {
        output.clear();
        output.extend(self.contacts());
        output.len()
    }
}
#[derive(Default)]
pub struct CollisionTracker2D {
    touches:Vec<touching::TouchPair>,
    active_components: BTreeSet<(ColliderKey2D, ColliderKey2D)>,
    component_events: Vec<ColliderCollisionEvent2D>,
    active: BTreeSet<(Entity, Entity)>,
    events: Vec<CollisionEvent2D>,
}

impl CollisionTracker2D {
    pub fn events(&self) -> &[CollisionEvent2D] {
        &self.events
    }
    pub fn update(&mut self, world: &World) -> &[CollisionEvent2D] {
        self.update_selected(world, |_| true)
    }
    pub(super) fn retain_domain(&mut self, include: impl Fn(Entity) -> bool) {
        self.touches.retain(|pair|pair.selected(&include));
        self.active.retain(|&(a,b)|include(a) && include(b));
        self.active_components.retain(|&(a,b)|include(a.entity) && include(b.entity));
    }
    pub(super) fn update_selected(&mut self, world: &World, include: impl Fn(Entity) -> bool) -> &[CollisionEvent2D] {
        let policy = super::policy::snapshot(world);
        let objects = geometry_matching(world, None, &include);
        let mut next = BTreeSet::new();
        let mut manifolds = HashMap::new();
        self.touches.retain(|pair| !pair.selected(&include));
        for (index,first) in objects.iter().enumerate() {
            for second in &objects[index+1..] {
                if first.moving || second.moving || first.contact_body_type!=BodyType2D::Static || second.contact_body_type!=BodyType2D::Static {
                    if let Some(manifold) = touching::record_components(world, policy.as_deref(), first,second,&mut self.touches) {
                        next.insert((first.entity, second.entity));
                        let patch = world.get::<&SolvedContactPatches>(first.entity).ok().and_then(|saved|saved.0.get(&second.entity).copied()).unwrap_or_else(||{
                            let mut m=manifold;
                            for i in 0..m.count {m.response[i].relative_velocity=point_velocity(world,second.entity,m.points[i])-point_velocity(world,first.entity,m.points[i]);}
                            m
                        });
                        manifolds.insert((first.entity, second.entity), patch);
                    }
                }
            }
        }
        self.events.clear();
        self.events
            .extend(
                self.active
                    .difference(&next)
                    .map(|&(first, second)| CollisionEvent2D {
                        kind: CollisionEventKind2D::Exit,
                        manifold: None,
                        first,
                        second,
                    }),
            );
        self.events
            .extend(next.iter().map(|&(first, second)| CollisionEvent2D {
                kind: if self.active.contains(&(first, second)) {
                    CollisionEventKind2D::Stay
                } else {
                    CollisionEventKind2D::Enter
                },
                first,
                second,
                manifold: manifolds.get(&(first, second)).copied(),
            }));
        let selected = |a,b| include(a) && include(b);
        next.extend(self.active.iter().copied().filter(|&(a,b)| !selected(a,b)));
        self.events.retain(|event| selected(event.first,event.second));
        self.active = next;
        self.refresh_component_events();
        self.component_events.retain(|event| selected(event.first.entity,event.second.entity));
        &self.events
    }

    pub fn reset(&mut self) {
        *self = Self::default();
    }
}

#[cfg(test)]
pub(super) fn angular_step(world: &mut World, dt: f32) {
    integrate_angles(world, dt, false, false);
}

// Continuous low-level bodies advance position and orientation together before
// contact generation. Other bodies retain post-solve angular integration.
pub(super) fn integrate_angles(world: &mut World, dt: f32, continuous: bool, before_contacts: bool) {
    let automatic: HashMap<_,_> = if before_contacts { HashMap::new() } else {
        world.query::<(&AngularVelocity2D,&CollisionSettings2D)>()
            .without::<&super::BodyMassFrame2D>().iter()
            .filter(|(_, (w,s))|w.0!=0. && !s.lock_rotation)
            .filter_map(|(e,_)|super::forces::mass_frame(world,e).ok().map(|frame|(e,frame))).collect()
    };
    for (entity, (body, settings, angular, transform, mass, integration, impact)) in world
        .query_mut::<(
            &Rigidbody2D,
            &CollisionSettings2D,
            &mut AngularVelocity2D,
            &mut Transform,
            Option<&super::BodyMassFrame2D>,
            Option<&super::world::BodyIntegration2D>,
            Option<&continuous_bodies::DeferredImpact>,
        )>()
        .without::<&RemoteAuthority2D>()
    {
        let advance_early = continuous && integration.is_some() && body.body_type == BodyType2D::Dynamic;
        if advance_early != before_contacts { continue; }
        if body.body_type != BodyType2D::Static && !settings.lock_rotation {
            angular.0 *= (-settings.angular_damping * dt).exp();
            let mass=mass.or_else(||automatic.get(&entity));
            let old_center=mass.map(|frame|frame.world_center(transform));
            let angle = if let Some(integration) = integration {
                if !integration.fast_rotation_allowed {
                    let limit = std::f32::consts::FRAC_PI_4 / dt;
                    angular.0 = angular.0.clamp(-limit, limit);
                }
                let full = (angular.0 * dt).atan();
                impact.map_or(full, |hit| continuous_bodies::sweep_angle(full, hit.1))
            } else {
                angular.0 * dt
            };
            transform.rotation = (Quat::from_rotation_z(angle) * transform.rotation).normalize();
            if let Some((frame,old))=mass.zip(old_center) {let delta=old-frame.world_center(transform);transform.position+=delta.extend(0.); }
        }
    }
}

pub(super) fn swept_trigger_pairs(
    world: &World,
    previous: &HashMap<Entity, Transform>,
) -> BTreeSet<(Entity, Entity)> {
    if previous.is_empty() {
        return BTreeSet::new();
    }
    let movement: HashMap<_, _> = world
        .query::<&Transform>()
        .iter()
        .filter_map(|(entity, transform)| {
            let start = previous.get(&entity)?;
            let travel = (transform.position - start.position).truncate();
            (travel.length_squared() > 1e-10).then_some((entity, travel))
        })
        .collect();
    if movement.is_empty() {
        return BTreeSet::new();
    }
    let policy = super::policy::snapshot(world);
    let objects = geometry(world, Some(previous));
    let mut result = BTreeSet::new();
    for trigger in objects.iter().filter(|object| object.trigger) {
        let first = movement.get(&trigger.entity).copied().unwrap_or_default();
        for other in &objects {
            if trigger.entity == other.entity
                || !super::policy::allows(
                    policy.as_deref(),
                    trigger.entity,
                    trigger.settings,
                    other.entity,
                    other.settings,
                )
            {
                continue;
            }
            let delta = first - movement.get(&other.entity).copied().unwrap_or_default();
            if delta.length_squared() > 1e-10
                && trigger
                    .pieces
                    .iter()
                    .any(|a| other.pieces.iter().any(|b| a.simulation_allows(b) && a.sweep(b, delta).is_some()))
            {
                result.insert((trigger.entity, other.entity));
            }
        }
    }
    result
}

fn inverse_mass(world: &World, entity: Entity) -> f32 {
    if world.get::<&RemoteAuthority2D>(entity).is_ok() {
        return 0.0;
    }
    world
        .get::<&Rigidbody2D>(entity)
        .ok()
        .filter(|body| body.body_type == BodyType2D::Dynamic)
        .map_or(0.0, |body| body.inverse_mass())
}

#[derive(Clone,Copy,Debug,Default,PartialEq)]
pub struct ContactResponse2D {pub normal:f32,pub tangent:f32,pub relative_velocity:Vec2}
#[derive(Default)]
pub(crate) struct SolvedContactPatches(HashMap<Entity,ContactManifold2D>);
fn point_velocity(world:&World,e:Entity,p:Vec2)->Vec2{
    let v=world.get::<&Velocity>(e).map_or(Vec2::ZERO,|v|v.0);
    let w=world.get::<&AngularVelocity2D>(e).map_or(0.,|w|w.0);
    let center=super::world_center_of_mass(world,e).unwrap_or(p);
    v+(p-center).perp()*w
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ContactManifold2D {
    surface: Option<surface::MixedSurface>,
    pub normal: Vec2,
    pub depth: f32,
    points: [Vec2; 2],
    response:[ContactResponse2D;2],
    count: usize,
}
impl<'a> IntoIterator for &'a ContactManifold2D {
    type Item = &'a Vec2;
    type IntoIter = std::slice::Iter<'a, Vec2>;
    fn into_iter(self) -> Self::IntoIter {
        self.points().iter()
    }
}

impl ContactManifold2D {
    pub(super) fn apply_body_responses(&mut self,source:&Self){
        if self.normal.dot(source.normal)<0.99 {return;}
        for i in 0..self.count{
            if let Some(j)=(0..source.count).min_by(|&a,&b| self.points[i].distance_squared(source.points[a]).total_cmp(&self.points[i].distance_squared(source.points[b]))) {
                if self.points[i].distance_squared(source.points[j])<1e-6 {
                    self.response[i]=source.response[j];
                }
            }
        }
    }
    pub(super) fn accumulate_fixture_responses(&mut self, solved: &Self, reversed: bool) {
        let sign = if reversed { -1. } else { 1. };
        if self.normal.dot(solved.normal * sign) < 0.99 { return; }
        for i in 0..self.count {
            let nearest = (0..solved.count).min_by(|&a,&b| self.points[i].distance_squared(solved.points[a])
                .total_cmp(&self.points[i].distance_squared(solved.points[b])));
            if let Some(j) = nearest {
                let input = solved.response[j];
                if self.response[i].normal == 0. {
                    self.response[i].relative_velocity = input.relative_velocity * sign;
                }
                self.response[i].normal += input.normal;
                self.response[i].tangent += input.tangent;
            }
        }
    }
    pub(super) fn set_witness_points(&mut self, details: &super::geometry::GeometryManifold2D) {
        self.count = details.active_points().len();
        for (i,p) in details.active_points().iter().enumerate() { self.points[i] = p.point; }
    }

    pub fn responses(&self)->&[ContactResponse2D]{ &self.response[..self.count] }
    pub fn points(&self) -> &[Vec2] {
        &self.points[..self.count]
    }

    pub(super) fn new(
        a: &ConvexShape,
        b: &ConvexShape,
        normal: Vec2,
        depth: f32,
        offsets: [Vec2; 2],
    ) -> Self {
        if a.legacy_edge.is_some() || b.legacy_edge.is_some() {
            if let Some(details) = super::geometry::GeometryManifold2D::clipped_faces_at(
                [a, b], [Vec2::ZERO; 2], normal, offsets,
            ) {
                let mut patch = Self {
                    surface: surface::mix(a,b),
                    normal, depth, points: Default::default(), count: 0, response: Default::default(),
                };
                patch.set_witness_points(&details);
                return patch;
            }
        }
        let tangent = normal.perp();
        let (pa, alo, ahi) = a.feature(normal, tangent, offsets[0]);
        let (pb, blo, bhi) = b.feature(-normal, tangent, offsets[1]);
        let margin_offset = a.legacy_contact_skin(b) - b.legacy_contact_skin(a);
        let plane = normal * ((pa - pb + margin_offset) * 0.5);
        let lo = alo.max(blo);
        let hi = ahi.min(bhi);
        let (points, count) = if hi - lo > 1e-5 {
            ([plane + tangent * lo, plane + tangent * hi], 2)
        } else {
            ([plane + tangent * ((lo + hi) * 0.5); 2], 1)
        };
        Self {
            normal,
            depth,
            points,
            surface: surface::mix(a,b),
            response:Default::default(),
            count,
        }
    }
}

fn depth_contact(first: &Geometry, second: &Geometry) -> Option<ContactManifold2D> {
    first
        .pieces
        .iter()
        .flat_map(|a| {
            second.pieces.iter().filter_map(move |b| {
                if !a.simulation_allows(b) { return None; }
                let (normal, depth) = a.contact(b)?;
                Some(ContactManifold2D::new(a, b, normal, depth, [Vec2::ZERO; 2]))
            })
        })
        .max_by(|a, b| a.depth.total_cmp(&b.depth))
}

pub(super) fn solve_dynamic_contacts(world: &mut World, previous: &HashMap<Entity, Transform>, continuous: bool, dt: f32, mut cache: Option<&mut ContactCache>, touching: &mut [super::world::fixture_contacts::FixtureContact2D], options: &super::world::definition::WorldOptions2D) {
    for (_, patches) in world.query_mut::<&mut SolvedContactPatches>() {patches.0.clear();}
    let mut impulses:HashMap<Entity,SolvedContactPatches>=HashMap::new();
    let moving: HashMap<_, _> = world
        .query::<(&Rigidbody2D, &Transform)>()
        .iter()
        .filter(|(_, (body, _))| body.body_type == BodyType2D::Dynamic)
        .map(|(entity, (_, transform))| {
            (
                entity,
                previous.get(&entity).map_or(Vec2::ZERO, |start| {
                    (transform.position - start.position).truncate()
                }),
            )
        })
        .collect();
    let defined: BTreeSet<_> = world.query::<&super::world::BodyIntegration2D>().iter().map(|(e, _)| e).collect();
    if moving.is_empty() || (continuous && moving.len() < 2 && defined.is_empty()) {
        return;
    }
    let policy = super::policy::snapshot(world);
    let mut constraints = cache.as_deref_mut().map(|c| std::mem::take(&mut c.constraints)).unwrap_or_default();
    soft::prepare(world, previous, touching, dt, continuous, options, &mut constraints);
    let impacts = if continuous && !defined.is_empty() {
        continuous_bodies::limit_travel(world, previous, dt, &defined)
    } else {
        BTreeSet::new()
    };
    if continuous && !defined.is_empty() {
        integrate_angles(world, dt, true, true);
    }
    let handled = soft::relax(world, touching, &mut constraints, options.bounce_threshold);
    if let Some(c) = cache.as_deref_mut() {c.constraints=constraints;}
    let old: HashMap<_, _> = if continuous { geometry(world, Some(previous)) } else { Vec::new() }
        .into_iter()
        .filter(|object| moving.contains_key(&object.entity))
        .map(|object| (object.entity, object))
        .collect();
    for iteration in 0..3 {
        let objects: Vec<_> = geometry(world, None)
            .into_iter()
            .filter(|object| !object.trigger && (!continuous || !defined.is_empty() || moving.contains_key(&object.entity)))
            .collect();
        let mut resolved = false;
        for (index, first) in objects.iter().enumerate() {
            for second in &objects[index + 1..] {
                let defined_pair = (defined.contains(&first.entity) && moving.contains_key(&first.entity))
                    || (defined.contains(&second.entity) && moving.contains_key(&second.entity));
                let both_dynamic = moving.contains_key(&first.entity) && moving.contains_key(&second.entity);
                if handled.contains(&(first.entity, second.entity)) || handled.contains(&(second.entity, first.entity))
                    || impacts.contains(&(first.entity, second.entity)) || impacts.contains(&(second.entity, first.entity))
                    || (continuous && !defined_pair && !both_dynamic)
                    || (!moving.contains_key(&first.entity) && !moving.contains_key(&second.entity)) {
                    continue;
                }
                if !super::policy::allows(
                    policy.as_deref(),
                    first.entity,
                    first.settings,
                    second.entity,
                    second.settings,
                ) {
                    continue;
                }
                let cached = if defined_pair || both_dynamic {
                    cache.as_deref_mut()
                } else { None };
                let (contact, recycled, materials) = if let Some(cache) = cached {
                    match cache.contact(world, first, second) {
                        Some((patch, recycled, settings)) => (Some(patch), recycled, settings),
                        None => (None, false, [first.settings, second.settings]),
                    }
                } else {
                    (depth_contact(first, second), false, [first.settings, second.settings])
                };
                let swept = if continuous && !defined_pair && iteration == 0 {
                    let first_old = &old[&first.entity];
                    let second_old = &old[&second.entity];
                    let delta = moving[&first.entity] - moving[&second.entity];
                    first_old
                        .pieces
                        .iter()
                        .flat_map(|a| {
                            second_old.pieces.iter().filter_map(move |b| {
                                if !a.simulation_allows(b) || a.contact(b).is_some() {
                                    return None;
                                }
                                a.sweep(b, delta).map(|(time, normal)| (time, normal, a, b))
                            })
                        })
                        .min_by(|a, b| a.0.total_cmp(&b.0))
                } else {
                    None
                };
                let contact = swept
                    .map(|(fraction, normal, a, b)| {
                        ContactManifold2D::new(
                            a,
                            b,
                            normal,
                            0.0,
                            [
                                moving[&first.entity] * fraction,
                                moving[&second.entity] * fraction,
                            ],
                        )
                    })
                    .or(contact);
                if let Some(manifold) = contact {
                    if !recycled && !super::policy::should_solve(policy.as_deref(),first.entity,second.entity,manifold) {
                        if let Some(cache) = cache.as_deref_mut() { cache.reject(first.entity, second.entity); }
                        continue;
                    }
                    if let Some((fraction, _, _, _)) = swept {
                        for entity in [first.entity, second.entity] {
                            if inverse_mass(world, entity) != 0.0 {
                                if let Ok(mut transform) = world.get::<&mut Transform>(entity) {
                                    transform.position -=
                                        (moving[&entity] * (1.0 - fraction)).extend(0.0);
                                }
                            }
                        }
                    }
                    let mut patch=manifold;
                    resolved |= resolve_pair_with_materials(world, first, second, &mut patch, materials, 0., options.bounce_threshold);
                    if patch.responses().iter().any(|r|r.normal>0.) {
                        let slot=impulses.entry(first.entity).or_default().0.entry(second.entity);
                        slot.and_modify(|old|{
                            for i in 0..patch.count {
                                let nearest=(0..old.count).min_by(|&a,&b| old.points[a].distance_squared(patch.points[i]).total_cmp(&old.points[b].distance_squared(patch.points[i]))).unwrap();
                                old.response[nearest].normal+=patch.response[i].normal;
                                old.response[nearest].tangent+=patch.response[i].tangent;
                            }
                        }).or_insert(patch);
                    }
                }
            }
        }
        if !resolved {
            break;
        }
    }
    for (entity,patches) in impulses {let _=world.insert_one(entity,patches);}
}

pub(super) fn record_surface_impulses(world:&mut World,hits:&[(Entity,Entity,Vec2,Vec2)]){
    if hits.is_empty(){return;}
    let objects:HashMap<_,_>=geometry(world,None).into_iter().map(|o|(o.entity,o)).collect();
    for &(body,other,applied,before) in hits {
        let (first,second,sign)=if body<other {(body,other,-1.)} else {(other,body,1.)};
        let (Some(a),Some(b))=(objects.get(&first),objects.get(&second)) else {continue;};
        let Some(mut patch)=depth_contact(a,b) else {continue;};
        let j=applied*sign;
        let normal=j.dot(patch.normal).max(0.);
        let tangent=j.dot(patch.normal.perp());
        let center=if body==first {a.position} else {b.position};
        // Resolve the linear sweep's resultant at its projected centre of pressure.
        let torque=patch.points.map(|p|(p-center).perp_dot(j));
        let locked=if body==first {a.settings.lock_rotation}else{b.settings.lock_rotation};
        let w=if locked && patch.count==2 {
            let tangent=if body==first {patch.normal.perp()}else{-patch.normal.perp()};
            f32::from(patch.points[1].dot(tangent)<patch.points[0].dot(tangent))
        }else if patch.count==2 && (torque[1]-torque[0]).abs()>1e-8 {(-torque[0]/(torque[1]-torque[0])).clamp(0.,1.)} else if patch.count==2 {0.5} else {0.};
        for (i,f) in [1.-w,w].into_iter().take(patch.count).enumerate(){
            patch.response[i]=ContactResponse2D{normal:normal*f,tangent:tangent*f,relative_velocity:(before-point_velocity(world,other,patch.points[i]))*sign};
        }
        if !world.entity(first).is_ok_and(|e|e.has::<SolvedContactPatches>()){let _=world.insert_one(first,SolvedContactPatches::default());}
        if let Ok(mut cache)=world.get::<&mut SolvedContactPatches>(first){
            cache.0.entry(second).and_modify(|saved|{
                for i in 0..saved.count.min(patch.count) {
                    saved.response[i].normal+=patch.response[i].normal;
                    saved.response[i].tangent+=patch.response[i].tangent;
                }
            }).or_insert(patch);
        }
    }
}

// Solve the two unilateral normal constraints together so a flat resting face
// does not acquire spin from the order in which its endpoints are processed.
fn normal_impulses(rhs: [f32; 2], d: [f32; 2], cross: f32) -> [f32; 2] {
    let determinant = d[0] * d[1] - cross * cross;
    if determinant > 1e-6 * d[0] * d[1] {
        let x = [
            (d[1] * rhs[0] - cross * rhs[1]) / determinant,
            (d[0] * rhs[1] - cross * rhs[0]) / determinant,
        ];
        if x[0] >= 0.0 && x[1] >= 0.0 {
            return x;
        }
    }
    let first = (rhs[0] / d[0]).max(0.0);
    if cross * first >= rhs[1] {
        [first, 0.0]
    } else {
        [0.0, (rhs[1] / d[1]).max(0.0)]
    }
}

/// Keep the approach velocity from the beginning of the world step,
/// including for contacts that never need an impulse.
pub(super) fn start_fixture_step(world:&World, touching:&mut [super::world::fixture_contacts::FixtureContact2D]) {
    for c in touching {
        let velocity=|entity,anchor| {
            let origin=world.get::<&Transform>(entity).map_or(Vec2::ZERO,|t|t.position.truncate());
            point_velocity(world,entity,origin+anchor)
        };
        for i in 0..c.details.active_points().len() {
            let p=c.details.points[i];
            let v=velocity(c.second.body().entity,p.anchor_b)-velocity(c.first.body().entity,p.anchor_a);
            c.details.points[i].normal_velocity=v.dot(c.manifold.normal);
        }
    }
}

pub(super) fn next_fixture_substep(touching:&mut [super::world::fixture_contacts::FixtureContact2D]) {
    for c in touching {
        for (i,r) in c.manifold.responses().iter().enumerate(){
            c.details.points[i].total_normal_impulse+=r.normal;
        }
        c.manifold.response=Default::default();
    }
}

pub(super) fn solve_speculative_fixtures(
    world: &World, touching: &mut [super::world::fixture_contacts::FixtureContact2D], dt: f32, after_motion: bool, bounce_threshold:f32, continuous:bool,
) {
    let entities: BTreeSet<_> = touching.iter().filter(|c| c.manifold.depth < 0.)
        .flat_map(|c| [c.first.body().entity, c.second.body().entity]).collect();
    if entities.is_empty() { return; }
    let shapes: HashMap<_,_> = geometry_matching(world, None, |e| entities.contains(&e))
        .into_iter().map(|g| (g.entity,g)).collect();
    let policy = super::policy::snapshot(world);
    for c in touching.iter_mut().filter(|c| c.manifold.depth < 0.) {
        let (Some(a), Some(b)) = (shapes.get(&c.first.body().entity), shapes.get(&c.second.body().entity)) else {continue};
        let mut patch = c.manifold;
        patch.response = Default::default();
        // Avoid applying speculative impulses twice for low-level pairs.
        if continuous && [a,b].iter().all(|body| body.contact_body_type==BodyType2D::Static
            || (body.contact_body_type==BodyType2D::Dynamic && inverse_mass(world,body.entity)>0.
                && world.get::<&super::world::BodyIntegration2D>(body.entity).is_ok()
                && !world.get::<&super::BodySleep2D>(body.entity).is_ok_and(|s|s.is_sleeping()))) {continue;}
        let Some(point) = c.details.active_points().first() else {continue};
        let delta = (b.position-a.position) - (point.anchor_a-point.anchor_b);
        patch.depth -= delta.dot(patch.normal);
        if after_motion && patch.depth >= -1e-5 { continue; }
        patch.depth=patch.depth.min(0.);
        let target = patch.depth / dt;
        if !patch.points().iter().any(|&p| (point_velocity(world,b.entity,p)-point_velocity(world,a.entity,p)).dot(patch.normal) < target) { continue; }
        if super::policy::should_solve(policy.as_deref(), a.entity,b.entity,patch) {
            resolve_pair_with_materials(world,a,b,&mut patch,[a.settings,b.settings], target, bounce_threshold);
            c.manifold.accumulate_fixture_responses(&patch,false);
        }
    }
}

fn resolve_pair(world: &World, a: &Geometry, b: &Geometry, manifold: &mut ContactManifold2D, bounce_threshold:f32) -> bool {
    resolve_pair_with_materials(world, a, b, manifold, [a.settings, b.settings], 0., bounce_threshold)
}

fn resolve_pair_with_materials(world: &World, a: &Geometry, b: &Geometry, manifold: &mut ContactManifold2D, materials: [CollisionSettings2D; 2], target_speed: f32, bounce_threshold:f32) -> bool {
    let ContactManifold2D { normal, depth, .. } = *manifold;
    let inverse_masses = [inverse_mass(world, a.entity), inverse_mass(world, b.entity)];
    if inverse_masses[0] + inverse_masses[1] <= 0.0 {
        return false;
    }
    let inverse_axes = [0,1].map(|i| {
        world.get::<&super::world::BodyIntegration2D>([a.entity,b.entity][i])
            .map_or(Vec2::ONE, |s| s.constraints.free_axes()) * inverse_masses[i]
    });
    let combined = inverse_axes[0]+inverse_axes[1];
    let linear_response = |axis: Vec2| (axis*axis).dot(combined);
    let normal_response = linear_response(normal);
    let mut centers = [Vec2::ZERO; 2];
    let mut spins = [0.0; 2];
    let mut inverse_inertia = [0.0; 2];
    let mut velocity = [Vec2::ZERO; 2];
    for (i, object) in [a, b].into_iter().enumerate() {
        let body_frame=super::forces::mass_frame(world,object.entity);
        let Ok(mut transform) = world.get::<&mut Transform>(object.entity) else {
            continue;
        };
        centers[i] = body_frame.map_or(transform.position.truncate(),|mass|mass.world_center(&transform));
        if depth > 0.0 && normal_response > 0. {
            let side = if i == 0 { -1.0 } else { 1.0 };
            transform.position += (normal * inverse_axes[i] * (side * depth / normal_response)).extend(0.0);
        }
        drop(transform);
        if !object.settings.lock_rotation {
            inverse_inertia[i] = if inverse_masses[i] > 0.0 {
                super::moment_of_inertia(world, object.entity).map_or(0., |i| i.recip())
            } else {
                0.
            };
            spins[i] = world
                .get::<&AngularVelocity2D>(object.entity)
                .map_or(0.0, |angular| angular.0);
        }
        velocity[i] = world
            .get::<&Velocity>(object.entity)
            .map_or(Vec2::ZERO, |velocity| velocity.0);
    }
    let arms = manifold
        .points
        .map(|point| centers.map(|center| point - center));
    let relative_at = |i: usize| {
        velocity[1] + arms[i][1].perp() * spins[1] - velocity[0] - arms[i][0].perp() * spins[0]
    };
    let response = |i: usize, j: usize, axis: Vec2| {
        linear_response(axis)
            + (0..2)
                .map(|body| {
                    arms[i][body].perp_dot(axis)
                        * arms[j][body].perp_dot(axis)
                        * inverse_inertia[body]
                })
                .sum::<f32>()
    };
    let rhs = [0, 1].map(|i| {
        let approach = relative_at(i).dot(normal);
        let bounce = if target_speed == 0. && approach < -bounce_threshold {
            manifold.surface.map_or_else(|| materials[0]
                .bounce_combine
                .unwrap_or(super::MaterialCombine2D::Maximum)
                .combine(
                    materials[1]
                        .bounce_combine
                        .unwrap_or(super::MaterialCombine2D::Maximum),
                    materials[0].restitution,
                    materials[1].restitution,
                ), |s| s.bounce)
        } else {
            0.0
        };
        target_speed - (1.0 + bounce) * approach
    });
    let diagonal = [response(0, 0, normal), response(1, 1, normal)];
    let strengths = if diagonal[0] == 0. || (manifold.count > 1 && diagonal[1] == 0.) {
        [0,1].map(|i| if i < manifold.count && diagonal[i] > 0. { (rhs[i]/diagonal[i]).max(0.) } else {0.})
    } else if manifold.count == 1 {
        [(rhs[0] / diagonal[0]).max(0.0), 0.0]
    } else {
        normal_impulses(rhs, diagonal, response(0, 1, normal))
    };
    let strength = strengths[0] + strengths[1];
    if strength <= 0.0 {
        return depth > 1e-5;
    }
    let normal_impulse = normal * strength;
    let point = manifold.points[0].lerp(manifold.points[1], strengths[1] / strength);
    let mut levers = centers.map(|center| point - center);
    if manifold.surface.is_some() && depth > 0. {
        // The midpoint lies halfway inside each surface after integration.
        // Friction acts at each body's own witness, not inside the overlap.
        let half_overlap = normal * (0.5 * depth);
        levers[0] += half_overlap;
        levers[1] -= half_overlap;
    }
    let tangent = normal.perp();
    let normal_torques = levers.map(|lever| lever.perp_dot(normal_impulse));
    let after_normal = [0, 1].map(|body| {
        let sign = if body == 0 { -1.0 } else { 1.0 };
        velocity[body]
            + sign * normal_impulse * inverse_axes[body]
            + levers[body].perp()
                * (spins[body] + sign * normal_torques[body] * inverse_inertia[body])
    });
    let friction_limit = manifold.surface.map_or_else(|| materials[0]
        .friction_combine
        .unwrap_or(super::MaterialCombine2D::Mean)
        .combine(
            materials[1]
                .friction_combine
                .unwrap_or(super::MaterialCombine2D::Mean),
            materials[0].friction,
            materials[1].friction,
        ), |s| s.friction) * strength;
    let tangent_mass = linear_response(tangent)
        + (0..2)
            .map(|body| levers[body].perp_dot(tangent).powi(2) * inverse_inertia[body])
            .sum::<f32>();
    let belt = manifold.surface.map_or(0., |s| s.tangent_speed);
    let drag = if tangent_mass > 0. {
        ((-belt - (after_normal[1] - after_normal[0]).dot(tangent)) / tangent_mass)
            .clamp(-friction_limit, friction_limit)
    } else { 0. };
    for i in 0..manifold.count {
        manifold.response[i]=ContactResponse2D{normal:strengths[i],tangent:drag*(strengths[i]/strength),relative_velocity:relative_at(i)};
    }
    let impulse = normal_impulse + tangent * drag;
    let mut torque = levers.map(|lever| lever.perp_dot(impulse));
    let spin_response = inverse_inertia[0] + inverse_inertia[1];
    if let Some(surface) = manifold.surface.filter(|s| s.rolling > 0. && spin_response > 0.) {
        let relative = spins[1] - spins[0] + torque[0] * inverse_inertia[0] + torque[1] * inverse_inertia[1];
        let limit = surface.rolling * strength;
        let rolling_impulse = (-relative / spin_response).clamp(-limit, limit);
        torque = torque.map(|t| t + rolling_impulse);
    }
    for (i, object) in [a, b].into_iter().enumerate() {
        let applied = if i == 0 { -impulse } else { impulse };
        if let Ok(mut velocity) = world.get::<&mut Velocity>(object.entity) {
            velocity.0 += applied * inverse_axes[i];
        }
        if let Ok(mut angular) = world.get::<&mut AngularVelocity2D>(object.entity) {
            angular.0 += torque[i] * (if i == 0 { -1.0 } else { 1.0 }) * inverse_inertia[i];
        }
        if applied.length_squared() > 1e-6 {
            if let Ok(mut sleep) = world.get::<&mut BodySleep2D>(object.entity) {
                sleep.wake();
            }
        }
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::physics::{step_bodies, TriggerEvent2D, TriggerEventKind2D, TriggerTracker2D};

    fn box_shape() -> Collider2D {
        Collider2D {
            half_extents: Vec2::splat(0.5),
        }
    }

    #[test]
    fn old_hits_stay_invalid_after_replacing_the_same_collider() {
        use crate::hierarchy::component_lookup::{ComponentRegistry2D, ComponentSearch2D};
        let mut scene = crate::runtime_scenes::RuntimeScenes::default();
        let entity = scene.world_mut().spawn((Transform::default(), box_shape()));
        let query = PhysicsQuery2D::new(scene.world());
        let cast = |q: &PhysicsQuery2D| q.raycast(-Vec2::X, Vec2::X, 2., PhysicsFilter2D::default()).unwrap();
        let old = cast(&query);
        let detailed = query.first_region_cast(RegionCast2D::ray(-Vec2::X, Vec2::X, 2.), PhysicsFilter2D::default()).unwrap();
        let handle = ComponentRegistry2D::component_in_scene::<Collider2D>(
            &scene, entity, ComponentSearch2D::Object, true,
        ).unwrap();
        assert!(handle.remove_in_scene::<Collider2D>(&mut scene));
        scene.world_mut().insert_one(entity, box_shape()).unwrap();
        let fresh = cast(&PhysicsQuery2D::new(scene.world()));
        assert!(fresh.has_collider(scene.world()));
        assert!(!old.has_collider(scene.world()));
        assert!(!detailed.has_collider(scene.world()));
        assert!(!cast(&query).has_collider(scene.world()));
        assert_eq!(old.compare_to(fresh, scene.world()), 1);
        assert_eq!(fresh.compare_to(old, scene.world()), -1);
    }

    #[test]
    fn ray_results_compare_fractions_and_check_collider_lifetime() {
        let mut world = World::new();
        let box_entity = world.spawn((Transform::default(), box_shape()));
        let query = PhysicsQuery2D::new(&world);
        let cast = |x, limit| query.raycast(Vec2::new(x, 0.), Vec2::X, limit, PhysicsFilter2D::default()).unwrap();
        let near = cast(-4., 4.);
        let far = cast(-11., 100.);
        let unlimited = cast(-4., f32::INFINITY);
        assert_eq!((near.fraction, far.fraction, unlimited.fraction), (0.875, 0.105, 3.5));
        assert_eq!(near.compare_to(far, &world), 1);
        assert_eq!(far.compare_to(near, &world), -1);
        let detailed = query.first_region_cast(RegionCast2D::ray(-4. * Vec2::X, Vec2::X, 4.), PhysicsFilter2D::default()).unwrap();
        assert_eq!(RegionCastHit2D::compare_hits(Some(detailed), None, &world), -1);
        assert_eq!(RegionCastHit2D::compare_hits(None, None, &world), 1);
        world.insert_one(box_entity, CircleCollider2D { offset: Vec2::ZERO, radius: 0.1 }).unwrap();
        world.remove_one::<Collider2D>(box_entity).unwrap();
        assert!(!near.has_collider(&world));
        assert!(!detailed.has_collider(&world));
        assert_eq!(near.compare_to(far, &world), 1);
    }
    #[test]
    fn tilemap_refresh_updates_only_its_geometry_in_a_retained_query() -> anyhow::Result<()> {
        let mut world = World::new();
        let grid = Grid2D::default();
        let tile = world.spawn((Transform::default(), grid, Tilemap2D { collider:true, ..Default::default() }));
        let body = world.spawn((Transform::at(Vec2::X.extend(0.)*8.), box_shape()));
        let mut q = PhysicsQuery2D::new(&world);
        let filter=PhysicsFilter2D::default();
        world.get::<&mut Transform>(body)?.position.x=16.;
        world.get::<&mut Tilemap2D>(tile)?.set_tile([0,0],Some(Default::default()))?;
        q.process_tilemap_changes(&world,tile);
        assert_eq!(q.overlap_point(grid.center([0,0]),filter),[tile]);
        assert_eq!(q.overlap_point(Vec2::X*8.,filter),[body]);
        world.get::<&mut Tilemap2D>(tile)?.clear_all_tiles();
        q.process_tilemap_changes(&world,tile);
        assert!(q.overlap_point(grid.center([0,0]),filter).is_empty());
        Ok(())
    }

    #[test]
    fn sync_transforms_refreshes_retained_queries_without_losing_their_filter() -> anyhow::Result<()> {
        let mut world = World::new();
        let entity = world.spawn((Transform::default(), box_shape()));
        let filter = PhysicsFilter2D::default();
        let mut query = PhysicsQuery2D::new(&world);
        query.ranges.set_depth(-1.,1.)?;
        assert_eq!(query.overlap_point(Vec2::ZERO,filter),[entity]);
        world.get::<&mut Transform>(entity)?.position.x = 2.;
        assert_eq!(query.overlap_point(Vec2::ZERO,filter),[entity]);
        query.sync_transforms(&world);
        assert!(query.overlap_point(Vec2::ZERO,filter).is_empty());
        assert_eq!(query.overlap_point(Vec2::X*2.,filter),[entity]);
        world.get::<&mut Transform>(entity)?.position.z=4.;
        query.sync_transforms(&world);
        assert!(query.overlap_point(Vec2::X*2.,filter).is_empty());
        Ok(())
    }

    #[test]
    fn touching_faces_report_two_points_and_circles_only_one() {
        let box_at = |x, y| ConvexShape::primitive(Vec2::new(x, y), box_shape().into());
        let a = box_at(0.0, 0.0);
        let b = box_at(0.0, 0.5);
        let (normal, depth) = a.contact(&b).unwrap();
        let patch = ContactManifold2D::new(&a, &b, normal, depth, [Vec2::ZERO; 2]);
        assert_eq!(patch.points().len(), 2);
        let p = patch.points();
        assert!((p[0].x + p[1].x).abs() < 1e-5 && (p[0].y - p[1].y).abs() < 1e-5);
        let ball = ConvexShape::primitive(
            Vec2::new(0.0, 0.5),
            CircleCollider2D {
                radius: 0.4,
                offset: Vec2::ZERO,
            }
            .into(),
        );
        let (n, d) = a.contact(&ball).unwrap();
        assert_eq!(
            ContactManifold2D::new(&a, &ball, n, d, [Vec2::ZERO; 2])
                .points()
                .len(),
            1
        );
        assert_eq!(normal_impulses([1.0, 1.0], [3.0, 3.0], 1.0), [0.25, 0.25]);
    }

    #[test]
    fn dynamic_bodies_crossing_in_one_step_exchange_momentum_and_emit_contacts(
    ) -> anyhow::Result<()> {
        let mut world = World::new();
        let body = Rigidbody2D {
            gravity_scale: 0.0,
            ..Default::default()
        };
        let settings = CollisionSettings2D {
            restitution: 1.0,
            ..Default::default()
        };
        let a = world.spawn((
            Transform::at((-Vec2::X).extend(0.0)),
            Velocity(Vec2::X * 30.0),
            box_shape(),
            body,
            settings,
        ));
        let b = world.spawn((
            Transform::at(Vec2::X.extend(0.0)),
            Velocity(-Vec2::X * 30.0),
            box_shape(),
            body,
            settings,
        ));
        let mut contacts = CollisionTracker2D::default();

        step_bodies(&mut world, 0.1);
        assert!(world.get::<&Transform>(a)?.position.x <= -0.499);
        assert!(world.get::<&Transform>(b)?.position.x >= 0.499);
        assert_eq!(world.get::<&Velocity>(a)?.0, -Vec2::X * 30.0);
        assert_eq!(world.get::<&Velocity>(b)?.0, Vec2::X * 30.0);
        let event=contacts.update(&world)[0];
        assert_eq!(event.kind,CollisionEventKind2D::Enter);
        let impulse:f32=event.contacts().map(|p|p.normal_impulse).sum();
        assert!((impulse-60.).abs()<1e-4,"{impulse}");
        assert!(event.contacts().all(|p| p.relative_velocity.dot(p.normal)<=-59.9 && p.tangent_impulse.abs()<1e-5));
        assert_eq!(contacts.update(&world)[0].kind, CollisionEventKind2D::Stay);
        step_bodies(&mut world, 0.1);
        assert_eq!(contacts.update(&world)[0].kind, CollisionEventKind2D::Exit);
        Ok(())
    }

    #[test]
    fn swept_static_face_reports_stopping_impulse_and_incoming_speed() -> anyhow::Result<()> {
        let mut world=World::new();
        let body=Rigidbody2D{gravity_scale:0.,..Default::default()};
        world.spawn((Transform::default(),box_shape()));
        world.spawn((Transform::at(Vec2::Y.extend(0.)),Velocity(-Vec2::Y*3.),box_shape(),body));
        step_bodies(&mut world,0.1);
        let mut tracker=CollisionTracker2D::default();
        let event=tracker.update(&world)[0];
        let normal:f32=event.contacts().map(|v|v.normal_impulse).sum();
        assert!((normal-3.*body.mass).abs()<1e-4,"{normal}");
        assert!(event.contacts().all(|v| v.relative_velocity.dot(v.normal) < -2.9));
        Ok(())
    }
    #[test]
    fn raycast_uses_geometry_and_layer_filter() -> anyhow::Result<()> {
        let mut world = World::new();
        let circle = CircleCollider2D {
            radius: 1.0,
            offset: Vec2::ZERO,
        };
        world.spawn((
            Transform::at(Vec2::X.extend(0.0)),
            box_shape(),
            TriggerZone2D,
        ));
        let circle_entity = world.spawn((
            Transform::at(Vec2::new(3.0, 0.6).extend(0.0)),
            circle,
            CollisionSettings2D {
                layer: 4,
                ..Default::default()
            },
        ));
        let hit =
            raycast_2d(&world, Vec2::ZERO, 5.0 * Vec2::X, 5.0, 1 << 4, false).expect("circle hit");
        assert_eq!(hit.entity, circle_entity);
        assert!((hit.distance - 2.2).abs() < 1e-4);
        assert!((hit.normal - Vec2::new(-0.8, -0.6)).length() < 1e-4);
        assert!(raycast_2d(&world, Vec2::ZERO, Vec2::X, 5.0, 1, false).is_none());
        assert!(raycast_2d(&world, Vec2::ZERO, Vec2::X, 5.0, 1, true).is_some());
        Ok(())
    }

    #[test]
    fn casts_and_oriented_overlaps_share_geometry_and_filters() {
        let mut world = World::new();
        let far = world.spawn((Transform::at(Vec2::new(4.0, 0.0).extend(0.0)), box_shape()));
        let near = world.spawn((Transform::at(Vec2::new(1.0, 0.0).extend(0.0)), box_shape()));
        let q = PhysicsQuery2D::new(&world);
        let filter = PhysicsFilter2D::default();
        let all = q.raycast_all(Vec2::ZERO, Vec2::X, f32::INFINITY, filter);
        assert_eq!(
            all.iter().map(|h| h.entity).collect::<Vec<_>>(),
            [near, far]
        );
        assert_eq!(q.linecast_all(Vec2::ZERO, Vec2::X * 2.0, filter),
            [RayHit2D { fraction: 0.25, ..all[0] }]);
        assert_eq!(all[0].fraction, 0.5);
        assert!(q.linecast(Vec2::ZERO, Vec2::ZERO, filter).is_none());
        assert_eq!(q.overlap_point(Vec2::X, filter), [near]);
        assert!(q
            .overlap_point(
                Vec2::X,
                PhysicsFilter2D {
                    ignore: Some(near),
                    ..filter
                }
            )
            .is_empty());
        assert_eq!(
            q.overlap_capsule(
                Vec2::ZERO,
                Vec2::new(0.2, 3.0),
                std::f32::consts::FRAC_PI_2,
                filter
            ),
            [near]
        );
        assert!(q
            .overlap_box(Vec2::ZERO, Vec2::new(0.2, 3.0), 0.0, filter)
            .is_empty());
        assert_eq!(q.overlap_area(Vec2::splat(1.2), Vec2::ZERO, filter), [near]);
    }

    #[test]
    fn swept_shapes_hit_the_obstacle_face_at_the_expected_distance() {
        let mut world = World::new();
        let target = world.spawn((Transform::at(Vec2::new(4.0, 0.0).extend(0.0)), box_shape()));
        let q = PhysicsQuery2D::new(&world);
        let f = PhysicsFilter2D::default();
        for hit in [
            q.box_cast(Vec2::ZERO, Vec2::new(2.0, 0.5), 0.0, Vec2::X, 5.0, f),
            q.capsule_cast(
                Vec2::ZERO,
                Vec2::new(0.5, 2.0),
                std::f32::consts::FRAC_PI_2,
                Vec2::X,
                5.0,
                f,
            ),
        ] {
            let hit = hit.unwrap();
            assert_eq!(hit.entity, target);
            assert!((hit.distance - 2.5).abs() < 1e-4);
            assert!(hit.normal.distance(-Vec2::X) < 1e-4);
            assert!(hit.point.distance(Vec2::new(3.5, 0.0)) < 1e-4);
        }
        assert!(q
            .box_cast(Vec2::ZERO, Vec2::ONE, 0.0, Vec2::X, 2.0, f)
            .is_none());
    }

    #[test]
    fn fast_trigger_crossings_respect_both_layer_masks() -> anyhow::Result<()> {
        let mut world = World::new();
        let trigger = world.spawn((Transform::default(), box_shape(), TriggerZone2D));
        let actor = world.spawn((
            Transform::at((-Vec2::X * 5.0).extend(0.0)),
            box_shape(),
            Velocity(Vec2::X),
        ));
        let mut tracker = TriggerTracker2D::default();
        tracker.begin_step(&world);
        world.get::<&mut Transform>(actor)?.position.x = 5.0;
        assert_eq!(
            tracker.update(&world),
            [
                TriggerEvent2D {
                    kind: TriggerEventKind2D::Enter,
                    trigger,
                    other: actor
                },
                TriggerEvent2D {
                    kind: TriggerEventKind2D::Exit,
                    trigger,
                    other: actor
                }
            ]
        );

        world.insert_one(
            trigger,
            CollisionSettings2D {
                mask: 0,
                ..Default::default()
            },
        )?;
        tracker.begin_step(&world);
        world.get::<&mut Transform>(actor)?.position.x = -5.0;
        assert!(tracker.update(&world).is_empty());
        Ok(())
    }
}

#[cfg(test)]
mod range_tests {
    use super::*;
    #[test]
    fn bounded_query_outputs_retain_nearest_hit_and_lowest_depth() -> anyhow::Result<()> {
        let mut world = World::new();
        let far = world.spawn((
            Transform::at(Vec2::new(4., 0.).extend(0.)),
            Collider2D {
                half_extents: Vec2::ONE,
            },
        ));
        let near = world.spawn((
            Transform::at(Vec2::ZERO.extend(3.)),
            Collider2D {
                half_extents: Vec2::ONE,
            },
        ));
        let q = PhysicsQuery2D::new(&world);
        let filter = PhysicsFilter2D::default();
        let mut output = [RayHit2D {
            revision: ColliderRevision::default(),
            entity: far,
            kind: ColliderKind2D::Box,
            distance: 0.,
            fraction: 0.,
            normal: Vec2::ZERO,
            point: Vec2::ZERO,
        }];
        assert_eq!(
            q.raycast_into(-3. * Vec2::X, Vec2::X, 10., filter, &mut output),
            1
        );
        assert_eq!(output[0].entity, near);
        let shape = super::super::geometry::PhysicsGeometry2D::circle(Vec2::ZERO, 10.)?;
        let mut overlaps = [near];
        assert_eq!(q.overlap_geometry_into(&shape, filter, &mut overlaps), 1);
        assert_eq!(overlaps[0], far);
        Ok(())
    }
    #[test]
    fn component_mesh_respects_body_pose_and_edge_closure() {
        let mut world = World::new();
        let offset = Vec2::new(8., -3.);
        let mut transform = Transform::at(offset.extend(0.));
        transform.rotation = Quat::from_rotation_z(std::f32::consts::FRAC_PI_2);
        let points = vec![Vec2::ZERO, Vec2::X * 2., Vec2::new(0.5, 0.2), Vec2::Y, Vec2::ZERO];
        let body = world.spawn((transform, Rigidbody2D::default(), Collider2D { half_extents: Vec2::ONE },
            EdgeCollider2D { radius: 0., points: points.clone() }));
        let fixed = world.spawn((transform, EdgeCollider2D { radius: 0., points }));
        let quad = world.spawn((Transform::default(), EdgeCollider2D { radius: 0., points: vec![
            Vec2::ZERO, Vec2::X * 2., Vec2::splat(2.), Vec2::Y, Vec2::ZERO,
        ] }));
        let open = world.spawn((transform, EdgeCollider2D { radius: 0., points: vec![Vec2::ZERO, Vec2::X, Vec2::Y] }));
        let q = PhysicsQuery2D::new(&world);
        let key = |entity| ColliderKey2D { entity, kind: ColliderKind2D::Edge };
        for position in [false, true] {
            for rotation in [false, true] {
                let mesh = q.component_mesh(key(body), position, rotation, 16).unwrap();
                assert_eq!(mesh.vertices.len(), 3);
                assert_eq!(mesh.triangles.len(), 1);
                let tip = if rotation { Vec2::Y } else { Vec2::X } * 2.;
                let tip = if position { tip + offset } else { tip };
                assert!(mesh.vertices.iter().any(|v| v.distance(tip) < 1e-5));
                let fixed_mesh = q.component_mesh(key(fixed), position, rotation, 16).unwrap();
                assert!(fixed_mesh.vertices.iter().any(|v| v.distance(offset + Vec2::Y * 2.) < 1e-5));
            }
        }
        assert!(q.component_mesh(key(open), true, true, 16).is_none());
        let refined = q.component_mesh_with_triangulation(key(quad), false, false, 16, true).unwrap();
        assert_eq!(q.component_mesh(key(quad), false, false, 16).unwrap().triangles, refined.triangles);
        assert_eq!(refined.triangles.len(), 2);
        for indices in refined.triangles {
            let corners = indices.map(|i| refined.vertices[i]);
            assert!((corners[1] - corners[0]).perp_dot(corners[2] - corners[0]) < 0.);
            assert!(corners.contains(&(2. * Vec2::X)) && corners.contains(&Vec2::Y));
        }
    }

    #[test]
    fn depth_filters_overlaps_while_normal_filters_hits() -> anyhow::Result<()> {
        let mut world = World::new();
        let body = world.spawn((
            Transform::at(Vec2::ZERO.extend(4.)),
            Collider2D {
                half_extents: Vec2::ONE,
            },
        ));
        let mut q = PhysicsQuery2D::new(&world);
        let filter = PhysicsFilter2D::default();
        let mesh = q.collider_mesh(body, 16).unwrap();
        assert_eq!(mesh.vertices.len(), 4);
        assert_eq!(mesh.triangles.len(), 2);
        q.ranges.set_depth(2., 3.)?;
        assert!(q.overlap_point(Vec2::ZERO, filter).is_empty());
        q.ranges.outside_depth = true;
        q.ranges.set_normal_angle(350., 10.)?;
        assert_eq!(q.overlap_point(Vec2::ZERO, filter), [body]);
        assert!(q.raycast(-2. * Vec2::X, Vec2::X, 4., filter).is_none());
        assert_eq!(
            q.raycast(2. * Vec2::X, -Vec2::X, 4., filter)
                .unwrap()
                .entity,
            body
        );
        q.ranges.clear_normal_angle();
        q.ranges.clear_depth();
        assert!(q
            .box_cast(-2. * Vec2::X, Vec2::ONE, 0., Vec2::X, 4., filter)
            .is_some());
        Ok(())
    }
}

#[cfg(test)]
mod entity_filter_tests {
    use super::*;
    #[test]
    fn clearing_layer_selection_preserves_trigger_selection() {
        let mut world = World::new();
        let trigger = world.spawn((
            TriggerZone2D,
            CollisionSettings2D {
                layer: 31,
                ..Default::default()
            },
        ));
        let ordinary = world.spawn(());
        let mut filter = PhysicsFilter2D {
            mask: 1,
            ..Default::default()
        };
        assert!(filter.filters_entity_layer(&world, trigger));
        assert!(filter.filters_entity_trigger(&world, trigger));
        assert!(!filter.filters_entity_layer(&world, ordinary));
        assert!(!filter.filters_entity_trigger(&world, ordinary));
        filter.clear_layer_mask();
        assert!(!filter.filters_entity_layer(&world, trigger));
        assert!(filter.filters_entity_trigger(&world, trigger));
        filter.include_triggers = true;
        assert!(!filter.filters_entity_trigger(&world, trigger));
    }
}

#[cfg(test)]
mod collider_cast_tests {
    use super::*;
    #[test]
    fn sweeps_ignore_the_source_and_truncate_by_distance() {
        let mut world = World::new();
        let create = |w: &mut World, x: f32| {
            w.spawn((
                Transform::at(Vec2::new(x, 0.).extend(0.)),
                Collider2D {
                    half_extents: Vec2::splat(0.5),
                },
            ))
        };
        let source = create(&mut world, 0.);
        let far = create(&mut world, 6.);
        let near = create(&mut world, 3.);
        let query = PhysicsQuery2D::new(&world);
        let all = query.cast_collider(source, Vec2::X, 10., Default::default());
        assert_eq!(
            all.iter().map(|h| h.entity).collect::<Vec<_>>(),
            [near, far]
        );
        assert!((all[0].distance - 2.).abs() < 1e-4);
        let mut buf = [all[1]];
        assert_eq!(
            query.cast_collider_into(source, Vec2::X, 10., Default::default(), &mut buf),
            1
        );
        assert_eq!(buf[0], all[0]);
    }
}

#[cfg(test)]
mod target_rotation_tests;

#[cfg(test)]
mod touching_tests;
