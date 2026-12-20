use super::events::PhysicsWorldDefinition2D;
use super::transform_events::{SceneTransformWriteMode2D, SimulationType2D, TransformTweenMode2D};
use super::*;
use crate::physics::defaults::PhysicsDefaults2D;
use glam::Vec3;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct WorldDrawColors2D {
    pub transform_axis_x: [f32; 4],
    pub transform_axis_y: [f32; 4],
    pub body_bad: [f32; 4],
    pub body_disabled: [f32; 4],
    pub body_awake: [f32; 4],
    pub body_static: [f32; 4],
    pub body_kinematic: [f32; 4],
    pub body_time_of_impact_event: [f32; 4],
    pub body_fast_collisions: [f32; 4],
    pub body_moving_fast: [f32; 4],
    pub body_speed_capped: [f32; 4],
    pub shape_trigger: [f32; 4],
    pub shape_other: [f32; 4],
    pub shape_bounds: [f32; 4],
    pub contact_speculative: [f32; 4],
    pub contact_added: [f32; 4],
    pub contact_persisted: [f32; 4],
    pub contact_normal: [f32; 4],
    pub contact_impulse: [f32; 4],
    pub contact_friction: [f32; 4],
    pub solver_island: [f32; 4],
}
impl Default for WorldDrawColors2D {
    fn default() -> Self {
        Self {
            transform_axis_x: [0, 255, 255, 255].map(|c| c as f32 / 255.),
            transform_axis_y: [0, 128, 0, 255].map(|c| c as f32 / 255.),
            body_bad: [255, 0, 0, 255].map(|c| c as f32 / 255.),
            body_disabled: [112, 128, 144, 255].map(|c| c as f32 / 255.),
            body_awake: [144, 238, 144, 255].map(|c| c as f32 / 255.),
            body_static: [112, 128, 144, 255].map(|c| c as f32 / 255.),
            body_kinematic: [30, 144, 255, 255].map(|c| c as f32 / 255.),
            body_time_of_impact_event: [0, 255, 0, 255].map(|c| c as f32 / 255.),
            body_fast_collisions: [64, 224, 208, 255].map(|c| c as f32 / 255.),
            body_moving_fast: [173, 255, 47, 255].map(|c| c as f32 / 255.),
            body_speed_capped: [255, 69, 0, 255].map(|c| c as f32 / 255.),
            shape_trigger: [245, 222, 179, 255].map(|c| c as f32 / 255.),
            shape_other: [128, 128, 128, 255].map(|c| c as f32 / 255.),
            shape_bounds: [105, 105, 105, 255].map(|c| c as f32 / 255.),
            contact_speculative: [211, 211, 211, 255].map(|c| c as f32 / 255.),
            contact_added: [0, 128, 0, 255].map(|c| c as f32 / 255.),
            contact_persisted: [0, 0, 255, 255].map(|c| c as f32 / 255.),
            contact_normal: [105, 105, 105, 255].map(|c| c as f32 / 255.),
            contact_impulse: [255, 0, 255, 255].map(|c| c as f32 / 255.),
            contact_friction: [255, 255, 0, 255].map(|c| c as f32 / 255.),
            solver_island: [47, 79, 79, 255].map(|c| c as f32 / 255.),
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct WorldCapacity2D {
    pub static_shape_count: u32,
    pub dynamic_shape_count: u32,
    pub static_body_count: u32,
    pub dynamic_body_count: u32,
    pub contact_count: u32,
}
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct WorldOptions2D {
    pub simulation_type: SimulationType2D,
    pub simulation_sub_steps: u32,
    pub simulation_workers: u32,
    pub transform_write_mode: SceneTransformWriteMode2D,
    pub transform_tween_mode: TransformTweenMode2D,
    pub transform_plane: plane::PhysicsAxes2D,
    pub custom_translation: Vec3,
    pub custom_rotation_degrees: Vec3,
    pub custom_scale: f32,
    pub sync_interpolation: bool,
    pub sleeping_allowed: bool,
    pub bounce_threshold: f32,
    pub contact_hit_event_threshold: f32,
    pub contact_frequency: f32,
    pub contact_damping: f32,
    pub contact_speed: f32,
    pub contact_recycle_distance: f32,
    pub maximum_linear_speed: f32,
    pub draw_options: u32,
    pub draw_fill_options: u32,
    pub draw_contact_type: u32,
    pub draw_filter: u32,
    pub draw_thickness: f32,
    pub draw_fill_alpha: f32,
    pub draw_point_scale: f32,
    pub draw_normal_scale: f32,
    pub draw_force_scale: f32,
    pub draw_colors: WorldDrawColors2D,
    pub capacity: WorldCapacity2D,
}
impl Default for WorldOptions2D {
    fn default() -> Self {
        Self {
            simulation_type: SimulationType2D::FixedUpdate,
            simulation_sub_steps: 4,
            simulation_workers: 64,
            transform_write_mode: SceneTransformWriteMode2D::Fast2D,
            transform_tween_mode: TransformTweenMode2D::Parallel,
            transform_plane: plane::PhysicsAxes2D::XY,
            custom_translation: Vec3::ZERO,
            custom_rotation_degrees: Vec3::ZERO,
            custom_scale: 1.,
            sync_interpolation: false,
            sleeping_allowed: true,
            bounce_threshold: 1.,
            contact_hit_event_threshold: 1.,
            contact_frequency: 30.,
            contact_damping: 10.,
            contact_speed: 3.,
            contact_recycle_distance: 0.05,
            maximum_linear_speed: 400.,
            draw_options: 4256,
            draw_fill_options: 7,
            draw_contact_type: 4,
            draw_filter: 0,
            draw_thickness: 1.,
            draw_fill_alpha: 0.1,
            draw_point_scale: 0.5,
            draw_normal_scale: 0.01,
            draw_force_scale: 0.01,
            draw_colors: Default::default(),
            capacity: Default::default(),
        }
    }
}
impl WorldOptions2D {
    pub(crate) fn legacy() -> Self {
        Self {
            simulation_type: SimulationType2D::Script,
            simulation_sub_steps: 1,
            transform_write_mode: SceneTransformWriteMode2D::Off,
            transform_tween_mode: TransformTweenMode2D::Off,
            bounce_threshold: 0.5,
            contact_hit_event_threshold: 1e-4,
            maximum_linear_speed: f32::MAX,
            ..Default::default()
        }
    }
    pub(super) fn plane(&self) -> Result<plane::ScenePhysicsPlane2D> {
        use plane::{PhysicsAxes2D as A, ScenePhysicsPlane2D as P};
        Ok(match self.transform_plane {
            A::XY => P::XY,
            A::XZ => P::XZ,
            A::ZY => P::ZY,
            A::Custom => P::Custom(plane::CustomPhysicsPlane2D::new(
                self.custom_translation,
                self.custom_rotation_degrees,
                self.custom_scale,
            )?),
        })
    }
    pub fn normalized(mut self) -> Result<Self> {
        self.validate()?;
        let capacity = &mut self.capacity;
        for count in [&mut capacity.static_body_count, &mut capacity.dynamic_body_count,
            &mut capacity.static_shape_count, &mut capacity.dynamic_shape_count, &mut capacity.contact_count] {
            *count = (*count).min(u16::MAX as u32);
        }
        self.simulation_sub_steps = self.simulation_sub_steps.clamp(1, i32::MAX as u32);
        self.simulation_workers = self.simulation_workers.min(64);
        self.custom_scale = self.custom_scale.clamp(0.001, 10.);
        self.draw_thickness = self.draw_thickness.clamp(1., 5.);
        self.draw_fill_alpha = self.draw_fill_alpha.clamp(0., 1.);
        self.draw_point_scale = self.draw_point_scale.clamp(0.001, 10.);
        self.draw_normal_scale = self.draw_normal_scale.clamp(0.0001, 10.);
        self.draw_force_scale = self.draw_force_scale.clamp(0.0001, 10.);
        for value in [
            &mut self.bounce_threshold,
            &mut self.contact_hit_event_threshold,
            &mut self.contact_frequency,
            &mut self.contact_damping,
            &mut self.contact_speed,
            &mut self.contact_recycle_distance,
            &mut self.maximum_linear_speed,
        ] {
            *value = value.max(0.);
        }
        Ok(self)
    }
    pub fn validate(&self) -> Result<()> {
        ensure!(
            self.custom_translation.is_finite()
                && self.custom_rotation_degrees.is_finite()
                && self.custom_scale.is_finite(),
            "Invalid custom plane"
        );
        ensure!(
            [
                self.bounce_threshold,
                self.contact_hit_event_threshold,
                self.contact_frequency,
                self.contact_damping,
                self.contact_speed,
                self.contact_recycle_distance,
                self.maximum_linear_speed,
                self.draw_thickness,
                self.draw_fill_alpha,
                self.draw_point_scale,
                self.draw_normal_scale,
                self.draw_force_scale
            ]
            .into_iter()
            .all(|v| v.is_finite()),
            "Invalid world parameters"
        );
        self.plane()?;
        Ok(())
    }
}
impl Default for PhysicsWorldDefinition2D {
    fn default() -> Self {
        Self {
            gravity: Vec2::new(0., -9.81),
            continuous_allowed: true,
            contact_filter_policy: Default::default(),
            auto_body_update_callbacks: false,
            auto_contact_callbacks: false,
            auto_trigger_callbacks: false,
            contact_filter_callbacks: false,
            pre_solve_callbacks: false,
            auto_joint_threshold_callbacks: false,
            options: Default::default(),
        }
    }
}
impl PhysicsWorldDefinition2D {
    pub fn from_project(root: &std::path::Path, use_settings: bool) -> Result<Self> {
        let settings = PhysicsDefaults2D::from_project(root, use_settings)?;
        let mut d = settings.world_definition();
        d.options = d.options.normalized()?;
        Ok(d)
    }
}
impl PhysicsDefaults2D {
    pub fn world_definition(&self) -> PhysicsWorldDefinition2D {
        self.world.unwrap_or(PhysicsWorldDefinition2D {
            gravity: self.gravity,
            auto_contact_callbacks: self.auto_contact_callbacks,
            contact_filter_policy: self.contact_filter_policy,
            contact_filter_callbacks: self.contact_filter_callbacks,
            pre_solve_callbacks: self.pre_solve_callbacks,
            ..Default::default()
        })
    }
}
impl PhysicsWorld2D {
    pub fn create() -> Self {
        Self::create_with_definition(Default::default()).expect("valid factory world")
    }
    pub fn create_with_definition(d: PhysicsWorldDefinition2D) -> Result<Self> {
        let mut world = Self::new();
        let mut d = d;
        d.options = d.options.normalized()?;
        let c = d.options.capacity;
        let bodies = (c.dynamic_body_count + c.static_body_count) as usize;
        let shapes = (c.dynamic_shape_count + c.static_shape_count) as usize;
        world.body_slots.reserve(bodies)?;
        world.updates.try_reserve(c.dynamic_body_count as usize)?;
        world.fixture_contacts.proxy_history.try_reserve(shapes)?;
        world.fixture_contacts.references.try_reserve(c.contact_count as usize)?;
        world.contact_cache.reserve(c.contact_count as usize)?;
        d.options.simulation_workers = d
            .options
            .simulation_workers
            .max(1)
            .min(std::thread::available_parallelism().map_or(1, |n| n.get() as u32));
        world.set_definition(d)?;
        Ok(world)
    }
    pub fn selection_options(&self) -> SelectionDraw2D {
        let o = &self.options;
        SelectionDraw2D {
            bodies: o.draw_options & 1 != 0,
            shapes: o.draw_options & 2 != 0,
            joints: o.draw_options & 8 != 0,
            fill: draw::DrawFillOptions2D {
                interior: o.draw_fill_options & 1 != 0,
                outline: o.draw_fill_options & 2 != 0,
                orientation: o.draw_fill_options & 4 != 0,
            },
            point_scale: o.draw_point_scale,
            ..Default::default()
        }
    }
    pub fn query_draw_scale(&self) -> draw::QueryDrawScale2D {
        draw::QueryDrawScale2D {
            point: self.options.draw_point_scale,
            normal: self.options.draw_normal_scale,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn settings_are_snapshots_and_factory_ignores_saved_values() -> Result<()> {
        let root = tempfile::tempdir()?;
        let mut d = PhysicsWorldDefinition2D::default();
        assert_eq!(d.options.simulation_workers, 64);
        assert_eq!(d.options.simulation_sub_steps, 4);
        assert_eq!(d.options.draw_options, 4256);
        d.options.simulation_workers = 1;
        d.options.simulation_sub_steps = 511;
        d.options.transform_plane = plane::PhysicsAxes2D::Custom;
        d.options.custom_translation = Vec3::Y;
        d.options.capacity.contact_count = 73;
        d.options.draw_colors.body_bad = [0.1, 0.2, 0.3, 1.];
        d.gravity = Vec2::Y;
        let mut settings = PhysicsDefaults2D::default();
        settings.world = Some(d);
        settings.save(root.path())?;
        assert_eq!(
            PhysicsWorldDefinition2D::from_project(root.path(), false)?,
            Default::default()
        );
        let loaded = PhysicsWorldDefinition2D::from_project(root.path(), true)?;
        assert_eq!(loaded, d);
        let mut w = PhysicsWorld2D::create_with_definition(loaded)?;
        let w2 = PhysicsDefaults2D::from_project(root.path(), true)?.create_world()?;
        assert_eq!(loaded.options.capacity.contact_count, 73);
        d.options.capacity = WorldCapacity2D::default();
        assert_eq!(w.definition(), d);
        assert_eq!(w2.definition(), d);
        w.set_simulation_type(SimulationType2D::Update);
        assert_eq!(
            w.definition().options.simulation_type,
            SimulationType2D::Update
        );
        assert_eq!(w2.definition(), d);
        Ok(())
    }
    #[test]
    fn world_creation_normalizes_ranges_and_assignment_is_atomic() -> Result<()> {
        let mut d = PhysicsWorldDefinition2D::default();
        d.options.simulation_workers = 0;
        d.options.simulation_sub_steps = 0;
        d.options.draw_thickness = 500.;
        d.options.contact_frequency = -1.;
        d.options.draw_point_scale = 0.;
        let mut w = PhysicsWorld2D::create_with_definition(d)?;
        let before = w.definition();
        assert_eq!(
            (
                before.options.simulation_workers,
                before.options.simulation_sub_steps
            ),
            (1, 1)
        );
        assert_eq!(before.options.draw_thickness, 5.);
        assert_eq!(before.options.contact_frequency, 0.);
        assert_eq!(before.options.draw_point_scale, 0.001);
        d.gravity = Vec2::X;
        d.options.contact_damping = f32::NAN;
        assert!(w.set_definition(d).is_err());
        assert_eq!(w.definition(), before);
        Ok(())
    }
    #[test]
    fn speed_and_sleep_are_world_local() -> Result<()> {
        for kind in [BodyType2D::Kinematic, BodyType2D::Dynamic] {
            let mut d = PhysicsWorldDefinition2D::default();
            d.gravity = Vec2::ZERO;
            d.options.maximum_linear_speed = 2.;
            d.options.sleeping_allowed = false;
            let mut w = PhysicsWorld2D::create_with_definition(d)?;
            let mut def = PhysicsBodyDefinition2D::default();
            def.body.body_type = kind;
            def.awake = false;
            let h = w.create_defined_body(def)?;
            assert!(w.body_awake(h)?);
            w.set_velocity(h, Vec2::new(3., 4.), 0.)?;
            w.step(0.1);
            assert!(w.velocity(h)?.0.distance(Vec2::new(1.2, 1.6)) < 1e-5);
            assert!(w.pose(h)?.position.distance(Vec2::new(0.12, 0.16)) < 1e-5);
        }
        Ok(())
    }
}
