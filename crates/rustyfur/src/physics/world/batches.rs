use super::*;

#[derive(Clone, Copy, Debug)]
pub struct BodyTransformEdit2D {
    pub body: PhysicsBodyHandle,
    pub position: Option<Vec2>,
    pub rotation: Option<f32>,
}
impl BodyTransformEdit2D {
    pub fn new(body: PhysicsBodyHandle) -> Self {
        Self {
            body,
            position: None,
            rotation: None,
        }
    }
}
#[derive(Clone, Copy, Debug)]
pub struct BodyVelocityEdit2D {
    pub body: PhysicsBodyHandle,
    pub linear: Option<Vec2>,
    pub angular: Option<f32>,
}
impl BodyVelocityEdit2D {
    pub fn new(body: PhysicsBodyHandle) -> Self {
        Self {
            body,
            linear: None,
            angular: None,
        }
    }
}

#[derive(Clone, Copy)]
enum Wrench2D {
    Linear(Vec2, Option<Vec2>),
    Angular(f32),
}
/// One submitted body edit. Linear and angular values each have one slot.
#[derive(Clone, Copy, Debug)]
pub struct BodyForceEdit2D {
    pub body: PhysicsBodyHandle,
    linear: Option<(Vec2, Option<Vec2>)>,
    angular: Option<f32>,
    wake: bool,
    angular_set_last: bool,
}
impl BodyForceEdit2D {
    pub fn new(body: PhysicsBodyHandle) -> Self {
        Self { body, linear: None, angular: None, wake: false, angular_set_last: false }
    }

    /// Pass a world-space application point or None for the center of mass.
    pub fn set_linear(&mut self, value: Vec2, point: Option<Vec2>, wake: bool) {
        self.linear = Some((value, point));
        self.wake = wake;
        self.angular_set_last = false;
    }

    pub fn set_angular(&mut self, value: f32, wake: bool) {
        self.angular = Some(value);
        self.wake = wake;
        self.angular_set_last = true;
    }

    pub(super) fn apply(&self, world: &mut PhysicsWorld2D, mode: ForceMode2D) -> bool {
        // In 6000.5.11f1 BatchImpulse.ApplyAngularImpulse always sets the
        // shared wake flag. A subsequent linear edit can clear it again.
        let wake = self.wake || (mode == ForceMode2D::Impulse && self.angular_set_last);
        let mut applied = false;
        if let Some((value, point)) = self.linear {
            applied |= world.force_with_wake(self.body, value, point, mode, wake).unwrap_or(false);
        }
        if let Some(value) = self.angular {
            applied |= world.torque_with_wake(self.body, value, mode, wake).unwrap_or(false);
        }
        applied
    }
}
/// Commands for one body, kept in submission order so each command's wake flag takes effect.
pub struct BodyForceBatch2D {
    pub body: PhysicsBodyHandle,
    commands: Vec<(Wrench2D, bool)>,
}
impl BodyForceBatch2D {
    pub fn new(body: PhysicsBodyHandle) -> Self {
        Self {
            body,
            commands: Vec::new(),
        }
    }
    pub fn at_point(&mut self, vector: Vec2, world_point: Vec2, wake: bool) {
        self.commands
            .push((Wrench2D::Linear(vector, Some(world_point)), wake));
    }
    pub fn at_center(&mut self, vector: Vec2, wake: bool) {
        self.commands.push((Wrench2D::Linear(vector, None), wake));
    }
    pub fn angular(&mut self, amount: f32, wake: bool) {
        self.commands.push((Wrench2D::Angular(amount), wake));
    }
}
impl PhysicsWorld2D {
    /// Applies replacement-style body edits to this world in order.
    pub fn apply_force_edits(&mut self, edits: &[BodyForceEdit2D], mode: ForceMode2D) -> usize {
        edits.iter().filter(|edit| edit.apply(self, mode)).count()
    }
    pub fn transform_edit(&self, body: PhysicsBodyHandle) -> Result<BodyTransformEdit2D> {
        let pose = self.pose(body)?;
        Ok(BodyTransformEdit2D {
            body,
            position: Some(pose.position),
            rotation: Some(pose.radians),
        })
    }
    pub fn velocity_edit(&self, body: PhysicsBodyHandle) -> Result<BodyVelocityEdit2D> {
        let (linear, angular) = self.velocity(body)?;
        Ok(BodyVelocityEdit2D {
            body,
            linear: Some(linear),
            angular: Some(angular),
        })
    }
    /// Stale handles and invalid entries are skipped; repeated body edits stay in submission order.
    pub fn apply_transform_edits(&mut self, edits: &[BodyTransformEdit2D]) -> usize {
        let mut applied = 0;
        for edit in edits {
            if edit.position.is_none() && edit.rotation.is_none() {
                continue;
            }
            let Ok(old) = self.pose(edit.body) else {
                continue;
            };
            let pose = PhysicsPose2D {
                position: edit.position.unwrap_or(old.position),
                radians: edit.rotation.unwrap_or(old.radians),
            };
            applied += usize::from(self.set_pose(edit.body, pose).is_ok());
        }
        applied
    }
    pub fn apply_velocity_edits(&mut self, edits: &[BodyVelocityEdit2D]) -> usize {
        let mut applied = 0;
        for edit in edits {
            if edit.linear.is_none() && edit.angular.is_none() {
                continue;
            }
            let Ok((linear, angular)) = self.velocity(edit.body) else {
                continue;
            };
            applied += usize::from(
                self.set_velocity(
                    edit.body,
                    edit.linear.unwrap_or(linear),
                    edit.angular.unwrap_or(angular),
                )
                .is_ok(),
            );
        }
        applied
    }
    pub fn force_with_wake(
        &mut self,
        body: PhysicsBodyHandle,
        force: Vec2,
        point: Option<Vec2>,
        mode: ForceMode2D,
        wake: bool,
    ) -> Result<bool> {
        let entity = self.entity(body)?;
        if !self.body_enabled(body)? { return Ok(false); }
        if !wake
            && self
                .world
                .get::<&BodySleep2D>(entity)
                .is_ok_and(|s| s.is_sleeping())
        {
            return Ok(false);
        }
        self.apply_force(body, force, point, mode)?;
        Ok(true)
    }
    pub fn torque_with_wake(
        &mut self,
        body: PhysicsBodyHandle,
        amount: f32,
        mode: ForceMode2D,
        wake: bool,
    ) -> Result<bool> {
        let entity = self.entity(body)?;
        if !self.body_enabled(body)? { return Ok(false); }
        if !wake
            && self
                .world
                .get::<&BodySleep2D>(entity)
                .is_ok_and(|s| s.is_sleeping())
        {
            return Ok(false);
        }
        self.apply_torque(body, amount, mode)?;
        Ok(true)
    }
    pub fn apply_batches(&mut self, batches: &[BodyForceBatch2D], mode: ForceMode2D) -> usize {
        let mut count = 0;
        for batch in batches {
            for &(command, wake) in &batch.commands {
                let applied = match command {
                    Wrench2D::Linear(f, p) => self.force_with_wake(batch.body, f, p, mode, wake),
                    Wrench2D::Angular(t) => self.torque_with_wake(batch.body, t, mode, wake),
                };
                count += usize::from(applied.unwrap_or(false));
            }
        }
        count
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn last_slot_controls_waking_for_both_components_of_a_force_edit() -> Result<()> {
        let mut world = PhysicsWorld2D::new();
        let body = world.create_body(Default::default(), Default::default())?;
        let entity = world.entity(body)?;
        for (index, expected) in [(0, true), (1, false), (2, true), (3, false)] {
            sleep_body(&mut world.world, entity)?;
            let mut edit = BodyForceEdit2D::new(body);
            let mode = if index == 3 { ForceMode2D::Force } else { ForceMode2D::Impulse };
            if index >= 2 { edit.set_linear(Vec2::X, None, index == 3); }
            edit.set_angular(3., index == 1);
            if index == 1 { edit.set_linear(Vec2::X, None, false); }
            assert_eq!(world.apply_force_edits(&[edit], mode), usize::from(expected));
            assert_eq!(world.world.get::<&BodySleep2D>(entity)?.is_sleeping(), !expected);
        }
        Ok(())
    }
    #[test]
    fn off_center_shape_rotates_around_its_center_and_impulses_use_that_lever() -> Result<()> {
        let mut world = PhysicsWorld2D::new();
        let body = world.create_body(Default::default(), Default::default())?;
        world.create_shape(body, geometry::PhysicsGeometry2D::circle(Vec2::X, 1.)?, 1.)?;
        world.apply_mass_from_shapes(body)?;
        let entity = world.entity(body)?;
        let center = world_center_of_mass(&world.world, entity)?;
        assert_eq!(center, Vec2::X);
        assert!(world.force_with_wake(body, Vec2::Y, Some(center), ForceMode2D::Impulse, true)?);
        assert_eq!(world.velocity(body)?.1, 0.);
        world.set_velocity(body, Vec2::ZERO, 1.)?;
        assert!(world
            .local_point_velocity(body, Vec2::ZERO)?
            .abs_diff_eq(-Vec2::Y, 1e-5));
        super::super::super::contacts::angular_step(&mut world.world, 0.5);
        assert!(world_center_of_mass(&world.world, entity)?.abs_diff_eq(center, 1e-5));
        assert!(world.local_point(body, center)?.abs_diff_eq(Vec2::X, 1e-5));
        Ok(())
    }
    #[test]
    fn sleeping_batches_require_wake_and_bad_values_do_not_abort_the_rest() -> Result<()> {
        let mut w = PhysicsWorld2D::new();
        let body = w.create_body(Default::default(), Default::default())?;
        let e = w.entity(body)?;
        sleep_body(&mut w.world, e)?;
        let mut batch = BodyForceBatch2D::new(body);
        batch.at_center(Vec2::Y, false);
        batch.at_center(Vec2::NAN, true);
        batch.at_center(Vec2::X, true);
        batch.at_center(Vec2::X, false);
        assert_eq!(w.apply_batches(&[batch], ForceMode2D::Impulse), 2);
        assert_eq!(w.velocity(body)?.0, Vec2::X * 2.0);
        Ok(())
    }
}
