mod defined_joints;
use crate::components::{BodyType2D, Rigidbody2D, Transform, Velocity};
use glam::{Quat, Vec2, Vec3};
use hecs::{Entity, World};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct TransformConstraint2D {
    pub target: String,
    pub weight: f32,
    pub offset: Vec2,
    pub angle: f32,
    pub scale: Vec2,
}

impl Default for TransformConstraint2D {
    fn default() -> Self {
        Self {
            target: String::new(),
            weight: 1.0,
            offset: Vec2::ZERO,
            angle: 0.0,
            scale: Vec2::ONE,
        }
    }
}

impl TransformConstraint2D {
    pub(crate) fn valid(&self) -> bool {
        (0.0..=1.0).contains(&self.weight)
            && self.offset.is_finite()
            && self.angle.is_finite()
            && self.scale.is_finite()
            && self.scale.min_element() > 0.0
    }
}

#[derive(Clone, Copy)]
pub(crate) enum ConstraintKind {
    Aim,
    LookAt,
    Parent,
    Position,
    Rotation,
    Scale,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Effector2D {
    pub size: Vec2,
    pub force: Vec2,
    pub strength: f32,
    pub damping: f32,
    pub layer_mask: u32,
}

impl Default for Effector2D {
    fn default() -> Self {
        Self {
            size: Vec2::splat(3.0),
            force: Vec2::new(0.0, 10.0),
            strength: 15.0,
            damping: 2.0,
            layer_mask: u32::MAX,
        }
    }
}

impl Effector2D {
    pub(crate) fn valid(self) -> bool {
        self.size.is_finite()
            && self.size.min_element() > 0.0
            && self.size.max_element() <= 10000.0
            && self.force.is_finite()
            && self.force.abs().max_element() <= 2000.0
            && (-2000.0..=2000.0).contains(&self.strength)
            && (0.0..=100.0).contains(&self.damping)
    }
}

#[derive(Clone, Copy)]
pub(crate) enum EffectorKind {
    Area,
    Point,
    Buoyancy,
    Surface,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Joint2D {
    pub target: String,
    /// Attachment point relative to the body carrying this joint.
    pub local_anchor: Vec2,
    pub anchor: Vec2,
    pub axis: Vec2,
    pub distance: f32,
    pub stiffness: f32,
    pub damping: f32,
    pub motor_speed: f32,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_motor_torque: Option<f32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub angle_limits: Option<[f32; 2]>,
    /// Maximum linear reaction force before this runtime joint is released.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub break_force: Option<f32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub break_torque: Option<f32>,
}

impl Default for Joint2D {
    fn default() -> Self {
        Self {
            target: String::new(),
            local_anchor: Vec2::ZERO,
            anchor: Vec2::ZERO,
            axis: Vec2::X,
            distance: 1.5,
            stiffness: 24.0,
            damping: 5.0,
            motor_speed: 0.0,
            max_motor_torque: None,
            angle_limits: None,
            break_force: None,
            break_torque: None,
        }
    }
}

impl Joint2D {
    /// Unity expresses the motor speed of the connected body in degrees/sec.
    /// RustyFur's motor_speed is the owner's speed in radians/sec.
    pub fn set_connected_motor_speed_degrees(&mut self, degrees_per_second: f32) {
        self.motor_speed = -degrees_per_second.to_radians();
    }

    pub(crate) fn valid(&self) -> bool {
        self.anchor.is_finite() && self.local_anchor.is_finite()
            && self.axis.is_finite()
            && self.axis.length_squared() > 1e-6
            && (0.0..=10000.0).contains(&self.distance)
            && (0.0..=2000.0).contains(&self.stiffness)
            && (0.0..=100.0).contains(&self.damping)
            && (-1000.0..=1000.0).contains(&self.motor_speed)
            && self
                .max_motor_torque
                .is_none_or(|t| t.is_finite() && t >= 0.)
            && self
                .break_force
                .is_none_or(|force| force.is_finite() && force >= 0.0)
            && self.break_torque.is_none_or(|t| t.is_finite() && t >= 0.)
            && self.angle_limits.is_none_or(|[min, max]| {
                (-180.0..=180.0).contains(&min) && (min..=180.0).contains(&max)
            })
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum JointKind {
    Ignore,
    Distance,
    Fixed,
    Friction,
    Hinge,
    Relative,
    Slider,
    Spring,
    Target,
    Wheel,
}

#[derive(Clone)]
pub(crate) enum MotionRule {
    Constraint(ConstraintKind, TransformConstraint2D),
    Effector(EffectorKind, Effector2D),
    Joint(JointKind, Joint2D),
    ManagedJoint(u64, JointKind, Joint2D, Option<Box<crate::physics::world::joints::PhysicsJointDefinition2D>>),
}

impl MotionRule {
    fn joint(&self) -> Option<(JointKind, &Joint2D)> {
        match self {
            Self::Joint(kind, c) | Self::ManagedJoint(_, kind, c, _) => Some((*kind, c)),
            _ => None,
        }
    }
}
pub(crate) struct MotionRules(pub Vec<MotionRule>);

fn names(world: &World) -> HashMap<String, Option<(Entity, Transform)>> {
    let mut map = HashMap::new();
    for (entity, (name, transform, inactive)) in world
        .query::<(&String, &Transform, Option<&InactiveSceneObject>)>()
        .iter()
    {
        if inactive.is_none() {
            map.entry(name.clone())
                .and_modify(|value| *value = None)
                .or_insert(Some((entity, *transform)));
        }
    }
    map
}

pub(crate) struct InactiveSceneObject;

pub fn update_transform_constraints(world: &mut World) {
    if !world.query::<&MotionRules>().iter().any(|(_, rules)| {
        rules
            .0
            .iter()
            .any(|rule| matches!(rule, MotionRule::Constraint(..)))
    }) {
        return;
    }
    let indices = names(world);
    for (entity, (transform, rules)) in world.query_mut::<(&mut Transform, &MotionRules)>() {
        for rule in &rules.0 {
            let MotionRule::Constraint(kind, config) = rule else {
                continue;
            };
            let Some((_, source)) = indices
                .get(&config.target)
                .copied()
                .flatten()
                .filter(|(target, _)| *target != entity)
            else {
                continue;
            };
            let weight = config.weight;
            let offset = config.offset.extend(0.0);
            let angle = Quat::from_rotation_z(config.angle.to_radians());
            match kind {
                ConstraintKind::Position => {
                    transform.position = transform.position.lerp(source.position + offset, weight);
                }
                ConstraintKind::Rotation => {
                    transform.rotation = transform.rotation.slerp(source.rotation * angle, weight);
                }
                ConstraintKind::Scale => {
                    transform.scale = transform
                        .scale
                        .lerp(source.scale * config.scale.extend(1.0), weight);
                }
                ConstraintKind::Parent => {
                    transform.position = transform
                        .position
                        .lerp(source.position + source.rotation * offset, weight);
                    transform.rotation = transform.rotation.slerp(source.rotation * angle, weight);
                }
                ConstraintKind::Aim | ConstraintKind::LookAt => {
                    let delta = (source.position - transform.position).truncate();
                    if delta.length_squared() > 1e-8 {
                        let axis = if matches!(kind, ConstraintKind::LookAt) {
                            std::f32::consts::FRAC_PI_2
                        } else {
                            0.0
                        };
                        let facing = Quat::from_rotation_z(delta.y.atan2(delta.x) - axis);
                        transform.rotation = transform.rotation.slerp(facing * angle, weight);
                    }
                }
            }
        }
    }
}

pub(crate) struct ForceField {
    kind: EffectorKind,
    config: Effector2D,
    inverse: glam::Mat4,
    origin: Vec2,
    rotation: Quat,
}

pub(crate) fn force_fields(world: &World) -> Vec<ForceField> {
    world
        .query::<(&Transform, &MotionRules)>()
        .iter()
        .flat_map(|(_, (transform, rules))| {
            let inverse = transform.matrix().inverse();
            rules.0.iter().filter_map(move |rule| {
                let MotionRule::Effector(kind, config) = *rule else {
                    return None;
                };
                Some(ForceField {
                    kind,
                    config,
                    inverse,
                    origin: transform.position.truncate(),
                    rotation: transform.rotation,
                })
            })
        })
        .collect()
}

impl ForceField {
    pub(crate) fn acceleration(
        &self,
        position: Vec3,
        velocity: Vec2,
        half_height: f32,
        layer: u8,
    ) -> Vec2 {
        if self.config.layer_mask & (1 << layer.min(31)) == 0 {
            return Vec2::ZERO;
        }
        let probe = if matches!(self.kind, EffectorKind::Surface) {
            position - Vec3::Y * half_height
        } else {
            position
        };
        let relative = self.inverse.transform_point3(probe).truncate() / (self.config.size * 0.5);
        if !relative.is_finite() || relative.abs().max_element() > 1.0 {
            return Vec2::ZERO;
        }
        match self.kind {
            EffectorKind::Area => (self.rotation * self.config.force.extend(0.0)).truncate(),
            EffectorKind::Point => {
                let delta = position.truncate() - self.origin;
                delta.normalize_or_zero()
                    * self.config.strength
                    * (1.0 - relative.length().min(1.0))
            }
            EffectorKind::Buoyancy => {
                let submersion = (1.0 - relative.y).clamp(0.0, 2.0) * 0.5;
                (Vec2::Y * self.config.strength - velocity * self.config.damping) * submersion
            }
            EffectorKind::Surface => {
                let axis = (self.rotation * Vec3::X).truncate().normalize_or_zero();
                axis * (self.config.strength - velocity.dot(axis)) * self.config.damping
            }
        }
    }
}

/// Enforce angular joint coordinates after integration and retain the velocity impulse.
pub(crate) fn enforce_joint_angles(world: &mut World) {
    use crate::{
        network::RemoteAuthority2D,
        physics::{AngularVelocity2D, CollisionSettings2D},
    };
    let mut constraints = Vec::new();
    for (owner, rules) in world
        .query::<&MotionRules>()
        .without::<&InactiveSceneObject>()
        .without::<&RemoteAuthority2D>()
        .iter()
    {
        for (index, rule) in rules.0.iter().enumerate() {
            let Some((kind, config)) = rule.joint() else {
                continue;
            };
            if matches!(rule, MotionRule::ManagedJoint(_, _, _, Some(_))) {
                // Typed joints enforce the limit in anchor space.
                continue;
            }
            let limits = match kind {
                JointKind::Hinge => config.angle_limits,
                JointKind::Fixed => Some([0., 0.]),
                _ => None,
            };
            if let Some(limits) = limits {
                constraints.push((owner, index, config.target.clone(), limits));
            }
        }
    }
    if constraints.is_empty() {
        return;
    }
    constraints.sort_by_key(|(owner, index, _, _)| (*owner, *index));
    let targets = names(world);
    for (owner, index, target_name, [min, max]) in constraints {
        let target = if target_name.is_empty() {
            None
        } else {
            let Some(Some((e, _))) = targets.get(&target_name) else {
                continue;
            };
            if *e == owner {
                continue;
            }
            Some(*e)
        };
        let rotation = |e| world.get::<&Transform>(e).ok().map(|t| t.rotation);
        let Some(pose) = rotation(owner) else {
            continue;
        };
        let reference = target.and_then(rotation).unwrap_or(Quat::IDENTITY);
        let relative = reference.inverse() * pose * Vec3::X;
        let angle = relative.y.atan2(relative.x);
        let (lo, hi) = (min.to_radians(), max.to_radians());
        let error = angle - angle.clamp(lo, hi);
        let inverse_inertia = |e| {
            if world
                .get::<&Rigidbody2D>(e)
                .is_ok_and(|b| b.body_type == BodyType2D::Dynamic)
                && world.get::<&RemoteAuthority2D>(e).is_err()
                && !world
                    .get::<&CollisionSettings2D>(e)
                    .is_ok_and(|s| s.lock_rotation)
            {
                crate::physics::moment_of_inertia(world, e).map_or(0., f32::recip)
            } else {
                0.
            }
        };
        let a = inverse_inertia(owner);
        let b = target.map_or(0., inverse_inertia);
        if a + b <= 0. {
            continue;
        }
        let omega = |e| world.get::<&AngularVelocity2D>(e).map_or(0., |v| v.0);
        let speed = omega(owner) - target.map_or(0., omega);
        let outward = (angle >= hi && speed > 0.) || (angle <= lo && speed < 0.);
        let impulse = if outward { -speed / (a + b) } else { 0. };
        for (entity, weight) in [(Some(owner), a), (target, -b)] {
            let Some(e) = entity.filter(|_| weight != 0.) else {
                continue;
            };
            if error != 0. {
                if let Ok(mut t) = world.get::<&mut Transform>(e) {
                    t.rotation =
                        (Quat::from_rotation_z(-error * weight / (a + b)) * t.rotation).normalize();
                }
            }
            if impulse != 0. {
                let current = world.get::<&AngularVelocity2D>(e).map_or(0., |v| v.0);
                world
                    .insert_one(e, AngularVelocity2D(current + impulse * weight))
                    .expect("joint body exists");
                if let Ok(mut sleep) = world.get::<&mut crate::physics::BodySleep2D>(e) {
                    sleep.wake();
                }
            }
        }
        if let Ok(mut readings) = world.get::<&mut JointReactions2D>(owner) {
            let mut original_index = index;
            for broken in readings.0.iter().filter(|r| r.broke) {
                if broken.rule_index <= original_index {
                    original_index += 1;
                }
            }
            if let Some(sample) = readings
                .0
                .iter_mut()
                .find(|r| r.rule_index == original_index && !r.broke)
            {
                sample.angular_impulse += impulse;
            }
        }
    }
}

/// Result of one constraint solve. Indices refer to the rule list at the start of that step.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct JointReaction2D {
    pub rule_index: usize,
    pub managed_slot: Option<u64>,
    pub kind: JointKind,
    pub linear_impulse: Vec2,
    pub motor_impulse: f32,
    pub angular_impulse: f32,
    pub angular_motor_impulse: f32,
    pub broke: bool,
}
impl JointReaction2D {
    pub fn force(self, time_step: f32) -> Option<Vec2> {
        (time_step.is_finite() && time_step > 0.).then(|| self.linear_impulse / time_step)
    }
    pub fn motor_force(self, time_step: f32) -> Option<f32> {
        (time_step.is_finite() && time_step > 0.).then(|| self.motor_impulse / time_step)
    }
    /// Reaction on the connected body, opposite to the impulse on the owner.
    pub fn get_reaction_torque(self, time_step: f32) -> Option<f32> {
        if !time_step.is_finite() || time_step <= 0. {
            return Some(0.);
        }
        self.torque(time_step).map(|t| -t)
    }
    pub fn torque(self, time_step: f32) -> Option<f32> {
        (time_step.is_finite() && time_step > 0.).then(|| self.angular_impulse / time_step)
    }
    pub fn motor_torque(self, time_step: f32) -> Option<f32> {
        (time_step.is_finite() && time_step > 0.).then(|| self.angular_motor_impulse / time_step)
    }
}
#[derive(Default)]
pub struct JointReactions2D(pub Vec<JointReaction2D>);

pub(crate) fn apply_joint_velocities(world: &mut World, dt: f32) {
    if !dt.is_finite() || dt <= 0.0 {
        return;
    }
    for (_, samples) in world.query_mut::<&mut JointReactions2D>() {
        samples.0.clear();
    }
    if !world
        .query::<&MotionRules>()
        .iter()
        .any(|(_, rules)| rules.0.iter().any(|rule| rule.joint().is_some()))
    {
        return;
    }
    let indices = names(world);
    let mut impulses: HashMap<Entity, Vec2> = HashMap::new();
    let mut broken = Vec::new();
    let mut samples: HashMap<Entity, Vec<JointReaction2D>> = HashMap::new();
    let mut rotations = Vec::new();
    let mut angular_changes: HashMap<Entity, f32> = HashMap::new();
    for (entity, (transform, body, velocity, rules)) in world
        .query::<(&Transform, &Rigidbody2D, &Velocity, &MotionRules)>()
        .without::<&InactiveSceneObject>()
        .without::<&crate::network::RemoteAuthority2D>()
        .iter()
    {
        for (index, rule) in rules.0.iter().enumerate() {
            if let MotionRule::ManagedJoint(slot, _, _, Some(def)) = rule {
                if let Some(sample) = defined_joints::solve(world, **def, dt, index, *slot, &mut impulses, &mut angular_changes) {
                    samples.entry(entity).or_default().push(sample);
                }
                continue;
            }
            if body.body_type != BodyType2D::Dynamic { continue; }
            let Some((kind, config)) = rule.joint() else {
                continue;
            };
            let connected = indices
                .get(&config.target)
                .copied()
                .flatten()
                .filter(|(target, _)| *target != entity);
            if !config.target.is_empty() && connected.is_none() {
                continue;
            }
            let (target, anchor, other_velocity, other_inverse_mass) = connected.map_or(
                (None, config.anchor, Vec2::ZERO, 0.0),
                |(target, transform)| {
                    let position = transform
                        .matrix()
                        .transform_point3(config.anchor.extend(0.0))
                        .truncate();
                    let velocity = world
                        .get::<&Velocity>(target)
                        .map_or(Vec2::ZERO, |velocity| velocity.0);
                    let inverse_mass = world
                        .get::<&Rigidbody2D>(target)
                        .ok()
                        .filter(|body| body.body_type == BodyType2D::Dynamic)
                        .map_or(0.0, |body| body.inverse_mass());
                    (Some(target), position, velocity, inverse_mass)
                },
            );
            let attachment = transform.matrix().transform_point3(config.local_anchor.extend(0.)).truncate();
            let arm = attachment - crate::physics::world_center_of_mass(world, entity).unwrap_or(attachment);
            let other_arm = target.and_then(|e| crate::physics::world_center_of_mass(world, e).ok())
                .map_or(Vec2::ZERO, |center| anchor - center);
            let omega = |e| world.get::<&crate::physics::AngularVelocity2D>(e).map_or(0.,|w|w.0);
            let delta = attachment - anchor;
            let relative = velocity.0 + arm.perp()*omega(entity) - other_velocity
                - other_arm.perp()*target.map_or(0.,omega);
            let axis = config.axis.normalize_or_zero();
            let stiffness = config.stiffness;
            let damping = config.damping;
            let mut angular_target = None;
            let mut motor_j = 0.;
            let mut inverse_inertia = [0.; 2];
            let motor = (kind == JointKind::Hinge || (kind == JointKind::Wheel && target.is_some()))
                && (config.motor_speed != 0. || config.max_motor_torque.is_some());
            let offset = arm != Vec2::ZERO || other_arm != Vec2::ZERO;
            let angular_lock = matches!(kind, JointKind::Fixed | JointKind::Slider);
            let resist_spin = matches!(kind, JointKind::Friction | JointKind::Relative)
                && config.max_motor_torque.is_some();
            if motor || offset || angular_lock || resist_spin {
                let inv = |e| {
                    if world
                        .get::<&crate::physics::CollisionSettings2D>(e)
                        .ok().is_none_or(|s| !s.lock_rotation)
                        && world
                            .get::<&Rigidbody2D>(e)
                            .is_ok_and(|b| b.body_type == BodyType2D::Dynamic)
                        && world.get::<&crate::network::RemoteAuthority2D>(e).is_err()
                    {
                        crate::physics::moment_of_inertia(world, e).map_or(0., f32::recip)
                    } else {
                        0.
                    }
                };
                inverse_inertia = [inv(entity), target.map_or(0., inv)];
                let total = inverse_inertia.iter().sum::<f32>();
                if motor && total > 0. {
                    let omega = |e| {
                        world
                            .get::<&crate::physics::AngularVelocity2D>(e)
                            .map_or(0., |v| v.0)
                    };
                    let desired =
                        (config.motor_speed - omega(entity) + target.map_or(0., omega)) / total;
                    let limit = config.max_motor_torque.map_or(f32::INFINITY, |t| t * dt);
                    motor_j = desired.clamp(-limit, limit);
                }
            }
            let acceleration = match kind {
                JointKind::Ignore => continue,
                JointKind::Distance | JointKind::Spring => {
                    let outward = delta.try_normalize().unwrap_or(axis);
                    let radial_error = delta.length() - config.distance;
                    let stiffness = if matches!(kind, JointKind::Distance) {
                        stiffness * 3.0
                    } else {
                        stiffness
                    };
                    -outward * (radial_error * stiffness + relative.dot(outward) * damping)
                }
                JointKind::Fixed => {
                    if other_inverse_mass == 0. {
                        angular_target = Some(connected.map_or(Quat::IDENTITY, |(_,target)|target.rotation));
                    }
                    -delta * stiffness * 3.0 - relative * damping
                }
                JointKind::Hinge => {
                    if config.motor_speed != 0.0
                        && world
                            .get::<&crate::physics::CollisionSettings2D>(entity)
                            .is_err()
                    {
                        let rotation = Quat::from_rotation_z(config.motor_speed * dt);
                        angular_target = Some((rotation * transform.rotation).normalize());
                    }
                    -delta * stiffness * 3.0 - relative * damping
                }
                JointKind::Target => -delta * stiffness - relative * damping,
                JointKind::Relative => {
                    -(delta - axis * config.distance) * stiffness - relative * damping
                }
                JointKind::Friction => -relative * damping,
                JointKind::Slider => {
                    let along = delta.dot(axis);
                    let outside = along - along.clamp(-config.distance, config.distance);
                    let lateral = delta - axis * along;
                    let lateral_velocity = relative - axis * relative.dot(axis);
                    -lateral * stiffness * 3.0 - lateral_velocity * damping
                        + axis
                            * (-outside * stiffness
                                + (config.motor_speed - relative.dot(axis)) * damping)
                }
                JointKind::Wheel => {
                    let along = delta.dot(axis);
                    let sideways_axis = Vec2::new(-axis.y, axis.x);
                    axis * ((config.distance - along) * stiffness - relative.dot(axis) * damping)
                        + sideways_axis
                            * (-delta.dot(sideways_axis) * stiffness * 3.0
                                + (config.motor_speed - relative.dot(sideways_axis)) * damping)
                }
            };
            let change = (acceleration * dt).clamp_length_max(40.0);
            let inverse_mass = body.inverse_mass();
            let total = inverse_mass + other_inverse_mass;
            if total == 0. { continue; }
            let mut linear = change / total;
            let mut twist = motor_j;
            if offset || angular_lock || resist_spin {
                let [ia,ib]=inverse_inertia;
                let (ra,rb)=(arm.perp(),other_arm.perp());
                let outer = |r:Vec2| glam::Mat2::from_cols(r*r.x,r*r.y);
                let mut effective = glam::Mat2::IDENTITY*total + outer(ra)*ia + outer(rb)*ib;
                let coupling = ra*ia + rb*ib;
                let mut desired = change - coupling*motor_j;
                let fixed = angular_lock && ia+ib > 0.;
                let relative_spin = omega(entity)-target.map_or(0.,omega);
                if fixed {
                    effective = glam::Mat2::IDENTITY*total + outer(ra-rb)*(ia/(ia+ib)*ib);
                    desired += coupling*(relative_spin/(ia+ib));
                }
                if matches!(kind,JointKind::Distance | JointKind::Spring) {
                    let direction=delta.try_normalize().unwrap_or(axis);
                    linear=direction*(desired.dot(direction)/direction.dot(effective*direction));
                } else {
                    linear=effective.inverse()*desired;
                }
                if fixed {twist=(-relative_spin-coupling.dot(linear))/(ia+ib);}
                if resist_spin && ia+ib > 0. {
                    let cap = config.max_motor_torque.unwrap() * dt;
                    twist = (-relative_spin / (ia+ib)).clamp(-cap,cap);
                    linear = effective.inverse() * (change - coupling*twist);
                }
            }
            let broke = config
                .break_force
                .is_some_and(|limit| linear.length() / dt > limit)
                || config.break_torque.is_some_and(|limit| twist.abs() / dt > limit);
            let motor_impulse = if kind == JointKind::Slider {
                let scale = if acceleration.length() * dt > 40. {
                    40. / (acceleration.length() * dt)
                } else {
                    1.
                };
                (config.motor_speed - relative.dot(axis)) * damping * dt * scale / total
            } else {
                0.
            };
            samples.entry(entity).or_default().push(JointReaction2D {
                rule_index: index,
                managed_slot: match rule {
                    MotionRule::ManagedJoint(slot, _, _, _) => Some(*slot),
                    _ => None,
                },
                kind,
                linear_impulse: linear,
                motor_impulse,
                angular_impulse: twist,
                angular_motor_impulse: motor_j,
                broke,
            });
            if broke {
                broken.push((entity, index));
                continue;
            }
            if let Some(rotation) = angular_target {
                rotations.push((entity, rotation));
            }
            let dw = (twist + arm.perp_dot(linear))*inverse_inertia[0];
            if dw != 0. { *angular_changes.entry(entity).or_default() += dw; }
            let dw_other = (twist + other_arm.perp_dot(linear))*inverse_inertia[1];
            if let Some(other) = target.filter(|_| dw_other != 0.) {
                *angular_changes.entry(other).or_default() -= dw_other;
            }
            *impulses.entry(entity).or_default() += linear * inverse_mass;
            if let Some(target) = target.filter(|_| other_inverse_mass > 0.0) {
                *impulses.entry(target).or_default() -= linear * other_inverse_mass;
            }
        }
    }
    let mut breaks = Vec::new();
    for (entity, samples) in samples {
        breaks.extend(samples.iter().filter(|s| s.broke).map(|s| (entity, *s)));
        world
            .insert_one(entity, JointReactions2D(samples))
            .expect("solved body exists");
    }
    // Remove from the back so indices of sibling rules remain valid.
    for (entity, index) in broken.into_iter().rev() {
        if let Ok(mut rules) = world.get::<&mut MotionRules>(entity) {
            rules.0.remove(index);
        }
    }
    for (entity, change) in impulses {
        if let Ok(mut velocity) = world.get::<&mut Velocity>(entity) {
            velocity.0 += change;
        }
    }
    for (entity, rotation) in rotations {
        if let Ok(mut transform) = world.get::<&mut Transform>(entity) {
            transform.rotation = rotation;
        }
    }
    for (entity, change) in angular_changes {
        let current = world
            .get::<&crate::physics::AngularVelocity2D>(entity)
            .map_or(0., |v| v.0);
        world
            .insert_one(entity, crate::physics::AngularVelocity2D(current + change))
            .expect("solved body exists");
        if let Ok(mut sleep) = world.get::<&mut crate::physics::BodySleep2D>(entity) {
            sleep.wake();
        }
    }
    breaks.sort_by_key(|(entity, sample)| (*entity, sample.rule_index));
    for (entity, sample) in breaks {
        crate::physics::callbacks::notify(
            world,
            entity,
            crate::physics::callbacks::PhysicsMessage2D::JointBreak(sample),
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn classic_joint_torque_matches_native_constraints() -> anyhow::Result<()> {
        use crate::physics::{AngularVelocity2D, CollisionSettings2D};
        use JointKind::*;
        for row in include_str!("physics/testdata/unity_joint_torque.txt").lines() {
            let v: Vec<f32> = row.split_whitespace().map(|n| n.parse().unwrap()).collect();
            let dt = v[1];
            let connected = (v[0] == 87. || v[0] == 90.) && v[3] != 8.;
            let offset = v[0] == 90. && v[3] != 4.;
            let kind = [Fixed, Hinge, Wheel, Friction, Relative, Slider, Distance, Spring, Target, Hinge][v[3] as usize];
            let mut config = Joint2D { distance: 0., ..Default::default() };
            if connected { config.target = "Other".to_owned(); }
            if offset {
                config.local_anchor = Vec2::X;
                config.anchor = -Vec2::X;
            }
            if matches!(v[3] as usize, 1..=4) { config.max_motor_torque = Some(3.); }
            if matches!(v[3] as usize, 1 | 2) { config.set_connected_motor_speed_degrees(60.); }
            if v[3] == 9. { config.angle_limits = Some([0.,0.]); }
            let mut world = World::new();
            let settings = || CollisionSettings2D { lock_rotation: false, ..Default::default() };
            if connected {
                let pose = if offset { Transform::at(Vec3::X*2.) } else { Transform::default() };
                world.spawn(("Other".to_owned(), pose, Rigidbody2D::default(),
                    Velocity(Vec2::ZERO), AngularVelocity2D(0.), settings()));
            }
            // The first native series includes default angular drag before solving.
            let integration = crate::physics::world::BodyIntegration2D {
                angular_damping: if v[0] == 86. { 0.05 } else { 0. },
                ..Default::default()
            };
            let owner = world.spawn((Transform::default(), Rigidbody2D { mass: 2., ..Default::default() },
                Velocity(Vec2::ZERO), AngularVelocity2D(v[2].to_radians()), settings(), integration,
                MotionRules(vec![MotionRule::Joint(kind, config)])));
            crate::physics::step_bodies_with_gravity(&mut world, dt, Vec2::ZERO);
            let reaction = world.get::<&JointReactions2D>(owner)?.0[0];
            for invalid in [f32::INFINITY, f32::NEG_INFINITY, f32::NAN] {
                assert_eq!(reaction.get_reaction_torque(invalid), Some(0.));
            }
            for (step,expected) in [dt,2.*dt,0.,-dt].into_iter().zip(&v[6..]) {
                let actual = reaction.get_reaction_torque(step).unwrap();
                assert!((actual-expected).abs()<0.0001, "{row}, step {step}, got {actual}");
            }
        }
        Ok(())
    }

    #[test]
    fn centered_weld_resists_spin_until_its_break_torque_is_exceeded() -> anyhow::Result<()> {
        use crate::physics::{AngularVelocity2D, CollisionSettings2D};
        for (limit, breaks) in [(12., false), (8., true)] {
            let mut world = World::new();
            let entity = world.spawn((
                Transform::default(), Rigidbody2D::default(), Velocity(Vec2::ZERO),
                crate::components::Collider2D { half_extents: Vec2::splat(0.5) },
                CollisionSettings2D { lock_rotation: false, ..Default::default() },
                AngularVelocity2D(1.2),
                MotionRules(vec![MotionRule::Joint(JointKind::Fixed, Joint2D {
                    break_torque: Some(limit), ..Default::default()
                })]),
            ));
            apply_joint_velocities(&mut world, 0.02);
            let reaction = world.get::<&JointReactions2D>(entity)?.0[0];
            assert!((reaction.torque(0.02).unwrap() + 10.).abs() < 1e-4);
            assert_eq!(reaction.broke, breaks);
            assert_eq!(world.get::<&MotionRules>(entity)?.0.is_empty(), breaks);
            let expected = if breaks { 1.2 } else { 0. };
            assert!((world.get::<&AngularVelocity2D>(entity)?.0 - expected).abs() < 1e-5);
        }
        Ok(())
    }
    #[test]
    fn off_center_hinge_converts_linear_velocity_to_spin_but_weld_cancels_it() -> anyhow::Result<()> {
        use crate::physics::{AngularVelocity2D,CollisionSettings2D};
        for kind in [JointKind::Hinge,JointKind::Fixed] {
            let mut world=World::new();
            let entity=world.spawn((Transform::default(),Rigidbody2D::default(),Velocity(Vec2::Y),
                crate::components::Collider2D{half_extents:Vec2::splat(0.5)},
                CollisionSettings2D {lock_rotation:false,..Default::default()}, AngularVelocity2D(0.),
                MotionRules(vec![MotionRule::Joint(kind,Joint2D{local_anchor:Vec2::X,anchor:Vec2::X,
                    stiffness:0.,damping:50.,..Default::default()})])));
            apply_joint_velocities(&mut world,0.02);
            let r=world.get::<&JointReactions2D>(entity)?.0[0];
            let spin=world.get::<&AngularVelocity2D>(entity)?.0;
            if kind==JointKind::Hinge {
                assert!((r.linear_impulse.y+1./7.).abs()<1e-5 && (spin+6./7.).abs()<1e-5);
                assert_eq!(r.angular_impulse,0.);
            } else {
                assert!((r.linear_impulse.y+1.).abs()<1e-5 && spin.abs()<1e-5);
                assert!((r.angular_impulse-1.).abs()<1e-5);
            }
        }
        Ok(())
    }

    #[test]
    fn hinge_limits_are_relative_to_the_connected_body() -> anyhow::Result<()> {
        use crate::physics::AngularVelocity2D;
        let mut world = World::new();
        let target_rotation = Quat::from_rotation_z(30_f32.to_radians());
        world.spawn((
            String::from("Anchor"),
            Transform {
                rotation: target_rotation,
                ..Default::default()
            },
        ));
        let entity = world.spawn((
            Transform {
                rotation: Quat::from_rotation_z(100_f32.to_radians()),
                ..Default::default()
            },
            Rigidbody2D {
                body_type: BodyType2D::Dynamic,
                ..Default::default()
            },
            AngularVelocity2D(12.0),
            MotionRules(vec![MotionRule::Joint(
                JointKind::Hinge,
                Joint2D {
                    target: "Anchor".into(),
                    angle_limits: Some([-10.0, 45.0]),
                    ..Default::default()
                },
            )]),
        ));
        enforce_joint_angles(&mut world);
        let transform = world.get::<&Transform>(entity)?;
        let axis = transform.rotation * Vec3::X;
        assert!((axis.y.atan2(axis.x).to_degrees() - 75.0).abs() < 0.001);
        assert_eq!(world.get::<&AngularVelocity2D>(entity)?.0, 0.0);
        Ok(())
    }

    #[test]
    fn fixed_joint_shares_angular_momentum_and_reports_constraint_torque() -> anyhow::Result<()> {
        use crate::physics::AngularVelocity2D;
        let mut world = World::new();
        let body = Rigidbody2D {
            body_type: BodyType2D::Dynamic,
            mass: 2.,
            ..Default::default()
        };
        let other = world.spawn((
            "Other".to_owned(),
            Transform::default(),
            body,
            Velocity(Vec2::ZERO),
            AngularVelocity2D(0.),
        ));
        let owner = world.spawn((
            Transform {
                rotation: Quat::from_rotation_z(1.),
                ..Default::default()
            },
            body,
            Velocity(Vec2::ZERO),
            AngularVelocity2D(4.),
            MotionRules(vec![MotionRule::Joint(
                JointKind::Fixed,
                Joint2D {
                    target: "Other".to_owned(),
                    ..Default::default()
                },
            )]),
        ));
        apply_joint_velocities(&mut world, 0.25);
        enforce_joint_angles(&mut world);
        for e in [owner, other] {
            assert_eq!(world.get::<&AngularVelocity2D>(e)?.0, 2.);
            assert!(
                world
                    .get::<&Transform>(e)?
                    .rotation
                    .angle_between(Quat::from_rotation_z(0.5))
                    < 0.001
            );
        }
        let sample = world.get::<&JointReactions2D>(owner)?.0[0];
        // A colliderless Rigidbody2D has unit inertia independent of its mass.
        assert_eq!(sample.torque(0.25), Some(-8.));
        assert_eq!(sample.get_reaction_torque(0.25), Some(8.));
        assert_eq!(sample.motor_torque(0.25), Some(0.));
        Ok(())
    }

    #[test]
    fn effector_force_obeys_the_configured_body_layers() {
        let mut world = World::new();
        world.spawn((
            Transform::default(),
            MotionRules(vec![MotionRule::Effector(
                EffectorKind::Area,
                Effector2D {
                    layer_mask: 1 << 3,
                    ..Default::default()
                },
            )]),
        ));
        let fields = force_fields(&world);
        assert_eq!(
            fields[0].acceleration(Vec3::ZERO, Vec2::ZERO, 0.0, 0),
            Vec2::ZERO
        );
        assert_eq!(
            fields[0].acceleration(Vec3::ZERO, Vec2::ZERO, 0.0, 3),
            Vec2::new(0.0, 10.0)
        );
    }

    #[test]
    fn overloaded_joints_release_before_applying_impulses() -> anyhow::Result<()> {
        for dt in [1.0 / 30.0, 1.0 / 120.0] {
            let mut world = World::new();
            let original = Quat::from_rotation_z(1.0);
            let rules = [Some(100.0), None, Some(0.0)].map(|break_force| {
                MotionRule::Joint(
                    JointKind::Fixed,
                    Joint2D {
                        break_force,
                        stiffness: if break_force.is_some() { 24.0 } else { 0.0 },
                        ..Default::default()
                    },
                )
            });
            let entity = world.spawn((
                Transform {
                    position: Vec3::X,
                    rotation: original,
                    ..Default::default()
                },
                Rigidbody2D {
                    body_type: BodyType2D::Dynamic,
                    mass: 2.0,
                    ..Default::default()
                },
                Velocity(Vec2::ZERO),
                MotionRules(rules.to_vec()),
            ));
            apply_joint_velocities(&mut world, dt);
            assert_eq!(world.get::<&MotionRules>(entity)?.0.len(), 1);
            assert_eq!(world.get::<&Velocity>(entity)?.0, Vec2::ZERO);
            assert_eq!(world.get::<&Transform>(entity)?.rotation, Quat::IDENTITY);
        }
        Ok(())
    }

    #[test]
    fn fixed_joint_matches_target_rotation_and_hinge_remains_free() -> anyhow::Result<()> {
        let mut world = World::new();
        let fixed_rotation = Quat::from_rotation_z(0.6);
        world.spawn((
            String::from("Pivot"),
            Transform {
                rotation: fixed_rotation,
                ..Default::default()
            },
        ));
        let original = Quat::from_rotation_z(-0.2);
        let make_body = |kind| {
            (
                Transform {
                    position: Vec3::X,
                    rotation: original,
                    ..Default::default()
                },
                Rigidbody2D {
                    body_type: BodyType2D::Dynamic,
                    ..Default::default()
                },
                Velocity(Vec2::ZERO),
                MotionRules(vec![MotionRule::Joint(
                    kind,
                    Joint2D {
                        target: "Pivot".into(),
                        ..Default::default()
                    },
                )]),
            )
        };
        let fixed = world.spawn(make_body(JointKind::Fixed));
        let hinge = world.spawn(make_body(JointKind::Hinge));

        apply_joint_velocities(&mut world, 1.0 / 60.0);
        assert_eq!(world.get::<&Transform>(fixed)?.rotation, fixed_rotation);
        assert_eq!(world.get::<&Transform>(hinge)?.rotation, original);
        assert!(world.get::<&Velocity>(fixed)?.0.x < 0.0);
        assert!(world.get::<&Velocity>(hinge)?.0.x < 0.0);
        Ok(())
    }
}
