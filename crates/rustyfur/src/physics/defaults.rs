use super::world::{
    transform_events::SceneTransformWriteMode2D, BodyIntegration2D, PhysicsBodyDefinition2D,
    PhysicsJointHandle,
};
use super::{
    geometry::{PhysicsGeometry2D, PhysicsPose2D},
    world::{
        PhysicsBodyHandle, PhysicsChainHandle,
        PhysicsShapeHandle, PhysicsWorld2D,
    },
    MaterialCombine2D, PhysicsMaterial2D, Rigidbody2D,
};
use crate::motion::{Joint2D, JointKind};
use crate::project_data::{self, ProjectAsset};
use anyhow::{ensure, Result};
use glam::Vec2;
use serde::{Deserialize, Serialize};
use std::path::Path;

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ShapeOptions2D {
    pub is_trigger: bool,
    pub trigger_events: bool,
    pub contact_filter_callbacks: bool,
    pub pre_solve_callbacks: bool,
    pub start_static_contacts: bool,
    pub start_mass_update: bool,
    pub world_drawing: bool,
    pub contact_filter: super::mask::ShapeContactFilter2D,
    pub friction_priority: u16,
    pub bounce_priority: u16,
    pub rolling_resistance: f32,
    pub tangent_speed: f32,
    pub custom_color: [u8; 4],
    pub mover_push_limit: f32,
    pub mover_clip_velocity: bool,
}

impl Default for ShapeOptions2D {
    fn default() -> Self {
        use super::mask::{PhysicsMask, ShapeContactFilter2D};
        Self {
            is_trigger: false,
            trigger_events: false,
            contact_filter_callbacks: false,
            pre_solve_callbacks: false,
            start_static_contacts: true,
            start_mass_update: true,
            world_drawing: true,
            contact_filter: ShapeContactFilter2D::new(PhysicsMask(1), PhysicsMask(u64::MAX), 0),
            friction_priority: 0,
            bounce_priority: 0,
            rolling_resistance: 0.,
            tangent_speed: 0.,
            custom_color: [0; 4],
            mover_push_limit: 1_000_000.,
            mover_clip_velocity: true,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PhysicsShapeDefinition2D {
    pub density: f32,
    pub contact_events: bool,
    pub hit_events: bool,
    pub surface: PhysicsMaterial2D,
    pub options: ShapeOptions2D,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct ShapeSurfaceMaterial2D {
    pub material: PhysicsMaterial2D,
    pub friction_priority: u16,
    pub bounce_priority: u16,
    pub rolling_resistance: f32,
    pub tangent_speed: f32,
    pub custom_color: [u8; 4],
}

impl ShapeSurfaceMaterial2D {
    pub fn from_project(root: &Path, use_settings: bool) -> Result<Self> {
        Ok(PhysicsShapeDefinition2D::from_project(root, use_settings)?.surface_material())
    }
}

impl PhysicsShapeDefinition2D {
    pub fn surface_material(&self) -> ShapeSurfaceMaterial2D {
        ShapeSurfaceMaterial2D {
            material: self.surface,
            friction_priority: self.options.friction_priority,
            bounce_priority: self.options.bounce_priority,
            rolling_resistance: self.options.rolling_resistance,
            tangent_speed: self.options.tangent_speed,
            custom_color: self.options.custom_color,
        }
    }
    pub fn from_project(root: &Path, use_settings: bool) -> Result<Self> {
        Ok(PhysicsDefaults2D::from_project(root, use_settings)?.shape_definition())
    }
}

/// Values used by low-level object creation. Existing authored scenes keep their own values.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct PhysicsDefaults2D {
    #[serde(skip_serializing_if="Option::is_none")]
    pub world: Option<super::world::events::PhysicsWorldDefinition2D>,
    pub gravity: Vec2,
    pub length_units_per_meter: f32,
    pub body: Rigidbody2D,
    pub angular_velocity: f32,
    pub body_pose: PhysicsPose2D,
    pub body_integration: BodyIntegration2D,
    pub body_sleep_threshold: f32,
    pub body_collision_threshold: f32,
    pub body_enabled: bool,
    pub body_awake: bool,
    pub body_sleeping_allowed: bool,
    pub body_transform_write_mode: SceneTransformWriteMode2D,
    pub shape_density: f32,
    pub surface: PhysicsMaterial2D,
    pub shape_contact_events: bool,
    pub shape_hit_events: bool,
    pub shape_options: ShapeOptions2D,
    pub contact_filter_callbacks: bool,
    pub pre_solve_callbacks: bool,
    pub auto_contact_callbacks: bool,
    pub contact_filter_policy: super::mask::ContactFilterPolicy2D,
    pub chain_loop: bool,
    /// When absent, legacy projects inherit the ordinary shape filter and material.
    #[serde(skip_serializing_if="Option::is_none")]
    pub chain: Option<super::world::PhysicsChainDefinition2D>,
    pub joint_settings: super::world::joints::JointDefaults2D,
    /// Per-kind project overrides. Omitted kinds use their factory definition.
    pub joints: std::collections::BTreeMap<JointKind, Joint2D>,
}

impl Default for PhysicsDefaults2D {
    fn default() -> Self {
        let definition = PhysicsBodyDefinition2D::default();
        Self {
            world: None,
            gravity: Vec2::new(0., -9.81),
            length_units_per_meter: 1.,
            body: definition.body,
            angular_velocity: definition.angular_velocity,
            body_pose: definition.pose,
            body_integration: definition.integration,
            body_sleep_threshold: definition.sleep_threshold,
            body_collision_threshold: definition.collision_threshold,
            body_enabled: definition.enabled,
            body_awake: definition.awake,
            body_sleeping_allowed: definition.sleeping_allowed,
            body_transform_write_mode: definition.transform_write_mode,
            shape_density: 1.,
            surface: PhysicsMaterial2D {
                friction: 0.6,
                restitution: 0.,
                friction_combine: Some(MaterialCombine2D::Mean),
                bounce_combine: Some(MaterialCombine2D::Maximum),
            },
            shape_contact_events: false,
            shape_hit_events: false,
            shape_options: Default::default(),
            contact_filter_callbacks: false,
            pre_solve_callbacks: false,
            auto_contact_callbacks: false,
            contact_filter_policy: Default::default(),
            chain_loop: true,
            chain: None,
            joint_settings: Default::default(),
            joints: Default::default(),
        }
    }
}

impl ProjectAsset for PhysicsDefaults2D {
    const FILE_NAME: &'static str = "physics_defaults.rfsettings";
    fn validate(&self) -> Result<()> {
        ensure!(self.length_units_per_meter.is_finite() && self.length_units_per_meter > 0., "Invalid physics length scale");
        if let Some(d)=self.world {
            ensure!(d.gravity.is_finite(), "Invalid world gravity");
            d.options.validate()?;
        }
        self.body_definition().validate()?;
        if let Some(chain) = self.chain {
            let surface = chain.surface;
            ensure!(surface.material.friction.is_finite() && surface.material.friction >= 0.
                && surface.material.restitution.is_finite() && surface.material.restitution >= 0.
                && surface.rolling_resistance.is_finite() && surface.rolling_resistance >= 0.
                && surface.tangent_speed.is_finite(), "Invalid chain material");
        }
        ensure!(
            self.joints.values().all(Joint2D::valid),
            "Invalid joint defaults"
        );
        ensure!(
            self.gravity.is_finite() && self.angular_velocity.is_finite(),
            "Invalid motion defaults"
        );
        ensure!(
            self.shape_density.is_finite() && self.shape_density >= 0.,
            "Invalid default shape density"
        );
        Ok(())
    }
}

impl PhysicsDefaults2D {
    pub fn shape_definition(&self) -> PhysicsShapeDefinition2D {
        PhysicsShapeDefinition2D {
            density: self.shape_density,
            contact_events: self.shape_contact_events,
            hit_events: self.shape_hit_events,
            surface: self.surface,
            options: self.shape_options,
        }
    }
    pub fn body_definition(&self) -> PhysicsBodyDefinition2D {
        PhysicsBodyDefinition2D {
            body: self.body,
            pose: self.body_pose,
            angular_velocity: self.angular_velocity,
            sleep_threshold: self.body_sleep_threshold,
            collision_threshold: self.body_collision_threshold,
            enabled: self.body_enabled,
            awake: self.body_awake,
            sleeping_allowed: self.body_sleeping_allowed,
            transform_write_mode: self.body_transform_write_mode,
            integration: self.body_integration,
            material: Some(self.surface),
        }
    }

    pub fn joint_definition(&self, kind: JointKind) -> Joint2D {
        self.joints.get(&kind).cloned().unwrap_or_else(|| {
            let mut def = Joint2D::default();
            if kind == JointKind::Distance {
                def.distance = 1.;
            }
            def
        })
    }
    pub fn create_joint(
        &self,
        world: &mut PhysicsWorld2D,
        body: PhysicsBodyHandle,
        target: Option<PhysicsBodyHandle>,
        kind: JointKind,
    ) -> Result<PhysicsJointHandle> {
        world.create_joint(body, target, kind, self.joint_definition(kind))
    }
    pub fn from_project(root: &Path, use_settings: bool) -> Result<Self> {
        if use_settings {
            project_data::load(root)
        } else {
            Ok(Self::default())
        }
    }
    pub fn save(&self, root: &Path) -> Result<()> {
        project_data::save(root, self)
    }
    pub fn create_world(&self) -> Result<PhysicsWorld2D> {
        let mut world = match self.world {
            Some(d) => PhysicsWorld2D::create_with_definition(d)?,
            None => PhysicsWorld2D::new(),
        };
        world.set_length_units_per_meter(self.length_units_per_meter)?;
        if self.world.is_none() { world.set_gravity(self.gravity)?; }
        world.default_body = self.body_definition();
        world.default_shape = self.shape_definition();
        if self.world.is_none() {
            world.auto_contact_callbacks = self.auto_contact_callbacks;
            world.contact_filter_policy = self.contact_filter_policy;
            world.contact_filter_callbacks = self.contact_filter_callbacks;
            world.pre_solve_callbacks = self.pre_solve_callbacks;
        }
        world.default_body.validate()?;
        Ok(world)
    }
    pub fn create_body(
        &self,
        world: &mut PhysicsWorld2D,
        pose: PhysicsPose2D,
    ) -> Result<PhysicsBodyHandle> {
        let mut definition = self.body_definition();
        definition.pose = pose;
        let handle = world.create_defined_body(definition)?;
        // This convenience API also exposes authored velocities on enabled static bodies.
        if definition.body.body_type == super::BodyType2D::Static
            && definition.enabled
            && definition.awake
        {
            world.set_velocity(
                handle,
                definition.body.initial_velocity,
                definition.angular_velocity,
            )?;
        }
        Ok(handle)
    }
    pub fn create_shape(
        &self,
        world: &mut PhysicsWorld2D,
        body: PhysicsBodyHandle,
        geometry: PhysicsGeometry2D,
    ) -> Result<PhysicsShapeHandle> {
        world.create_defined_shape(body, geometry, self.shape_definition())
    }
    pub fn create_chain(
        &self,
        world: &mut PhysicsWorld2D,
        body: PhysicsBodyHandle,
        vertices: Vec<Vec2>,
    ) -> Result<PhysicsChainHandle> {
        world.create_chain_from(body, vertices, self.into())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn surface_material_constructor_reads_the_project_shape_material() -> Result<()> {
        let root = tempfile::tempdir()?;
        let mut settings = PhysicsDefaults2D::default();
        let factory = settings.shape_definition().surface_material();
        settings.surface = PhysicsMaterial2D {
            friction: 0.75, restitution: 0.5,
            friction_combine: Some(MaterialCombine2D::Multiply),
            bounce_combine: Some(MaterialCombine2D::Minimum),
        };
        settings.shape_options.friction_priority = 17;
        settings.shape_options.bounce_priority = 23;
        settings.shape_options.rolling_resistance = 0.25;
        settings.shape_options.tangent_speed = -1.25;
        settings.shape_options.custom_color = [17,31,42,59];
        settings.save(root.path())?;
        let selected = ShapeSurfaceMaterial2D::from_project(root.path(), true)?;
        assert_eq!(selected, settings.shape_definition().surface_material());
        assert_eq!(ShapeSurfaceMaterial2D::from_project(root.path(), false)?, factory);
        let mut world = settings.create_world()?;
        let body = world.create_default_body()?;
        let shape = world.create_default_shape(body, PhysicsGeometry2D::circle(Vec2::ZERO, 1.)?)?;
        assert_eq!(world.shape_surface_material(shape)?, selected);
        Ok(())
    }
    #[test]
    fn shape_definition_selects_factory_or_saved_fields() -> Result<()> {
        let root = tempfile::tempdir()?;
        let mut project = PhysicsDefaults2D::default();
        project.shape_density = 7.;
        project.shape_hit_events = true;
        project.shape_options.is_trigger = true;
        project.shape_options.start_mass_update = false;
        project.shape_options.rolling_resistance = 0.25;
        project.shape_options.mover_push_limit = 42.;
        project.shape_options.contact_filter.group_index = -4;
        project.save(root.path())?;
        let saved = PhysicsShapeDefinition2D::from_project(root.path(), true)?;
        assert_eq!(saved, project.shape_definition());
        let factory = PhysicsShapeDefinition2D::from_project(root.path(), false)?;
        assert_eq!(factory.density, 1.);
        assert!(factory.options.start_mass_update && factory.options.mover_clip_velocity);
        assert!(!factory.hit_events && !factory.options.is_trigger);
        assert_eq!(factory.options.mover_push_limit, 1_000_000.);
        assert_eq!(factory.options.rolling_resistance, 0.);
        assert_eq!(factory.options.contact_filter.group_index, 0);
        let mut world = project.create_world()?;
        let body = world.create_defined_body(PhysicsBodyDefinition2D {
            body: Rigidbody2D::default(), ..Default::default()
        })?;
        project.create_shape(&mut world, body, PhysicsGeometry2D::circle(Vec2::ZERO, 1.)?)?;
        assert_eq!(world.body_mass_configuration(body)?.mass, 0.);
        world.apply_mass_from_shapes(body)?;
        assert!((world.body_mass_configuration(body)?.mass - 7. * std::f32::consts::PI).abs() < 1e-5);
        Ok(())
    }
    #[test]
    fn body_definition_uses_selected_settings_and_reads_legacy_files() -> Result<()> {
        let root = tempfile::tempdir()?;
        let file = root.path().join(PhysicsDefaults2D::FILE_NAME);
        std::fs::write(&file, "(angular_velocity:3.0)")?;
        let legacy = PhysicsBodyDefinition2D::from_project(root.path(), true)?;
        assert_eq!(legacy.angular_velocity, 3.);
        assert!(legacy.integration.contact_recycling_allowed);
        assert!(legacy.enabled && legacy.awake && legacy.sleeping_allowed);
        let mut project = PhysicsDefaults2D::default();
        project.body.body_type = super::super::BodyType2D::Kinematic;
        project.body_pose = PhysicsPose2D {
            position: Vec2::new(3., 5.),
            radians: 0.3,
        };
        project.body_integration.linear_damping = 7.;
        project.body_integration.angular_damping = 2.;
        project.body_integration.fast_collisions_allowed = true;
        project.body_integration.fast_rotation_allowed = true;
        project.body_integration.contact_recycling_allowed = false;
        project.body_integration.world_drawing = false;
        project.body_integration.constraints.position_y = true;
        project.body_enabled = false;
        project.body_awake = false;
        project.body_sleeping_allowed = false;
        project.body_transform_write_mode = SceneTransformWriteMode2D::Custom;
        project.body_sleep_threshold = 2.;
        project.body_collision_threshold = 0.25;
        project.save(root.path())?;
        let saved = PhysicsBodyDefinition2D::from_project(root.path(), true)?;
        assert_eq!(saved.body.body_type, project.body.body_type);
        assert_eq!(saved.pose, project.body_pose);
        assert_eq!(saved.integration, project.body_integration);
        assert_eq!(
            saved.transform_write_mode,
            project.body_transform_write_mode
        );
        assert_eq!(
            (saved.sleep_threshold, saved.collision_threshold),
            (2., 0.25)
        );
        assert!(!saved.enabled && !saved.awake && !saved.sleeping_allowed);
        let mut world = project.create_world()?;
        let body = world.create_default_body()?;
        assert!(!world.body_enabled(body)?);
        assert_eq!(world.pose(body)?.position, saved.pose.position);
        std::fs::write(&file, "invalid settings")?;
        assert!(PhysicsBodyDefinition2D::from_project(root.path(), true).is_err());
        let factory = PhysicsBodyDefinition2D::from_project(root.path(), false)?;
        assert_eq!(factory.body.body_type, super::super::BodyType2D::Static);
        assert_eq!(factory.integration, BodyIntegration2D::default());
        assert_eq!(factory.pose, PhysicsPose2D::default());
        Ok(())
    }

    #[test]
    fn factory_and_saved_values_create_distinct_physics_objects() -> Result<()> {
        let root = tempfile::tempdir()?;
        let project = PhysicsDefaults2D {
            gravity: Vec2::X,
            angular_velocity: 3.,
            shape_density: 2.,
            shape_hit_events: true,
            chain_loop: false,
            joints: [(
                JointKind::Distance,
                Joint2D {
                    distance: 4.,
                    ..Default::default()
                },
            )]
            .into(),
            ..Default::default()
        };
        project.save(root.path())?;
        for use_settings in [false, true] {
            let settings = PhysicsDefaults2D::from_project(root.path(), use_settings)?;
            let mut world = settings.create_world()?;
            let b = settings.create_body(&mut world, Default::default())?;
            assert_eq!(world.surface_material(b)?, Some(settings.surface));
            let j = settings.create_joint(&mut world, b, None, JointKind::Distance)?;
            assert_eq!(
                world.joint(j)?.1.distance,
                if use_settings { 4. } else { 1. }
            );
            let s =
                settings.create_shape(&mut world, b, PhysicsGeometry2D::circle(Vec2::ZERO, 1.)?)?;
            let c = settings.create_chain(&mut world, b, vec![-Vec2::X, Vec2::ZERO, Vec2::X, Vec2::ONE, Vec2::Y])?;
            assert_eq!(
                world.gravity(),
                if use_settings {
                    Vec2::X
                } else {
                    Vec2::new(0., -9.81)
                }
            );
            assert_eq!(world.velocity(b)?.1, if use_settings { 3. } else { 0. });
            assert_eq!(world.density(s)?, if use_settings { 2. } else { 1. });
            assert_eq!(world.shape_event_flags(s)?.hit, use_settings);
            assert_eq!(
                world.chain_segments(c)?.len(),
                if use_settings { 2 } else { 5 }
            );
        }
        Ok(())
    }
}
