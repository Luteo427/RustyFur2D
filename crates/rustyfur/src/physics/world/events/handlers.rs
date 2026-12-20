use super::*;
use draw::elements::{DrawElementBuffers2D, DrawTransform2D, LineElement2D};
use std::sync::Arc;

#[derive(Clone)]
pub struct WorldDefinitionChangeEventHandler2D(Arc<dyn Fn(&PhysicsWorld2D) + Send + Sync>);
impl WorldDefinitionChangeEventHandler2D {
    pub fn new(f: impl Fn(&PhysicsWorld2D) + Send + Sync + 'static) -> Self {
        Self(Arc::new(f))
    }
    pub fn invoke(&self, w: &PhysicsWorld2D) {
        (self.0)(w)
    }
}
#[derive(Clone)]
pub struct WorldDrawResultsEventHandler2D(
    Arc<dyn Fn(&PhysicsWorld2D, &mut DrawElementBuffers2D) + Send + Sync>,
);
impl WorldDrawResultsEventHandler2D {
    pub fn new(
        f: impl Fn(&PhysicsWorld2D, &mut DrawElementBuffers2D) + Send + Sync + 'static,
    ) -> Self {
        Self(Arc::new(f))
    }
    pub fn invoke(&self, w: &PhysicsWorld2D, records: &mut DrawElementBuffers2D) {
        (self.0)(w, records)
    }
}

/// Runtime settings supported by the RustyFur2D world solver.
#[derive(Clone, Copy, Debug, PartialEq,serde::Serialize,serde::Deserialize)]
#[serde(default)]
pub struct PhysicsWorldDefinition2D {
    pub options: definition::WorldOptions2D,
    pub gravity: Vec2,
    pub continuous_allowed: bool,
    pub contact_filter_policy: mask::ContactFilterPolicy2D,
    pub auto_body_update_callbacks: bool,
    pub auto_contact_callbacks: bool,
    pub auto_trigger_callbacks: bool,
    pub contact_filter_callbacks: bool,
    pub pre_solve_callbacks: bool,
    pub auto_joint_threshold_callbacks: bool,
}
impl PhysicsWorld2D {
    pub(super) fn reserve_event(&mut self) -> WorldSubscription2D {
        let slot = self.observers.next;
        self.observers.next = slot.checked_add(1).expect("exhausted world subscriptions");
        WorldSubscription2D {
            world: self.id,
            slot,
        }
    }
    pub fn subscribe_definition_change(
        &mut self,
        handler: WorldDefinitionChangeEventHandler2D,
    ) -> WorldSubscription2D {
        let key = self.reserve_event();
        self.observers.definitions.insert(key.slot, handler);
        key
    }
    pub fn subscribe_draw_results(
        &mut self,
        handler: WorldDrawResultsEventHandler2D,
    ) -> WorldSubscription2D {
        let key = self.reserve_event();
        self.observers.draws.insert(key.slot, handler);
        key
    }
    pub fn definition(&self) -> PhysicsWorldDefinition2D {
        PhysicsWorldDefinition2D {
            options: definition::WorldOptions2D { contact_recycle_distance:self.contact_recycle_distance(), ..self.options },
            gravity: self.gravity,
            continuous_allowed: self.continuous_allowed,
            contact_filter_policy: self.contact_filter_policy,
            auto_body_update_callbacks: self.auto_body_update_callbacks,
            auto_contact_callbacks: self.auto_contact_callbacks,
            auto_trigger_callbacks: self.auto_trigger_callbacks,
            contact_filter_callbacks: self.contact_filter_callbacks,
            pre_solve_callbacks: self.pre_solve_callbacks,
            auto_joint_threshold_callbacks: self.auto_joint_threshold_callbacks,
        }
    }
    /// An assignment is an event even when the previous settings were identical.
    pub fn set_definition(&mut self, d: PhysicsWorldDefinition2D) -> Result<()> {
        ensure!(d.gravity.is_finite(), "Invalid world gravity");
        let mut d=d;
        d.options=d.options.normalized()?;
        // Capacity is an allocation hint on creation, not a mutable world property.
        d.options.capacity=Default::default();
        let plane=d.options.plane()?;
        self.set_contact_recycle_distance(d.options.contact_recycle_distance)?;
        self.set_simulation_type(d.options.simulation_type);
        self.set_transform_tween_mode(d.options.transform_tween_mode);
        self.set_scene_transform_write_mode(d.options.transform_write_mode);
        self.set_transform_write_plane(plane);
        self.set_draw_axes(d.options.transform_plane);
        if !d.options.sleeping_allowed {
            for (_,state) in self.world.query_mut::<&mut BodySleep2D>() {state.wake();}
        }
        self.options=d.options;
        self.gravity = d.gravity;
        self.continuous_allowed = d.continuous_allowed;
        self.contact_filter_policy = d.contact_filter_policy;
        self.auto_body_update_callbacks = d.auto_body_update_callbacks;
        self.auto_contact_callbacks = d.auto_contact_callbacks;
        self.auto_trigger_callbacks = d.auto_trigger_callbacks;
        self.contact_filter_callbacks = d.contact_filter_callbacks;
        self.pre_solve_callbacks = d.pre_solve_callbacks;
        self.auto_joint_threshold_callbacks = d.auto_joint_threshold_callbacks;
        for handler in self.observers.definitions.values() {
            handler.invoke(self);
        }
        self.emit(WorldEvent2D::DefinitionChanged);
        Ok(())
    }
    /// Call subscribers with a single mutable frame. The caller retains the final records.
    pub fn dispatch_draw_results(&self, records: &mut DrawElementBuffers2D) {
        for handler in self.observers.draws.values() {
            handler.invoke(self, records);
        }
    }
    pub fn draw_world_with_elements(
        &self,
        segments: usize,
        style: draw::DrawStyle2D,
        mut records: DrawElementBuffers2D,
    ) -> Result<draw::PhysicsDraw2D> {
        let fill = draw::DrawFillOptions2D {
            outline: true,
            ..Default::default()
        };
        let mut result = draw::PhysicsDraw2D::default();
        for body in self.bodies() {
            if self
                .world
                .get::<&BodyIntegration2D>(body.entity)
                .is_ok_and(|settings| !settings.world_drawing)
            {
                continue;
            }
            let pose = self.pose(body)?;
            for shape in self.shapes(body)? {
                if self.shape_world_drawing(shape)? {
                    // Preserve large contours without internal fan edges on the ordinary path.
                    if self.observers.draws.is_empty() {
                        self.draw_shape(shape, &mut result, segments, style)?;
                        continue;
                    }
                    records.push(
                        &self.fixture(shape)?.geometry,
                        pose,
                        self.element_depth,
                        style.color,
                        fill,
                    )?;
                }
            }
        }
        let mut joints = draw::PhysicsDraw2D::default();
        for joint in self.joints() {
            if let Some(definition) = joint.definition(self)? {
                if definition.settings().world_drawing {
                    joint.draw(self, &mut records, Default::default())?;
                }
            } else {
                self.draw_joint(joint, &mut joints, style)?;
            }
        }
        for line in joints.lines() {
            for pair in line.points.windows(2) {
                let delta = pair[1] - pair[0];
                records.lines.push(LineElement2D {
                    transform: DrawTransform2D {
                        position: ((pair[0] + pair[1]) * 0.5).to_array(),
                        direction: delta.normalize_or_zero().to_array(),
                    },
                    length: delta.length(),
                    color: line.color,
                    depth: self.element_depth,
                });
            }
        }
        self.dispatch_draw_results(&mut records);
        result.append_elements(&records, segments, style.width)?;
        self.emit(WorldEvent2D::DrawResults(&result));
        Ok(result)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Mutex;
    #[test]
    fn assignment_notifies_once_even_for_identical_definitions() -> Result<()> {
        let mut w = PhysicsWorld2D::new();
        let seen = Arc::new(Mutex::new(Vec::new()));
        let log = seen.clone();
        let handler = WorldDefinitionChangeEventHandler2D::new(move |w| {
            log.lock().unwrap().push(w.definition())
        });
        let token = w.subscribe_definition_change(handler.clone());
        w.set_gravity(Vec2::X)?;
        let mut def = w.definition();
        def.gravity = Vec2::Y;
        def.continuous_allowed = false;
        w.set_definition(def)?;
        w.set_definition(def)?;
        assert!(
            w.set_definition(PhysicsWorldDefinition2D {
                gravity: Vec2::NAN,
                ..def
            })
            .is_err()
        );
        assert_eq!(w.definition(), def);
        assert!(!PhysicsWorld2D::new().unsubscribe(token));
        assert!(w.unsubscribe(token));
        w.set_definition(def)?;
        handler.invoke(&w);
        assert_eq!(*seen.lock().unwrap(), [def; 3]);
        Ok(())
    }
    #[test]
    fn mutable_draw_records_reach_later_handlers_and_renderer() -> Result<()> {
        let mut w = PhysicsWorld2D::new();
        let body = w.create_body(Default::default(), Default::default())?;
        w.create_shape(
            body,
            geometry::PhysicsGeometry2D::circle(Vec2::ZERO, 1.)?,
            1.,
        )?;
        let a = w.subscribe_draw_results(WorldDrawResultsEventHandler2D::new(move |world, r| {
            assert!(world.pose(body).is_ok());
            assert_eq!(r.circles.len(), 1);
            r.circles[0].radius = 2.;
        }));
        let b = w.subscribe_draw_results(WorldDrawResultsEventHandler2D::new(|_, r| {
            assert_eq!(r.circles[0].radius, 2.);
            r.circles[0].color = [0.; 4];
        }));
        let result = w.draw_world(16, Default::default())?;
        assert_eq!(result.lines()[0].color, [0.; 4]);
        assert!(
            result.lines()[0]
                .points
                .iter()
                .all(|v| (v.length() - 2.).abs() < 1e-5)
        );
        assert!(w.unsubscribe(a) && w.unsubscribe(b));
        assert!(!w.unsubscribe(b));
        assert_ne!(
            w.draw_world(16, Default::default())?.lines()[0].color,
            [0.; 4]
        );
        Ok(())
    }
}
