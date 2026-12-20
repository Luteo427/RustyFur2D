mod contacts;
pub(crate) mod simulation_layers;
pub use simulation_layers::{simulate_layers, SimulationEvents2D};
pub mod composite_collider;
mod motion_target;
pub use motion_target::{move_body_position,move_body_rotation,move_body_rotation_quat,move_body_pose,move_body_pose_quat,set_body_rotation,set_body_rotation_quat};
pub(crate) use contacts::SolvedContactPatches;
mod forces;
pub use forces::{BodyMassFrame2D,world_center_of_mass,add_force_at_position, add_torque, moment_of_inertia, sleep_body};
pub mod composition;
pub mod callbacks;
pub mod draw;
pub mod geometry;
pub mod math;
pub mod defaults;
mod mask;
pub mod layers;
pub mod shape_group;
pub use mask::{PhysicsBitIndices, PhysicsMask, ShapeContactFilter2D};
mod paths;
pub mod plane;
pub mod chain_segment;
pub mod policy;
mod sprite_mask;
mod sprite_outline;
pub(crate) use sprite_outline::smooth_pixel_hull;
mod triggers;
pub mod world;

pub use contacts::{BodyCast2D, ColliderInspection2D, ColliderOffsets2D, ColliderRayOptions2D, ColliderShapeSet2D, ShapeBounds3,
    ColliderCollisionEvent2D, ColliderContactPoint2D, TouchingSelection2D, AngularVelocity2D, BodySleep2D, ColliderDistance2D, ColliderHit2D, ColliderKey2D, ColliderKind2D, ColliderMesh2D, CollisionEvent2D, CollisionEventKind2D,
    CollisionPoint2D, ContactResponse2D, CollisionSettings2D, CollisionTracker2D, ContactManifold2D, ContactRanges2D, PhysicsFilter2D,
    PhysicsQuery2D, OverlapRegion2D, RegionCast2D, RegionCastHit2D, RayHit2D, raycast_2d,
};
pub use triggers::{TriggerEvent2D, TriggerEventKind2D, TriggerTracker2D};

#[derive(
    Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, serde::Serialize, serde::Deserialize,
)]
pub enum MaterialCombine2D {
    Average,
    Mean,
    Multiply,
    Minimum,
    Maximum,
}
impl MaterialCombine2D {
    pub fn combine(self, other: Self, a: f32, b: f32) -> f32 {
        match self.max(other) {
            Self::Average => (a + b) * 0.5,
            Self::Mean => (a * b).sqrt(),
            Self::Multiply => a * b,
            Self::Minimum => a.min(b),
            Self::Maximum => a.max(b),
        }
    }
    pub const ALL: [Self; 5] = [
        Self::Average,
        Self::Mean,
        Self::Multiply,
        Self::Minimum,
        Self::Maximum,
    ];
}
#[derive(Clone, Copy, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct PhysicsMaterial2D {
    pub friction_combine: Option<MaterialCombine2D>,
    pub bounce_combine: Option<MaterialCombine2D>,
    pub friction: f32,
    pub restitution: f32,
}

#[derive(Clone,Debug,PartialEq,serde::Serialize,serde::Deserialize)]
pub struct NamedPhysicsMaterial2D {pub name:String,pub material:PhysicsMaterial2D}
impl NamedPhysicsMaterial2D {
    pub fn apply(&self,world:&mut hecs::World,entity:hecs::Entity)->anyhow::Result<()> {
        self.material.validate()?;
        let mut settings=contacts::settings(world,entity);
        settings.friction=self.material.friction;
        settings.restitution=self.material.restitution;
        settings.friction_combine=self.material.friction_combine;
        settings.bounce_combine=self.material.bounce_combine;
        world.insert(entity,(self.material,settings))?;
        Ok(())
    }
}
impl PhysicsMaterial2D {
    pub fn named(name:impl Into<String>)->NamedPhysicsMaterial2D {
        NamedPhysicsMaterial2D{name:name.into(),material:Self{friction:0.4,restitution:0.,friction_combine:Some(MaterialCombine2D::Mean),bounce_combine:Some(MaterialCombine2D::Maximum)}}
    }
    pub fn validate(self) -> anyhow::Result<()> {
        anyhow::ensure!((0.0..=1.0).contains(&self.friction) && (0.0..=1.0).contains(&self.restitution),
            "Friction and restitution must be in [0, 1]");
        Ok(())
    }
    pub(crate) const EXTENSION: &'static str = "rfphysics";

    pub(crate) fn valid_path(path: &str) -> bool {
        crate::assets::valid_asset_path(path)
            && std::path::Path::new(path)
                .extension()
                .is_some_and(|extension| extension.eq_ignore_ascii_case(Self::EXTENSION))
    }

    pub(crate) fn load(root: &std::path::Path, relative: &str) -> anyhow::Result<Self> {
        use anyhow::{Context, ensure};
        ensure!(Self::valid_path(relative), "Invalid physics material path");
        let root = root.canonicalize()?;
        let path = root
            .join(relative)
            .canonicalize()
            .with_context(|| format!("Opening {relative}"))?;
        ensure!(
            path.starts_with(&root) && path.is_file() && path.metadata()?.len() <= 16 * 1024,
            "Physics material must be a file inside Assets of at most 16 KiB"
        );
        let material: Self = ron::from_str(&std::fs::read_to_string(path)?)?;
        material.validate()?;
        Ok(material)
    }
}

use crate::components::{
    BodyType2D, CapsuleCollider2D, CapsuleDirection2D, CircleCollider2D, Collider2D,
    ConstantForce2D, EdgeCollider2D, PlatformEffector2D, PolygonCollider2D, Rigidbody2D, Transform,
    TriggerZone2D, Velocity,
};
use crate::object_components::CompoundCollider2D;
use crate::tiles::{Grid2D, Tilemap2D};
use glam::Vec2;
use paths::ConvexShape;

/// An axis-aligned box or segment expanded by a radius.
#[derive(Clone, Copy, Debug)]
pub struct CollisionShape2D {
    pub(crate) half_extents: Vec2,
    pub(crate) radius: f32,
    pub(crate) offset: Vec2,
}

impl From<Collider2D> for CollisionShape2D {
    fn from(collider: Collider2D) -> Self {
        Self {
            half_extents: collider.half_extents,
            radius: 0.0,
            offset: Vec2::ZERO,
        }
    }
}

impl From<CircleCollider2D> for CollisionShape2D {
    fn from(collider: CircleCollider2D) -> Self {
        Self {
            half_extents: Vec2::ZERO,
            radius: collider.radius,
            offset: collider.offset,
        }
    }
}

impl From<CapsuleCollider2D> for CollisionShape2D {
    fn from(collider: CapsuleCollider2D) -> Self {
        let axis = match collider.direction {
            CapsuleDirection2D::Horizontal => Vec2::X,
            CapsuleDirection2D::Vertical => Vec2::Y,
        };
        Self {
            half_extents: axis * collider.half_segment,
            radius: collider.radius,
            offset: collider.offset,
        }
    }
}

fn shapes(
    box_collider: Option<&Collider2D>,
    circle: Option<&CircleCollider2D>,
    capsule: Option<&CapsuleCollider2D>,
) -> impl Clone + Iterator<Item = CollisionShape2D> {
    [
        box_collider.copied().map(Into::into),
        circle.copied().map(Into::into),
        capsule.copied().map(Into::into),
    ]
    .into_iter()
    .flatten()
}

/// Collect the box and tile obstacles for callers using the AABB API.
pub fn static_obstacles(world: &hecs::World, except: hecs::Entity) -> Vec<(Vec2, Collider2D)> {
    movement_obstacles(world, except)
        .into_iter()
        .filter(|(_, shape)| shape.radius == 0.0)
        .map(|(center, shape)| {
            (
                center,
                Collider2D {
                    half_extents: shape.half_extents,
                },
            )
        })
        .collect()
}

/// Collect the obstacles for a caller moving a shape directly, including dynamic bodies.
pub fn movement_obstacles(
    world: &hecs::World,
    except: hecs::Entity,
) -> Vec<(Vec2, CollisionShape2D)> {
    if world.get::<&TriggerZone2D>(except).is_ok() {
        return Vec::new();
    }
    let policy = policy::snapshot(world);
    collect_obstacles(
        world,
        |entity, _| {
            entity != except
                && is_solid(world, entity)
                && policy::allows(policy.as_deref(), except, contacts::settings(world, except), entity, contacts::settings(world, entity))
        },
        None,
    )
    .into_iter()
    .map(|(center, shape, _)| (center, shape))
    .collect()
}

fn is_solid(world: &hecs::World, entity: hecs::Entity) -> bool {
    world.get::<&TriggerZone2D>(entity).is_err()
}

#[derive(Clone,Copy)]
struct ObstacleSurface { entity:hecs::Entity, material:Option<PhysicsMaterial2D> }
type Surface=Option<ObstacleSurface>;
type PrimitiveObstacle=(Vec2,CollisionShape2D,Surface);
fn surface(world:&hecs::World,entity:hecs::Entity)->Surface {
    Some(ObstacleSurface{entity,material:world.get::<&PhysicsMaterial2D>(entity).ok().map(|m|*m)})
}

/// Collision geometry for a single movement step, including authored paths.
#[derive(Default)]
pub struct WorldObstacles2D {
    primitives: Vec<PrimitiveObstacle>,
    contours: Vec<(ConvexShape, Surface)>,
    one_way_boxes: Vec<PrimitiveObstacle>,
    one_way_edges: Vec<(ConvexShape, Surface)>,
}

impl WorldObstacles2D {
    pub fn for_entity(world: &hecs::World, except: hecs::Entity) -> Self {
        if is_solid(world, except) {
            let filter = contacts::settings(world, except);
            let policy = policy::snapshot(world);
            Self::collect(world, |entity, _| {
                entity != except
                    && policy::allows(
                        policy.as_deref(),
                        except,
                        filter,
                        entity,
                        contacts::settings(world, entity),
                    )
            })
        } else {
            Self::default()
        }
    }

    fn collect(
        world: &hecs::World,
        include: impl Fn(hecs::Entity, Option<&Rigidbody2D>) -> bool,
    ) -> Self {
        let include =
            |entity, body: Option<&Rigidbody2D>| is_solid(world, entity) && include(entity, body);
        let mut one_way_boxes = Vec::new();
        let primitives = collect_obstacles(world, include, Some(&mut one_way_boxes));
        let mut contours = Vec::new();
        let mut one_way_edges = Vec::new();
        for (entity,(t,parts,body)) in world.query::<(&Transform,&simulation_layers::AttachedBodyParts,&Rigidbody2D)>().iter(){
            if include(entity,Some(body)){
                contours.extend(parts.at(*t,Vec2::ZERO).map(|p|(p,surface(world,entity))));
            }
        }
        for (entity, (transform, settings, body, a, b, c, effector)) in world
            .query::<(
                &Transform,
                &CollisionSettings2D,
                Option<&Rigidbody2D>,
                Option<&Collider2D>,
                Option<&CircleCollider2D>,
                Option<&CapsuleCollider2D>,
                Option<&PlatformEffector2D>,
            )>()
            .iter()
        {
            if !settings.follow_rotation || !include(entity, body) {
                continue;
            }
            for (shape, one_way) in [
                a.map(|shape| {
                    (
                        (*shape).into(),
                        effector.is_some_and(|effector| effector.one_way),
                    )
                }),
                b.map(|shape| ((*shape).into(), false)),
                c.map(|shape| ((*shape).into(), false)),
            ]
            .into_iter()
            .flatten()
            {
                let target = if one_way {
                    &mut one_way_edges
                } else {
                    &mut contours
                };
                target.push((
                    ConvexShape::rotated_primitive(*transform, Vec2::ZERO, shape),
                    surface(world, entity),
                ));
            }
        }
        for (entity, (t, polygon, body)) in world
            .query::<(&Transform, &PolygonCollider2D, Option<&Rigidbody2D>)>()
            .iter()
        {
            if include(entity, body) {
                contours.extend(
                    ConvexShape::attached(*t, Vec2::ZERO, Some(polygon), None)
                        .map(|shape| (shape, surface(world, entity))),
                );
            }
        }
        for (entity, (t, compound, body)) in world
            .query::<(&Transform, &CompoundCollider2D, Option<&Rigidbody2D>)>()
            .iter()
        {
            if include(entity, body) {
                contours.extend(
                    ConvexShape::compound(*t, Vec2::ZERO, Some(compound), false)
                        .map(|shape| (shape, surface(world, entity))),
                );
            }
        }
        for (entity, (transform, grid, tilemap, body)) in world
            .query::<(&Transform, &Grid2D, &Tilemap2D, Option<&Rigidbody2D>)>()
            .iter()
        {
            if include(entity, body) {
                let material = surface(world, entity);
                for polygon in tilemap.cell_contours(*grid) {
                    contours.extend(
                        ConvexShape::attached(*transform, Vec2::ZERO, Some(&polygon), None)
                            .map(|shape| (shape, material)),
                    );
                }
            }
        }
        for (entity, (t, edge, body, effector)) in world
            .query::<(
                &Transform,
                &EdgeCollider2D,
                Option<&Rigidbody2D>,
                Option<&PlatformEffector2D>,
            )>()
            .iter()
        {
            if include(entity, body) {
                let target = if effector.is_some_and(|effector| effector.one_way) {
                    &mut one_way_edges
                } else {
                    &mut contours
                };
                target.extend(
                    ConvexShape::attached(*t, Vec2::ZERO, None, Some(edge))
                        .map(|shape| (shape, surface(world, entity))),
                );
            }
        }
        Self {
            primitives,
            contours,
            one_way_boxes,
            one_way_edges,
        }
    }
}

pub fn move_shape_in_world(
    position: Vec2,
    collider: impl Into<CollisionShape2D>,
    delta: Vec2,
    obstacles: &WorldObstacles2D,
) -> Vec2 {
    sweep_world(
        position,
        delta,
        std::iter::once(collider.into()),
        &[],
        obstacles,
    )
    .0
}

fn sweep_world(
    mut position: Vec2,
    delta: Vec2,
    primitives: impl Clone + Iterator<Item = CollisionShape2D>,
    contours: &[ConvexShape],
    obstacles: &WorldObstacles2D,
) -> (Vec2, [Surface; 2]) {
    let mut surfaces = [None; 2];
    for axis in 0..2 {
        let mut travel = delta[axis];
        if travel == 0.0 {
            continue;
        }
        let descending = axis == 1 && travel < 0.0;
        let boxes = obstacles
            .primitives
            .iter()
            .chain(obstacles.one_way_boxes.iter().filter(|_| descending));
        let paths = obstacles
            .contours
            .iter()
            .chain(obstacles.one_way_edges.iter().filter(|_| descending));
        let mut limit = |travel: &mut f32, next, material| {
            if next != *travel {
                *travel = next;
                surfaces[axis] = material;
            }
        };
        for primitive in primitives.clone() {
            for &(center, obstacle, material) in boxes.clone() {
                let next = limit_primitive(position, axis, travel, primitive, center, obstacle);
                limit(&mut travel, next, material);
            }
            if !obstacles.contours.is_empty() || (descending && !obstacles.one_way_edges.is_empty())
            {
                let shape = ConvexShape::primitive(Vec2::ZERO, primitive);
                for (obstacle, material) in paths.clone() {
                    let next = ConvexShape::limit(&shape, obstacle, position, axis, travel);
                    limit(&mut travel, next, *material);
                }
            }
        }
        for shape in contours {
            for &(center, primitive, material) in boxes.clone() {
                let next = shape.limit_against_primitive(center, primitive, position, axis, travel);
                limit(&mut travel, next, material);
            }
            for (obstacle, material) in paths.clone() {
                let next = ConvexShape::limit(shape, obstacle, position, axis, travel);
                limit(&mut travel, next, *material);
            }
        }
        position[axis] += travel;
    }
    (position, surfaces)
}

fn collect_obstacles(
    world: &hecs::World,
    include: impl Fn(hecs::Entity, Option<&Rigidbody2D>) -> bool,
    mut one_way_boxes: Option<&mut Vec<PrimitiveObstacle>>,
) -> Vec<PrimitiveObstacle> {
    let mut obstacles = Vec::new();
    for (entity, (t, collider, body, effector)) in world
        .query::<(
            &Transform,
            &Collider2D,
            Option<&Rigidbody2D>,
            Option<&PlatformEffector2D>,
        )>()
        .iter()
    {
        if include(entity, body) && !contacts::settings(world, entity).follow_rotation {
            let shape = (
                t.position.truncate(),
                (*collider).into(),
                surface(world, entity),
            );
            match one_way_boxes.as_deref_mut() {
                Some(platforms) if effector.is_some_and(|effector| effector.one_way) => {
                    platforms.push(shape)
                }
                _ => obstacles.push(shape),
            }
        }
    }
    append_obstacles::<CircleCollider2D>(world, &include, &mut obstacles);
    append_obstacles::<CapsuleCollider2D>(world, &include, &mut obstacles);
    for (entity, (transform, grid, tilemap, body)) in world
        .query::<(&Transform, &Grid2D, &Tilemap2D, Option<&Rigidbody2D>)>()
        .iter()
    {
        if include(entity, body) {
            let material = surface(world, entity);
            obstacles.extend(
                tilemap
                    .obstacles(*grid, *transform)
                    .map(|(center, shape)| (center, shape.into(), material)),
            );
        }
    }
    obstacles
}

fn append_obstacles<C: hecs::Component + Copy + Into<CollisionShape2D>>(
    world: &hecs::World,
    include: &impl Fn(hecs::Entity, Option<&Rigidbody2D>) -> bool,
    obstacles: &mut Vec<PrimitiveObstacle>,
) {
    obstacles.extend(
        world
            .query::<(&Transform, &C, Option<&Rigidbody2D>)>()
            .iter()
            .filter(|(entity, (_, _, body))| {
                include(*entity, *body) && !contacts::settings(world, *entity).follow_rotation
            })
            .map(|(entity, (transform, shape, _))| {
                (
                    transform.position.truncate(),
                    (*shape).into(),
                    surface(world, entity),
                )
            }),
    );
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ForceMode2D {
    Force,
    Impulse,
}

struct PendingForce2D(Vec2);

/// Applies an impulse immediately, or accumulates force for one valid physics step.
fn validate_runtime_body(world: &hecs::World, entity: hecs::Entity, mut body: Rigidbody2D) -> anyhow::Result<()> {
    if world.get::<&BodyMassFrame2D>(entity).is_ok() {
        anyhow::ensure!(body.mass.is_finite() && body.mass >= 0., "Invalid computed mass");
        body.mass = 1.;
    }
    body.validate()
}

pub fn add_force(
    world: &mut hecs::World,
    entity: hecs::Entity,
    force: Vec2,
    mode: ForceMode2D,
) -> anyhow::Result<()> {
    anyhow::ensure!(force.is_finite(), "Force must be finite");
    let body = *world.get::<&Rigidbody2D>(entity)?;
    validate_runtime_body(world, entity, body)?;
    if body.mass == 0. || body.body_type != BodyType2D::Dynamic
        || world
            .get::<&crate::network::RemoteAuthority2D>(entity)
            .is_ok()
    {
        return Ok(());
    }
    {
        let mut velocity = world.get::<&mut Velocity>(entity)?;
        if mode == ForceMode2D::Impulse {
            let next = velocity.0 + force / body.mass;
            anyhow::ensure!(next.is_finite(), "Velocity overflow");
            velocity.0 = next;
        }
    }
    if mode == ForceMode2D::Force {
        let accumulated = world
            .get::<&PendingForce2D>(entity)
            .map_or(Vec2::ZERO, |f| f.0)
            + force;
        anyhow::ensure!(accumulated.is_finite(), "Force overflow");
        world.insert_one(entity, PendingForce2D(accumulated))?;
    }
    if force != Vec2::ZERO {
        if let Ok(mut sleep) = world.get::<&mut BodySleep2D>(entity) {
            sleep.wake();
        }
    }
    Ok(())
}

/// Pose of an ECS rigid body in the physics XY plane. Scaling does not affect directions.
pub fn body_pose(
    world: &hecs::World,
    entity: hecs::Entity,
) -> anyhow::Result<geometry::PhysicsPose2D> {
    let _body = world.get::<&Rigidbody2D>(entity)?;
    let t = world.get::<&Transform>(entity)?;
    Ok(geometry::PhysicsPose2D {
        position: t.position.truncate(),
        radians: t.rotation.to_euler(glam::EulerRot::XYZ).2,
    })
}
pub fn relative_point_velocity(
    world: &hecs::World,
    entity: hecs::Entity,
    point: Vec2,
) -> anyhow::Result<Vec2> {
    point_velocity(world, entity, body_pose(world, entity)?.point(point))
}
pub fn add_relative_force(
    world: &mut hecs::World,
    entity: hecs::Entity,
    force: Vec2,
    mode: ForceMode2D,
) -> anyhow::Result<()> {
    let radians = world
        .get::<&Transform>(entity)?
        .rotation
        .to_euler(glam::EulerRot::XYZ)
        .2;
    add_force(world, entity, Vec2::from_angle(radians).rotate(force), mode)
}

/// Fingerprint of an entity's local authored collider definitions, independent of world pose.
pub fn collider_shape_hash(world: &hecs::World, entity: hecs::Entity) -> anyhow::Result<u64> {
    let shapes = (
        world.get::<&Collider2D>(entity).ok().map(|c| *c),
        world.get::<&CircleCollider2D>(entity).ok().map(|c| *c),
        world.get::<&CapsuleCollider2D>(entity).ok().map(|c| *c),
        world
            .get::<&PolygonCollider2D>(entity)
            .ok()
            .map(|c| (*c).clone()),
        world
            .get::<&EdgeCollider2D>(entity)
            .ok()
            .map(|c| c.points.clone()),
        world.get::<&CompoundCollider2D>(entity).ok().map(|c| {
            (
                c.polygons.clone(),
                c.edges.clone(),
                c.fixtures
                    .values()
                    .map(|f| (f.geometry.vertices().to_vec(), f.geometry.radius()))
                    .collect::<Vec<_>>(),
            )
        }),
    );
    anyhow::ensure!(
        shapes.0.is_some()
            || shapes.1.is_some()
            || shapes.2.is_some()
            || shapes.3.is_some()
            || shapes.4.is_some()
            || shapes.5.is_some(),
        "Entity has no authored collider shape"
    );
    // FNV-1a keeps the result deterministic between processes for the same schema.
    Ok(ron::to_string(&shapes)?
        .bytes()
        .fold(0xcbf29ce484222325, |h, b| {
            (h ^ u64::from(b)).wrapping_mul(0x100000001b3)
        }))
}

/// Linear velocity plus the tangential velocity from angular motion about the body's center of mass.
pub fn point_velocity(
    world: &hecs::World,
    entity: hecs::Entity,
    point: Vec2,
) -> anyhow::Result<Vec2> {
    let center = world_center_of_mass(world, entity)?;
    let velocity = match world.get::<&Velocity>(entity) {
        Ok(v) => v.0,
        Err(_) if world.entity(entity)?.has::<Rigidbody2D>() => Vec2::ZERO,
        Err(err) => return Err(err.into()),
    };
    let angular = world.get::<&AngularVelocity2D>(entity).map_or(0.0, |v| v.0);
    Ok(velocity + (point - center).perp() * angular)
}

/// Integrates authored bodies and resolves fixed-step contacts in the XY plane.
pub fn step_bodies(world: &mut hecs::World, dt: f32) {
    step_bodies_with_gravity(world, dt, Vec2::new(0.0, -9.81));
}

pub fn step_bodies_with_gravity(world: &mut hecs::World, dt: f32, world_gravity: Vec2) {
    step_bodies_with_options(world, dt, world_gravity, true, None, &mut [], &world::definition::WorldOptions2D::legacy());
}

fn step_bodies_with_options(world: &mut hecs::World, dt: f32, world_gravity: Vec2, continuous: bool, cache: Option<&mut contacts::ContactCache>, touching: &mut [world::fixture_contacts::FixtureContact2D], options: &world::definition::WorldOptions2D) {
    if !world_gravity.is_finite() { return; }
    if !dt.is_finite() || dt <= 0.0 {
        return;
    }
    if world.query::<&Rigidbody2D>().iter().next().is_none() {
        return;
    }
    contacts::resolve_deferred_impacts(world, options.bounce_threshold);
    let obstacles = WorldObstacles2D::collect(world, |_, body| {
        body.is_none_or(|body| body.body_type != BodyType2D::Dynamic)
    });
    for (_, (settings, velocity, angular)) in world.query_mut::<(
        &world::BodyIntegration2D, &mut Velocity, &mut AngularVelocity2D,
    )>() {
        velocity.0 /= 1. + dt * settings.linear_damping;
        angular.0 /= 1. + dt * settings.angular_damping;
        if settings.constraints.rotation { angular.0 = 0.; }
    }
    forces::integrate_torques(world, dt);
    let fields = crate::motion::force_fields(world);
    crate::motion::apply_joint_velocities(world, dt);
    let moving=motion_target::begin(world,dt);
    let previous = world
        .query::<(&Transform, &Rigidbody2D)>()
        .iter()
        .filter_map(|(entity, (transform, body))| {
            (body.body_type != BodyType2D::Static).then_some((entity, *transform))
        })
        .collect();
    let policy = policy::snapshot(world);
    let filtered = policy.is_some()
        || world
            .query::<&CollisionSettings2D>()
            .iter()
            .any(|(_, settings)| settings.mask != u32::MAX);
    let filtered_obstacles = if filtered {
        world
            .query::<&Rigidbody2D>()
            .iter()
            .filter(|(_, body)| body.body_type == BodyType2D::Dynamic)
            .map(|(entity, _)| {
                let filter = contacts::settings(world, entity);
                (
                    entity,
                    WorldObstacles2D::collect(world, |other, body| {
                        body.is_none_or(|body| body.body_type != BodyType2D::Dynamic)
                            && policy::allows(
                                policy.as_deref(),
                                entity,
                                filter,
                                other,
                                contacts::settings(world, other),
                            )
                    }),
                )
            })
            .collect::<std::collections::HashMap<_, _>>()
    } else {
        Default::default()
    };
    let mut surface_impulses=Vec::new();
    for (
        entity,
        (
            transform,
            body,
            velocity,
            box_collider,
            circle,
            capsule,
            polygon,
            edge,
            compound,
            (force, pending_force),
            trigger,
            remote,
            settings,
            sleep,
            (angular, mass_frame, integration, attached),
        ),
    ) in world.query_mut::<(
        &mut Transform,
        &Rigidbody2D,
        &mut Velocity,
        Option<&Collider2D>,
        Option<&CircleCollider2D>,
        Option<&CapsuleCollider2D>,
        Option<&PolygonCollider2D>,
        Option<&EdgeCollider2D>,
        Option<&CompoundCollider2D>,
        (Option<&ConstantForce2D>, Option<&mut PendingForce2D>),
        Option<&TriggerZone2D>,
        Option<&crate::network::RemoteAuthority2D>,
        Option<&CollisionSettings2D>,
        Option<&mut BodySleep2D>,
        (Option<&AngularVelocity2D>, Option<&BodyMassFrame2D>, Option<&world::BodyIntegration2D>, Option<&simulation_layers::AttachedBodyParts>),
    )>() {
        let once = pending_force.map_or(Vec2::ZERO, |f| std::mem::take(&mut f.0));
        if body.body_type == BodyType2D::Static || remote.is_some() {
            continue;
        }
        let start = transform.position.truncate();
        let end = if body.body_type == BodyType2D::Dynamic {
            let gravity = world_gravity * body.gravity_scale;
            let force = once + force.map_or(Vec2::ZERO, |force| force.force);
            let half_height = box_collider
                .map_or(0.0, |shape| shape.half_extents.y)
                .max(circle.map_or(0.0, |shape| shape.radius))
                .max(capsule.map_or(0.0, |shape| {
                    shape.radius
                        + if shape.direction == crate::components::CapsuleDirection2D::Vertical {
                            shape.half_segment
                        } else {
                            0.0
                        }
                }));
            let field = fields
                .iter()
                .map(|field| {
                    field.acceleration(
                        transform.position,
                        velocity.0,
                        half_height,
                        settings.map_or(0, |settings| settings.layer),
                    )
                })
                .sum::<Vec2>();
            let obstacles = filtered_obstacles.get(&entity).unwrap_or(&obstacles);
            let rotation = settings.is_some_and(|settings| settings.follow_rotation);
            let all_primitives = shapes(box_collider, circle, capsule);
            let colliders = all_primitives.clone().filter(|_| !rotation);
            let contours: Vec<_> = ConvexShape::attached(*transform, start, polygon, edge)
                .chain(ConvexShape::compound(*transform, start, compound, false))
                .chain(attached.into_iter().flat_map(|parts|parts.at(*transform,start)))
                .chain(
                    all_primitives
                        .filter(|_| rotation)
                        .map(|shape| ConvexShape::rotated_primitive(*transform, start, shape)),
                )
                .collect();
            let free_from_forces = (force + field).length_squared() < 1e-6;
            let spinning = angular.is_some_and(|angular| angular.0.abs() > 0.005);
            let slow = match sleep.as_deref().and_then(|state| state.threshold) {
                None => velocity.0.length_squared() < 0.0001 && !spinning,
                Some(threshold) => {
                    let angular_speed = angular.map_or(0., |w| w.0.abs());
                    let extent = if angular_speed == 0. { 0. } else {
                        let center = mass_frame.map_or(Vec2::ZERO, |frame| frame.world_center(transform) - start);
                        let primitive_extent = colliders.clone()
                            .map(|shape| ConvexShape::primitive(Vec2::ZERO, shape).max_distance_from(center));
                        contours.iter().map(|part| part.max_distance_from(center))
                            .chain(primitive_extent).fold(0., f32::max)
                    };
                    velocity.0.length() + angular_speed * extent < threshold
                }
            };
            let calm = slow && free_from_forces && trigger.is_none();
            let support_travel = gravity.normalize_or_zero() * 0.005;
            let has_support = || {
                gravity == Vec2::ZERO
                    || (sweep_world(
                        start,
                        support_travel,
                        colliders.clone(),
                        &contours,
                        obstacles,
                    )
                    .0 - start)
                        .length_squared()
                        < 1e-6
            };
            let mut sleep = sleep;
            if let Some(state) = &mut sleep {
                if !options.sleeping_allowed { state.wake(); }
                else if (!state.auto_sleep_disabled && calm && has_support())
                    || (state.forced && free_from_forces && !spinning && velocity.0 == Vec2::ZERO)
                {
                    state.quiet = (state.quiet + dt).min(0.5);
                } else {
                    state.wake();
                }
                if state.is_sleeping() {
                    velocity.0 = Vec2::ZERO;
                    continue;
                }
            }
            if body.mass > 0. { velocity.0 += (gravity + (force + field) / body.mass) * dt; }
            if let Some(integration) = integration { velocity.0 *= integration.constraints.free_axes(); }
            velocity.0 = velocity.0.clamp_length_max(options.maximum_linear_speed);
            let travel = velocity.0 * dt;
            let (end, surfaces) = if trigger.is_some() || !continuous || integration.is_some() {
                (start + travel, [None; 2])
            } else {
                sweep_world(start, travel, colliders, &contours, obstacles)
            };
            for axis in 0..2 {
                if ((end[axis] - start[axis]) - travel[axis]).abs() > 0.0001 {
                    let settings = settings.copied().unwrap_or_default();
                    let velocity_before=velocity.0;
                    let material=surfaces[axis].and_then(|hit|hit.material);
                    let friction = material.map_or(settings.friction, |surface| {
                        surface
                            .friction_combine
                            .unwrap_or(MaterialCombine2D::Maximum)
                            .combine(
                                settings
                                    .friction_combine
                                    .unwrap_or(MaterialCombine2D::Maximum),
                                surface.friction,
                                settings.friction,
                            )
                    });
                    let restitution = material.map_or(settings.restitution, |surface| {
                        surface
                            .bounce_combine
                            .unwrap_or(MaterialCombine2D::Maximum)
                            .combine(
                                settings
                                    .bounce_combine
                                    .unwrap_or(MaterialCombine2D::Maximum),
                                surface.restitution,
                                settings.restitution,
                            )
                    });
                    velocity.0[axis] = if velocity.0[axis].abs() > options.bounce_threshold {
                        -velocity.0[axis] * restitution
                    } else {
                        0.0
                    };
                    velocity.0[1 - axis] *= (1.0 - friction * 10.0 * dt).max(0.0);
                    if let Some(hit)=surfaces[axis] {
                        surface_impulses.push((entity,hit.entity,body.mass*(velocity.0-velocity_before),velocity_before));
                    }
                }
            }
            end
        } else {
            if let Some(integration) = integration { velocity.0 *= integration.constraints.free_axes(); }
            velocity.0 = velocity.0.clamp_length_max(options.maximum_linear_speed);
            if let Some(state) = sleep {
                if options.sleeping_allowed && velocity.0 == Vec2::ZERO && angular.is_none_or(|w| w.0 == 0.) {
                    if !state.auto_sleep_disabled || state.forced {
                        state.quiet = (state.quiet + dt).min(0.5);
                    }
                } else {
                    state.wake();
                }
            }
            start + velocity.0 * dt
        };
        transform.position.x = end.x;
        transform.position.y = end.y;
    }
    contacts::solve_dynamic_contacts(world, &previous, continuous, dt, cache, touching, options);
    contacts::record_surface_impulses(world,&surface_impulses);
    contacts::integrate_angles(world, dt, continuous, false);
    motion_target::finish(world,moving,continuous,dt,&previous);
    crate::motion::enforce_joint_angles(world);
}

/// Axis-separated sweep against static AABBs.
pub fn move_and_slide(
    position: Vec2,
    collider: Collider2D,
    delta: Vec2,
    obstacles: &[(Vec2, Collider2D)],
) -> Vec2 {
    sweep_axes(
        position,
        delta,
        std::iter::once(collider.into()),
        obstacles
            .iter()
            .map(|&(center, shape)| (center, shape.into())),
        |_, _, travel| travel,
    )
}

/// Axis-separated sweep against boxes, circles, and capsules.
pub fn move_shape_and_slide(
    position: Vec2,
    collider: impl Into<CollisionShape2D>,
    delta: Vec2,
    obstacles: &[(Vec2, CollisionShape2D)],
) -> Vec2 {
    sweep_axes(
        position,
        delta,
        std::iter::once(collider.into()),
        obstacles.iter().copied(),
        |_, _, travel| travel,
    )
}

fn sweep_axes(
    mut position: Vec2,
    delta: Vec2,
    moving: impl Clone + Iterator<Item = CollisionShape2D>,
    obstacles: impl Clone + Iterator<Item = (Vec2, CollisionShape2D)>,
    path_limit: impl Fn(Vec2, usize, f32) -> f32,
) -> Vec2 {
    for axis in 0..2 {
        let mut travel = delta[axis];
        if travel == 0.0 {
            continue;
        }
        for collider in moving.clone() {
            for (center, obstacle) in obstacles.clone() {
                travel = limit_primitive(position, axis, travel, collider, center, obstacle);
            }
        }
        position[axis] += path_limit(position, axis, travel);
    }
    position
}

fn limit_primitive(
    position: Vec2,
    axis: usize,
    travel: f32,
    moving: CollisionShape2D,
    center: Vec2,
    obstacle: CollisionShape2D,
) -> f32 {
    let other = 1 - axis;
    let rel = center + obstacle.offset - (position + moving.offset);
    let extent = moving.half_extents + obstacle.half_extents;
    let radius = moving.radius + obstacle.radius;
    let perpendicular = rel[other].abs();
    if perpendicular >= extent[other] + radius {
        return travel;
    }
    // Slice the sum of the two shapes along this axis to get the exact contact distance.
    let excess = (perpendicular - extent[other]).max(0.0);
    let reach = extent[axis] + ((radius - excess) * (radius + excess)).max(0.0).sqrt();
    limit_travel(travel, rel[axis] - reach, rel[axis] + reach)
}

fn limit_travel(travel: f32, entry_from_low: f32, entry_from_high: f32) -> f32 {
    const CONTACT_EPSILON: f32 = 0.00001;
    if travel > 0.0 && entry_from_low >= -CONTACT_EPSILON {
        travel.min(entry_from_low.max(0.0))
    } else if travel < 0.0 && entry_from_high <= CONTACT_EPSILON {
        travel.max(entry_from_high.min(0.0))
    } else {
        travel
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn velocities_at_world_and_local_points_match_rotated_mass_frame() -> anyhow::Result<()> {
        let mut world = hecs::World::new();
        for scale in [glam::Vec3::ONE, glam::Vec3::new(-2., 3., 1.)] {
            let body = world.spawn((
                Transform { position: glam::Vec3::new(6., 7., 0.),
                    rotation: glam::Quat::from_rotation_z(std::f32::consts::FRAC_PI_2), scale },
                Rigidbody2D::default(),
                BodyMassFrame2D { local_center: Vec2::new(2., 1.), inertia_per_mass: 1. },
                AngularVelocity2D(std::f32::consts::FRAC_PI_2),
            ));
            assert!(relative_point_velocity(&world, body, Vec2::new(2., 1.))?.length() < 1e-5);
            world.insert_one(body, Velocity(Vec2::new(3., 5.)))?;
            for (p, v) in [([-7., 6.], [7.712389, -13.849560]),
                ([-7., 5.], [9.283184, -13.849560]), ([-6., 4.], [10.853980, -12.278760])] {
                assert!(point_velocity(&world, body, p.into())?.abs_diff_eq(v.into(), 1e-5));
            }
            for (p, v) in [([0., 0.], [6.141593, 6.570796]),
                ([1., 0.], [4.570796, 6.570796]), ([2., 1.], [3., 5.])] {
                assert!(relative_point_velocity(&world, body, p.into())?.abs_diff_eq(v.into(), 1e-5));
            }
        }
        Ok(())
    }
    #[test]
    fn accumulated_forces_are_consumed_once_and_impulses_are_immediate() -> anyhow::Result<()> {
        let mut world = hecs::World::new();
        let body = world.spawn((
            Transform::default(),
            Rigidbody2D {
                mass: 2.0,
                gravity_scale: 0.0,
                ..Default::default()
            },
            Velocity(Vec2::ZERO),
        ));
        add_force(&mut world, body, Vec2::X, ForceMode2D::Force)?;
        add_force(&mut world, body, Vec2::X * 3.0, ForceMode2D::Force)?;
        add_force(&mut world, body, Vec2::Y * 2.0, ForceMode2D::Impulse)?;
        step_bodies(&mut world, 0.0);
        assert_eq!(world.get::<&Velocity>(body)?.0, Vec2::Y);
        step_bodies(&mut world, 0.5);
        step_bodies(&mut world, 0.5);
        assert_eq!(world.get::<&Velocity>(body)?.0, Vec2::ONE);
        Ok(())
    }

    #[test]
    fn concave_polygon_preserves_access_to_the_notch_with_either_winding() {
        let mut contour = vec![
            Vec2::ZERO,
            Vec2::new(4.0, 0.0),
            Vec2::new(4.0, 1.0),
            Vec2::ONE,
            Vec2::new(1.0, 4.0),
            Vec2::new(0.0, 4.0),
        ];
        for _ in 0..2 {
            let mut world = hecs::World::new();
            let polygon = PolygonCollider2D {
                extra_paths: Vec::new(),
                no_paths: false,
                points: contour.clone(),
            };
            assert!(polygon.validate().is_ok());
            world.spawn((Transform::default(), polygon));
            let mover = world.spawn(());
            let obstacles = WorldObstacles2D::for_entity(&world, mover);
            let body = Collider2D {
                half_extents: Vec2::splat(0.2),
            };
            let across =
                move_shape_in_world(Vec2::new(5.0, 3.0), body, Vec2::NEG_X * 30.0, &obstacles);
            let down =
                move_shape_in_world(Vec2::new(3.0, 5.0), body, Vec2::NEG_Y * 30.0, &obstacles);
            assert!((across.x - 1.2).abs() < 0.0001);
            assert!((down.y - 1.2).abs() < 0.0001);
            contour.reverse();
        }
    }

    #[test]
    fn platform_box_stops_descent_and_passes_upward_and_sideways() {
        let mut world = hecs::World::new();
        let platform = world.spawn((
            Transform::default(),
            Collider2D {
                half_extents: Vec2::new(2.0, 0.25),
            },
            PlatformEffector2D::default(),
        ));
        let mover = world.spawn(());
        let body = Collider2D {
            half_extents: Vec2::splat(0.5),
        };
        let obstacles = WorldObstacles2D::for_entity(&world, mover);
        let above = move_shape_in_world(Vec2::new(0.0, -3.0), body, Vec2::Y * 6.0, &obstacles);
        let side = move_shape_in_world(Vec2::new(-4.0, 0.0), body, Vec2::X * 8.0, &obstacles);
        let below = move_shape_in_world(Vec2::new(0.0, -0.2), body, Vec2::NEG_Y, &obstacles);
        let landed = move_shape_in_world(above, body, Vec2::NEG_Y * 6.0, &obstacles);
        assert_eq!(above.y, 3.0);
        assert_eq!(side.x, 4.0);
        assert_eq!(below.y, -1.2);
        assert_eq!(landed.y, 0.75);

        world
            .get::<&mut PlatformEffector2D>(platform)
            .unwrap()
            .one_way = false;
        let solid = WorldObstacles2D::for_entity(&world, mover);
        let stopped = move_shape_in_world(Vec2::new(0.0, -3.0), body, Vec2::Y * 6.0, &solid);
        assert_eq!(stopped.y, -0.75);
    }

    #[test]
    fn dynamic_circle_jumps_through_platform_edge_then_lands() {
        let mut world = hecs::World::new();
        world.spawn((
            Transform::default(),
            EdgeCollider2D {
                radius: 0.,
                points: vec![Vec2::NEG_X * 2.0, Vec2::X * 2.0],
            },
            PlatformEffector2D::default(),
        ));
        let body = world.spawn((
            Transform::at(glam::vec3(0.0, -1.0, 0.0)),
            CircleCollider2D {
                radius: 0.35,
                offset: Vec2::ZERO,
            },
            Rigidbody2D::default(),
            Velocity(Vec2::Y * 8.0),
        ));
        for _ in 0..42 {
            step_bodies(&mut world, 1.0 / 60.0);
        }
        assert!(world.get::<&Transform>(body).unwrap().position.y > 2.0);
        for _ in 0..90 {
            step_bodies(&mut world, 1.0 / 60.0);
        }
        assert!((world.get::<&Transform>(body).unwrap().position.y - 0.35).abs() < 0.0001);
        assert_eq!(world.get::<&Velocity>(body).unwrap().0.y, 0.0);
    }

    #[test]
    fn polygon_contact_uses_sloped_side() {
        let mut world = hecs::World::new();
        world.spawn((
            Transform::default(),
            PolygonCollider2D {
                extra_paths: Vec::new(),
                no_paths: false,
                points: vec![Vec2::ZERO, Vec2::X * 4.0, Vec2::Y * 4.0],
            },
        ));
        let mover = world.spawn(());
        let obstacles = WorldObstacles2D::for_entity(&world, mover);
        let box_collider = Collider2D {
            half_extents: Vec2::splat(0.5),
        };
        let end = move_shape_in_world(
            Vec2::new(8.0, 3.0),
            box_collider,
            Vec2::NEG_X * 100.0,
            &obstacles,
        );
        assert!((end.x - 2.0).abs() < 0.0001);
    }

    #[test]
    fn edge_chain_blocks_both_ways_without_closing_the_path() {
        let mut world = hecs::World::new();
        world.spawn((
            Transform::default(),
            EdgeCollider2D {
                radius: 0.,
                points: vec![Vec2::ZERO, Vec2::new(4.0, 0.0), Vec2::new(4.0, 4.0)],
            },
        ));
        let mover = world.spawn(());
        let obstacles = WorldObstacles2D::for_entity(&world, mover);
        let circle = CircleCollider2D {
            radius: 0.5,
            offset: Vec2::ZERO,
        };
        let left = move_shape_in_world(Vec2::new(-3.0, 2.0), circle, Vec2::X * 10.0, &obstacles);
        let right =
            move_shape_in_world(Vec2::new(8.0, 2.0), circle, Vec2::NEG_X * 10.0, &obstacles);
        assert!((left.x - 3.5).abs() < 0.0001);
        assert!((right.x - 4.5).abs() < 0.0001);
    }

    #[test]
    fn edge_rotation_and_scale_affect_circle_endpoint_contact() {
        let mut world = hecs::World::new();
        world.spawn((
            Transform {
                position: glam::vec3(3.0, 0.0, 0.0),
                rotation: glam::Quat::from_rotation_z(std::f32::consts::FRAC_PI_2),
                scale: glam::vec3(2.0, 1.0, 1.0),
            },
            EdgeCollider2D {
                radius: 0.,
                points: vec![Vec2::NEG_X, Vec2::X],
            },
        ));
        let mover = world.spawn(());
        let obstacles = WorldObstacles2D::for_entity(&world, mover);
        let circle = CircleCollider2D {
            radius: 0.5,
            offset: Vec2::ZERO,
        };
        let end = move_shape_in_world(Vec2::new(0.0, 2.3), circle, Vec2::X * 10.0, &obstacles);
        assert!((end.x - 2.6).abs() < 0.0001);
    }

    #[test]
    fn authored_polygon_lands_on_edge_with_its_lowest_point() {
        let mut world = hecs::World::new();
        world.spawn((
            Transform::default(),
            EdgeCollider2D {
                radius: 0.,
                points: vec![Vec2::NEG_X * 3.0, Vec2::X * 3.0],
            },
        ));
        let body = world.spawn((
            Transform::at(glam::vec3(0.0, 3.0, 0.0)),
            PolygonCollider2D {
                extra_paths: Vec::new(),
                no_paths: false,
                points: vec![Vec2::new(-0.5, 0.5), Vec2::new(0.5, 0.5), Vec2::NEG_Y],
            },
            Rigidbody2D::default(),
            Velocity(Vec2::ZERO),
        ));
        for _ in 0..120 {
            step_bodies(&mut world, 1.0 / 60.0);
        }
        assert!((world.get::<&Transform>(body).unwrap().position.y - 1.0).abs() < 0.0001);
        assert_eq!(world.get::<&Velocity>(body).unwrap().0.y, 0.0);
    }

    #[test]
    fn collider_validation_accepts_subdivision_and_rejects_invalid_contours() {
        let mut polygon = PolygonCollider2D {
            extra_paths: Vec::new(),
            no_paths: false,
            points: vec![
                Vec2::ZERO,
                Vec2::X,
                Vec2::X * 2.0,
                Vec2::splat(2.0),
                Vec2::Y * 2.0,
            ],
        };
        assert!(polygon.validate().is_ok());
        polygon.points[1] = Vec2::splat(0.5);
        assert!(polygon.validate().is_ok());
        polygon.points = vec![Vec2::ZERO, Vec2::ONE, Vec2::X, Vec2::Y];
        assert!(polygon.validate().is_err());
        let edge = EdgeCollider2D { radius: 0., points: vec![Vec2::ZERO, Vec2::ZERO] };
        assert!(edge.validate().is_ok());
        assert_eq!(edge.segments(Vec2::ONE).count(), 0);
    }

    #[test]
    fn sweep_uses_circle_contour_at_box_corner() {
        let circle = CircleCollider2D {
            radius: 1.0,
            offset: Vec2::ZERO,
        };
        let wall = [(
            Vec2::new(5.0, 0.0),
            Collider2D {
                half_extents: Vec2::ONE,
            }
            .into(),
        )];
        let left = move_shape_and_slide(Vec2::new(0.0, 1.6), circle, Vec2::X * 100.0, &wall);
        let right = move_shape_and_slide(Vec2::new(10.0, 1.6), circle, Vec2::NEG_X * 100.0, &wall);
        assert!((left.x - 3.2).abs() < 0.0001);
        assert!((right.x - 6.8).abs() < 0.0001);

        let tangent = move_shape_and_slide(Vec2::new(0.0, 2.0), circle, Vec2::X * 100.0, &wall);
        assert_eq!(tangent.x, 100.0);
    }

    #[test]
    fn capsule_direction_changes_contact_distance() {
        let mut capsule = CapsuleCollider2D {
            radius: 0.5,
            half_segment: 1.0,
            direction: CapsuleDirection2D::Horizontal,
            offset: Vec2::ZERO,
        };
        let circle = CircleCollider2D {
            radius: 0.5,
            offset: Vec2::new(0.25, 0.0),
        };
        let obstacles = [(Vec2::new(5.0, 0.0), circle.into())];
        let horizontal = move_shape_and_slide(Vec2::ZERO, capsule, Vec2::X * 100.0, &obstacles);
        capsule.direction = CapsuleDirection2D::Vertical;
        let vertical = move_shape_and_slide(Vec2::ZERO, capsule, Vec2::X * 100.0, &obstacles);
        assert_eq!(horizontal.x, 3.25);
        assert_eq!(vertical.x, 4.25);
    }

    #[test]
    fn dynamic_capsule_falls_onto_static_circle_with_offsets() {
        let mut world = hecs::World::new();
        let static_circle = world.spawn((
            Transform::at(glam::vec3(0.0, -1.0, 0.0)),
            CircleCollider2D {
                radius: 0.4,
                offset: Vec2::ZERO,
            },
        ));
        let capsule = world.spawn((
            Transform::at(glam::vec3(0.0, 2.0, 0.0)),
            CapsuleCollider2D {
                radius: 0.5,
                half_segment: 0.5,
                direction: CapsuleDirection2D::Vertical,
                offset: Vec2::new(0.0, -0.2),
            },
            Rigidbody2D::default(),
            Velocity(Vec2::ZERO),
        ));
        for _ in 0..120 {
            step_bodies(&mut world, 1.0 / 60.0);
        }
        assert!((world.get::<&Transform>(capsule).unwrap().position.y - 0.6).abs() < 0.0001);
        assert_eq!(world.get::<&Velocity>(capsule).unwrap().0.y, 0.0);
        assert_eq!(movement_obstacles(&world, static_circle).len(), 1);
        assert!(static_obstacles(&world, static_circle).is_empty());
    }

    #[test]
    fn dynamic_body_uses_gravity_force_and_static_collision() {
        use crate::components::{ConstantForce2D, Rigidbody2D, Transform, Velocity};
        let mut world = hecs::World::new();
        world.spawn((
            Transform::at(glam::vec3(0., -0.5, 0.)),
            Collider2D {
                half_extents: Vec2::new(30., 0.5),
            },
        ));
        let body = world.spawn((
            Transform::at(glam::vec3(0., 3., 0.)),
            Rigidbody2D::default(),
            ConstantForce2D { force: Vec2::X },
            Velocity(Vec2::ZERO),
            Collider2D {
                half_extents: Vec2::splat(0.5),
            },
        ));
        for _ in 0..120 {
            step_bodies(&mut world, 1.0 / 60.0);
        }
        let position = world.get::<&Transform>(body).unwrap().position;
        assert!((position.y - 0.5).abs() < 0.0001);
        assert!(position.x > 1.9);
        assert_eq!(world.get::<&Velocity>(body).unwrap().0.y, 0.);
    }

    #[test]
    fn stops_at_thin_wall_even_at_high_speed_and_slides() {
        let body = Collider2D {
            half_extents: Vec2::splat(0.5),
        };
        let wall = [(
            Vec2::new(3.0, 0.0),
            Collider2D {
                half_extents: Vec2::new(0.1, 10.0),
            },
        )];
        let p = move_and_slide(Vec2::ZERO, body, Vec2::new(100.0, 1.0), &wall);
        assert!((p.x - 2.4).abs() < 0.0001);
        assert_eq!(p.y, 1.0);
        let p = move_and_slide(p, body, Vec2::new(-1.0, 0.0), &wall);
        assert!((p.x - 1.4).abs() < 0.0001);
    }
}

#[cfg(test)]
mod material_combine_tests {
    use super::*;
    #[test]
    fn priority_is_symmetric_and_legacy_materials_load() {
        for (i, &a) in MaterialCombine2D::ALL.iter().enumerate() {
            for (j, &b) in MaterialCombine2D::ALL.iter().enumerate() {
                let expected = [0.625, 0.5, 0.25, 0.25, 1.0][i.max(j)];
                assert_eq!(a.combine(b, 0.25, 1.0), expected);
                assert_eq!(b.combine(a, 1.0, 0.25), expected);
            }
        }
        let legacy: PhysicsMaterial2D = ron::from_str("(friction:0.2,restitution:0.5)").unwrap();
        assert_eq!(legacy.friction_combine, None);
        assert_eq!(legacy.bounce_combine, None);
    }
}

pub mod impact;

mod shape_array;
pub use shape_array::{ConvexHull2D, ShapeArray2D};

pub mod slide;
