use super::*;
use std::collections::BTreeMap;

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct JointThresholdEvent2D {
    pub joint: PhysicsJointHandle,
    pub force: Vec2,
    pub torque: f32,
}
/// An event copied out of a simulation step. Its callback is resolved when dispatched.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct JointThresholdTarget2D {
    pub event: JointThresholdEvent2D,
}
impl JointThresholdTarget2D {
    pub fn dispatch(self, world: &PhysicsWorld2D) -> bool {
        let Some(watch) = world.threshold_watch(self.event.joint) else { return false; };
        let Some(callback) = &watch.callback else { return false; };
        callback(world, self.event);
        true
    }
}
type Callback = Box<dyn Fn(&PhysicsWorld2D, JointThresholdEvent2D) + Send + Sync>;
struct Watch {
    joint: PhysicsJointHandle,
    threshold: f32,
    torque_limit: f32,
    callback: Option<Callback>,
}
#[derive(Default)]
pub(super) struct JointThresholds2D {
    watches: BTreeMap<u64, Watch>,
    events: Vec<JointThresholdEvent2D>,
}

impl PhysicsWorld2D {
    pub(super) fn track_joint_thresholds(&mut self, joint: PhysicsJointHandle, threshold: f32, torque_limit: f32) {
        self.thresholds.watches.insert(joint.slot, Watch { joint, threshold, torque_limit, callback: None });
    }
    /// Subscribe to non-destructive force threshold crossings measured at the end of each step.
    pub fn set_joint_threshold_callback(
        &mut self,
        joint: PhysicsJointHandle,
        force: f32,
        callback: impl Fn(&PhysicsWorld2D, JointThresholdEvent2D) + Send + Sync + 'static,
    ) -> Result<()> {
        self.set_joint_thresholds_callback(joint, force, f32::INFINITY, callback)
    }
    pub fn set_joint_thresholds_callback(
        &mut self,
        joint: PhysicsJointHandle,
        force: f32,
        torque: f32,
        callback: impl Fn(&PhysicsWorld2D, JointThresholdEvent2D) + Send + Sync + 'static,
    ) -> Result<()> {
        self.joint(joint)?;
        ensure!(force >= 0. && torque >= 0., "Invalid joint threshold");
        self.thresholds.watches.insert(
            joint.slot,
            Watch {
                joint,
                threshold: force,
                torque_limit: torque,
                callback: Some(Box::new(callback)),
            },
        );
        Ok(())
    }
    pub fn clear_joint_threshold_callback(&mut self, joint: PhysicsJointHandle) -> bool {
        joint.body.world == self.id && self.thresholds.watches.remove(&joint.slot).is_some()
    }
    pub(super) fn capture_joint_thresholds(&mut self, dt: f32) {
        let mut stale = Vec::new();
        let mut events = Vec::new();
        for (&slot, w) in &self.thresholds.watches {
            if self.joint(w.joint).is_err() {
                stale.push(slot);
                continue;
            }
            if let Some(reaction) = self.joint_reaction(w.joint) {
                let force = reaction.linear_impulse / dt;
                let torque = reaction.angular_impulse / dt;
                if force.length() > w.threshold || torque.abs() > w.torque_limit {
                    events.push(JointThresholdEvent2D {
                        joint: w.joint,
                        force,
                        torque,
                    });
                }
            }
        }
        for slot in stale {
            self.thresholds.watches.remove(&slot);
        }
        self.thresholds.events = events;
    }
    pub fn joint_threshold_events(&self) -> &[JointThresholdEvent2D] {
        &self.thresholds.events
    }
    fn threshold_watch(&self, joint: PhysicsJointHandle) -> Option<&Watch> {
        let watch = self.thresholds.watches.get(&joint.slot)?;
        (watch.joint == joint && self.joint(joint).is_ok()).then_some(watch)
    }
    fn threshold_targets(&self) -> impl Iterator<Item = JointThresholdTarget2D> + '_ {
        self.thresholds.events.iter().copied()
            .filter(|event| self.threshold_watch(event.joint).is_some_and(|watch| watch.callback.is_some()))
            .map(|event| JointThresholdTarget2D { event })
    }
    /// Independently owned event records, still readable after another simulation step.
    pub fn joint_threshold_target_snapshot(&self) -> Box<[JointThresholdTarget2D]> {
        self.threshold_targets().collect()
    }
    pub fn joint_threshold_target_snapshot_in<A: allocator_api2::alloc::Allocator>(
        &self, allocator: A,
    ) -> allocator_api2::vec::Vec<JointThresholdTarget2D, A> {
        let mut targets = allocator_api2::vec::Vec::new_in(allocator);
        targets.extend(self.threshold_targets());
        targets
    }
    pub fn joint_threshold_callback_targets(
        &self,
    ) -> impl Iterator<Item = PhysicsJointHandle> + '_ {
        self.threshold_targets().map(|target| target.event.joint)
    }
    pub fn send_joint_threshold_callbacks(&self) {
        for target in self.threshold_targets() {
            target.dispatch(self);
        }
    }
}
