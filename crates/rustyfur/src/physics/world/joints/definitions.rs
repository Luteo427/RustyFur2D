use super::*;
use crate::physics::defaults::PhysicsDefaults2D;
use serde::{Deserialize, Serialize};
use std::path::Path;

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct JointSettings2D {
    #[serde(skip)]
    pub body_a: Option<PhysicsBodyHandle>,
    #[serde(skip)]
    pub body_b: Option<PhysicsBodyHandle>,
    pub local_anchor_a: PhysicsPose2D,
    pub local_anchor_b: PhysicsPose2D,
    pub force_threshold: f32,
    pub torque_threshold: f32,
    pub tuning_frequency: f32,
    pub tuning_damping: f32,
    pub draw_scale: f32,
    pub world_drawing: bool,
    pub collide_connected: bool,
}
impl Default for JointSettings2D {
    fn default() -> Self {
        Self {
            body_a: None,
            body_b: None,
            local_anchor_a: Default::default(),
            local_anchor_b: Default::default(),
            force_threshold: 1e6,
            torque_threshold: 1e6,
            tuning_frequency: 60.,
            tuning_damping: 2.,
            draw_scale: 1.,
            world_drawing: true,
            collide_connected: false,
        }
    }
}
macro_rules! definitions{
 ($($kind:ident $field:ident $name:ident {$($param:ident:$ty:ty=$value:expr),* $(,)?})*)=>{
 #[derive(Clone,Copy,Debug,Default,PartialEq,Serialize,Deserialize)]
 #[serde(default)]
 pub struct JointDefaults2D{$(pub $field:$name,)*}
 $(
 #[derive(Clone,Copy,Debug,PartialEq,Serialize,Deserialize)]
 #[serde(default)]
 pub struct $name{pub common:JointSettings2D,$(pub $param:$ty,)*}
 impl Default for $name{fn default()->Self{Self{common:Default::default(),$($param:$value,)*}}}
 impl $name{
 pub fn from_project(root:&Path,use_settings:bool)->Result<Self>{
 Ok(PhysicsDefaults2D::from_project(root,use_settings)?.joint_settings.$field)
 }
 }
 )*
 };
}
definitions! {
 Distance distance PhysicsDistanceJointDefinition2D{
 distance:f32=1.,enable_spring:bool=false,spring_frequency:f32=0.,spring_damping:f32=0.,spring_lower_force:f32=f32::MIN,spring_upper_force:f32=f32::MAX,
 enable_motor:bool=false,motor_speed:f32=0.,max_motor_force:f32=0.,enable_limit:bool=false,min_distance_limit:f32=0.,max_distance_limit:f32=100000.
 }
 Hinge hinge PhysicsHingeJointDefinition2D{
 enable_unpinned:bool=false,enable_spring:bool=false,spring_target_angle:f32=0.,spring_frequency:f32=0.,spring_damping:f32=0.,enable_motor:bool=false,motor_speed:f32=0.,max_motor_torque:f32=0.,enable_limit:bool=false,lower_angle_limit:f32=0.,upper_angle_limit:f32=0.
 }
 Fixed fixed PhysicsFixedJointDefinition2D{
 linear_frequency:f32=0.,linear_damping:f32=0.,angular_frequency:f32=0.,angular_damping:f32=0.
 }
 Relative relative PhysicsRelativeJointDefinition2D{
 linear_velocity:Vec2=Vec2::ZERO,angular_velocity:f32=0.,max_force:f32=0.,max_torque:f32=0.,spring_linear_frequency:f32=0.,spring_angular_frequency:f32=0.,spring_linear_damping:f32=0.,spring_angular_damping:f32=0.,spring_max_force:f32=0.,spring_max_torque:f32=0.
 }
 Wheel wheel PhysicsWheelJointDefinition2D{
 enable_spring:bool=true,spring_frequency:f32=1.,spring_damping:f32=0.7,enable_motor:bool=false,motor_speed:f32=0.,max_motor_torque:f32=0.,enable_limit:bool=false,lower_translation_limit:f32=0.,upper_translation_limit:f32=0.
 }
 Slider slider PhysicsSliderJointDefinition2D{
 enable_spring:bool=false,spring_target_translation:f32=0.,spring_frequency:f32=0.,spring_damping:f32=0.,enable_motor:bool=false,motor_speed:f32=0.,max_motor_force:f32=0.,enable_limit:bool=false,lower_translation_limit:f32=0.,upper_translation_limit:f32=0.
 }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn six_factories_match_all_native_fields_and_project_selection() -> Result<()> {
        let reference: JointDefaults2D =
            serde_json::from_str(include_str!("defaults_6000_5_11f1.json"))?;
        assert_eq!(JointDefaults2D::default(), reference);
        let dir = tempfile::tempdir()?;
        let mut defaults = PhysicsDefaults2D::default();
        let mut world = PhysicsWorld2D::new();
        defaults.joint_settings.distance.common.body_a = Some(world.create_default_body()?);
        defaults.joint_settings.distance.distance = 8.;
        defaults.joint_settings.fixed.angular_frequency = 11.;
        defaults.joint_settings.wheel.spring_damping = 0.25;
        defaults.joint_settings.hinge.enable_unpinned = true;
        defaults
            .joint_settings
            .slider
            .common
            .local_anchor_b
            .position = Vec2::Y;
        defaults.joint_settings.relative.linear_velocity = Vec2::X;
        defaults.save(dir.path())?;
        defaults.joint_settings.distance.common.body_a = None;
        macro_rules! check {
            ($field:ident,$ty:ty) => {
                assert_eq!(<$ty>::from_project(dir.path(), false)?, reference.$field);
                assert_eq!(
                    <$ty>::from_project(dir.path(), true)?,
                    defaults.joint_settings.$field
                );
            };
        }
        check!(distance, PhysicsDistanceJointDefinition2D);
        check!(fixed, PhysicsFixedJointDefinition2D);
        check!(wheel, PhysicsWheelJointDefinition2D);
        check!(hinge, PhysicsHingeJointDefinition2D);
        check!(slider, PhysicsSliderJointDefinition2D);
        check!(relative, PhysicsRelativeJointDefinition2D);
        Ok(())
    }
}
