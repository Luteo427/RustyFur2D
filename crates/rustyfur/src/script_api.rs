/// Data visible to an attached Rust script during a lifecycle callback.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScriptFrame {
    pub dt: f32,
    /// X/Y position and the depth used for layering.
    pub position: [f32; 3],
    pub rotation_z: f32,
    /// X/Y scale. The third element is reserved and always read as 1.0.
    pub scale: [f32; 3],
    pub velocity: [f32; 2],
    pub movement: [f32; 2],
    pub memory: [f32; 8],
    /// World-space root displacement in the XY plane for the most recent evaluation.
    pub delta_position: [f32; 2],
    /// Root rotation in radians.
    pub delta_rotation: f32,
}

impl ScriptFrame {
    /// Smooth a position using the delta time of this lifecycle callback.
    pub fn smooth_damp_xy(
        &self,
        current: [f32; 2],
        target: [f32; 2],
        velocity: &mut [f32; 2],
        smooth_time: f32,
        max_speed: Option<f32>,
    ) -> [f32; 2] {
        smooth_damp_xy(
            current,
            target,
            velocity,
            smooth_time,
            max_speed.unwrap_or(f32::INFINITY),
            self.dt,
        )
    }
}

/// Keeps velocity between calls in the same units per second as the input positions.
pub fn smooth_damp_xy(
    current: [f32; 2],
    target: [f32; 2],
    velocity: &mut [f32; 2],
    smooth_time: f32,
    max_speed: f32,
    dt: f32,
) -> [f32; 2] {
    let time = if 0.0001 > smooth_time {
        0.0001
    } else {
        smooth_time
    };
    let omega = 2. / time;
    let x = omega * dt;
    let decay = 1. / (1. + x + 0.48 * x * x + 0.235 * x * x * x);
    let mut change = [current[0] - target[0], current[1] - target[1]];
    let limit = max_speed * time;
    let squared = change[0] * change[0] + change[1] * change[1];
    if squared > limit * limit {
        let length = squared.sqrt();
        for v in &mut change {
            *v = *v / length * limit;
        }
    }
    let mut result = [0.; 2];
    for axis in 0..2 {
        let temp = (velocity[axis] + omega * change[axis]) * dt;
        velocity[axis] = (velocity[axis] - omega * temp) * decay;
        result[axis] = current[axis] - change[axis] + (change[axis] + temp) * decay;
    }
    if (target[0] - current[0]) * (result[0] - target[0])
        + (target[1] - current[1]) * (result[1] - target[1])
        > 0.
    {
        result = target;
        for axis in 0..2 {
            velocity[axis] = (result[axis] - target[axis]) / dt;
        }
    }
    result
}

#[repr(C)]
#[derive(Clone, Copy, Default, Debug)]
pub struct ScriptContact2D {
    pub point: [f32; 2],
    pub normal: [f32; 2],
    pub relative_velocity: [f32; 2],
    pub separation: f32,
    pub normal_impulse: f32,
    pub tangent_impulse: f32,
}

/// Read-only contact buffer borrowed for the duration of a physics callback.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScriptContacts<'a> {
    data: *const ScriptContact2D,
    len: usize,
    lifetime: std::marker::PhantomData<&'a [ScriptContact2D]>,
}
impl<'a> From<&'a [ScriptContact2D]> for ScriptContacts<'a> {
    fn from(values: &'a [ScriptContact2D]) -> Self {
        Self {data: values.as_ptr(), len: values.len(), lifetime: std::marker::PhantomData}
    }
}
impl Default for ScriptContacts<'_> {
    fn default() -> Self { Self::from(&[][..]) }
}
impl std::ops::Deref for ScriptContacts<'_> {
    type Target = [ScriptContact2D];
    fn deref(&self) -> &Self::Target {
        // Only constructed from a live slice, including for the empty view.
        unsafe { std::slice::from_raw_parts(self.data, self.len) }
    }
}

#[repr(u32)]
#[derive(Clone, Copy, Default, Debug, Eq, PartialEq)]
pub enum ScriptColliderKind {
    #[default]
    None, Box, Circle, Capsule, Polygon, Edge, Compound, Tilemap,
}

/// Physics data supplied with collision/trigger callbacks or a broken joint.
/// Contact normals point from the other collider towards the receiver.
#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct ScriptPhysicsEvent<'a> {
    pub other_entity: u64,
    pub points: [[f32; 2]; 2],
    pub point_count: u32,
    pub normal: [f32; 2],
    pub penetration: f32,
    pub joint_rule_index: u64,
    pub joint_force: [f32; 2],
    pub own_collider: ScriptColliderKind,
    pub other_collider: ScriptColliderKind,
    pub relative_velocity: [f32; 2],
    /// Full list, including any contacts beyond the two inline points.
    pub contacts: ScriptContacts<'a>,
}

pub trait Behaviour {
    fn on_collision_enter_2d(_: &mut ScriptFrame, _: &ScriptPhysicsEvent) {}
    fn on_collision_stay_2d(_: &mut ScriptFrame, _: &ScriptPhysicsEvent) {}
    fn on_collision_exit_2d(_: &mut ScriptFrame, _: &ScriptPhysicsEvent) {}
    fn on_trigger_enter_2d(_: &mut ScriptFrame, _: &ScriptPhysicsEvent) {}
    fn on_trigger_stay_2d(_: &mut ScriptFrame, _: &ScriptPhysicsEvent) {}
    fn on_trigger_exit_2d(_: &mut ScriptFrame, _: &ScriptPhysicsEvent) {}
    fn on_joint_break_2d(_: &mut ScriptFrame, _: &ScriptPhysicsEvent) {}

    fn awake(_: &mut ScriptFrame) {}
    fn on_enable(_: &mut ScriptFrame) {}
    fn start(_: &mut ScriptFrame) {}
    fn update(_: &mut ScriptFrame) {}
    fn fixed_update(_: &mut ScriptFrame) {}
    fn late_update(_: &mut ScriptFrame) {}
    fn on_application_focus(_: &mut ScriptFrame, _: bool) {}
    fn on_application_pause(_: &mut ScriptFrame, _: bool) {}
    fn on_became_visible(_: &mut ScriptFrame) {}
    fn on_became_invisible(_: &mut ScriptFrame) {}
    fn on_animator_move(_: &mut ScriptFrame) {}
    fn on_disable(_: &mut ScriptFrame) {}
    fn on_destroy(_: &mut ScriptFrame) {}
    fn stop(_: &mut ScriptFrame) {}
}
