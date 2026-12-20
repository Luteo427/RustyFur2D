use super::*;
use crate::motion::{Joint2D, MotionRule, MotionRules};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PhysicsIgnoreJointDefinition2D {
    pub body_a: Option<PhysicsBodyHandle>,
    pub body_b: Option<PhysicsBodyHandle>,
    pub world_drawing: bool,
}
impl Default for PhysicsIgnoreJointDefinition2D {
    fn default() -> Self {
        Self {
            body_a: None,
            body_b: None,
            world_drawing: true,
        }
    }
}
macro_rules! joint_types {
 ($($kind:ident $handle:ident $def:ident),*)=>{
 #[derive(Clone,Copy,Debug,PartialEq)]
 pub enum PhysicsJointDefinition2D{$($kind($def)),*}
 impl PhysicsJointDefinition2D{
 pub fn kind(self)->JointKind {match self{$(Self::$kind(_)=>JointKind::$kind),*}}
 }
 $(
 impl From<$def> for PhysicsJointDefinition2D{fn from(d:$def)->Self{Self::$kind(d)}}
 impl $handle{
 pub fn create_defined(world:&mut PhysicsWorld2D,definition:$def)->Result<Self>{world.create_defined_joint(definition).map(Self)}
 pub fn definition(self,world:&PhysicsWorld2D)->Result<$def>{
 let Some(PhysicsJointDefinition2D::$kind(d))=self.0.definition(world)? else{anyhow::bail!("Joint has no typed definition")};
 Ok(d)
 }
 }
 )*
 };
}
joint_types!(Distance DistanceJoint2D PhysicsDistanceJointDefinition2D,Fixed FixedJoint2D PhysicsFixedJointDefinition2D,Hinge HingeJoint2D PhysicsHingeJointDefinition2D,Wheel WheelJoint2D PhysicsWheelJointDefinition2D,Slider SliderJoint2D PhysicsSliderJointDefinition2D,Relative RelativeJoint2D PhysicsRelativeJointDefinition2D,Ignore IgnoreJoint2D PhysicsIgnoreJointDefinition2D);
impl PhysicsJointDefinition2D {
    pub(crate) fn entities(self) -> Option<(Entity, Entity)> {
        let s = self.settings();
        Some((s.body_a?.entity, s.body_b?.entity))
    }
    pub fn settings(self) -> JointSettings2D {
        match self {
            Self::Distance(d) => d.common,
            Self::Fixed(d) => d.common,
            Self::Hinge(d) => d.common,
            Self::Wheel(d) => d.common,
            Self::Slider(d) => d.common,
            Self::Relative(d) => d.common,
            Self::Ignore(d) => JointSettings2D {
                body_a: d.body_a,
                body_b: d.body_b,
                world_drawing: d.world_drawing,
                ..Default::default()
            },
        }
    }
    pub fn limits(self) -> Option<[f32; 2]> {
        match self {
            Self::Distance(d) if d.enable_limit => {
                Some([d.min_distance_limit, d.max_distance_limit])
            }
            Self::Hinge(d) if d.enable_limit => Some([d.lower_angle_limit, d.upper_angle_limit]),
            Self::Slider(d) if d.enable_limit => {
                Some([d.lower_translation_limit, d.upper_translation_limit])
            }
            Self::Wheel(d) if d.enable_limit => {
                Some([d.lower_translation_limit, d.upper_translation_limit])
            }
            _ => None,
        }
    }
    fn config(self) -> Result<Joint2D> {
        let s = self.settings();
        ensure!(
            s.local_anchor_a.radians.is_finite()
                && s.local_anchor_b.radians.is_finite()
                && [
                    s.draw_scale,
                    s.tuning_frequency,
                    s.tuning_damping,
                    s.force_threshold,
                    s.torque_threshold
                ]
                .iter()
                .all(|v| v.is_finite() && *v >= 0.),
            "Invalid joint settings"
        );
        ensure!(
            self.limits()
                .is_none_or(|[lo, hi]| lo.is_finite() && hi.is_finite() && lo <= hi),
            "Invalid joint limits"
        );
        let mut c = Joint2D {
            local_anchor: s.local_anchor_a.position,
            anchor: s.local_anchor_b.position,
            distance: 0.,
            ..Default::default()
        };
        match self {
            Self::Distance(d) => {
                ensure!(
                    d.spring_lower_force.is_finite()
                        && d.spring_upper_force.is_finite()
                        && d.spring_lower_force <= d.spring_upper_force,
                    "Invalid spring force range"
                );
                c.distance = d.distance;
            }
            Self::Hinge(d) => {
                if d.enable_motor {
                    c.motor_speed = -d.motor_speed.to_radians();
                    c.max_motor_torque = Some(d.max_motor_torque);
                }
                if d.enable_limit {
                    c.angle_limits = Some([-d.upper_angle_limit, -d.lower_angle_limit]);
                }
            }
            Self::Slider(d) => {
                if d.enable_motor {
                    c.motor_speed = -d.motor_speed;
                }
            }
            Self::Wheel(d) => {
                if d.enable_motor {
                    c.motor_speed = -d.motor_speed.to_radians();
                    c.max_motor_torque = Some(d.max_motor_torque);
                }
            }
            _ => {}
        }
        Ok(c)
    }
}
impl PhysicsJointHandle {
    pub fn create(
        world: &mut PhysicsWorld2D,
        d: impl Into<PhysicsJointDefinition2D>,
    ) -> Result<Self> {
        world.create_defined_joint(d)
    }
    pub fn definition(self, world: &PhysicsWorld2D) -> Result<Option<PhysicsJointDefinition2D>> {
        let rules = world.world.get::<&MotionRules>(world.entity(self.body)?)?;
        for rule in &rules.0 {
            if let MotionRule::ManagedJoint(slot, _, _, definition) = rule {
                if *slot == self.slot {
                    return Ok(definition.as_deref().copied());
                }
            }
        }
        anyhow::bail!("Stale joint handle")
    }
}
impl PhysicsWorld2D {
    pub fn create_defined_joint(
        &mut self,
        definition: impl Into<PhysicsJointDefinition2D>,
    ) -> Result<PhysicsJointHandle> {
        let d = definition.into();
        let s = d.settings();
        let a = s.body_a.context("Missing first joint body")?;
        let b = s.body_b.context("Missing second joint body")?;
        let handle = self.create_joint(a, Some(b), d.kind(), d.config()?)?;
        if d.kind() != JointKind::Ignore && !s.collide_connected {
            policy::ignore_collision(&mut self.world, a.entity, b.entity, true)?;
            self.ignored_joints
                .insert(handle, (a.entity.min(b.entity), a.entity.max(b.entity)));
        }
        if let Some(MotionRule::ManagedJoint(_, _, _, stored)) =
            self.world.get::<&mut MotionRules>(a.entity)?.0.last_mut()
        {
            *stored = Some(Box::new(d));
        }
        if d.kind() != JointKind::Ignore {
            self.track_joint_thresholds(handle, s.force_threshold, s.torque_threshold);
        }
        Ok(handle)
    }
}

#[cfg(test)]
mod tests;
