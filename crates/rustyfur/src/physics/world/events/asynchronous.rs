use super::*;
use std::sync::{Arc, Condvar, Mutex, RwLock, RwLockReadGuard, RwLockWriteGuard};

/// An owned argument list can outlive the simulation or drawing call that produced it.
pub enum OwnedWorldEvent2D {
    BeforeStep(f32),
    AfterStep(f32),
    DefinitionChanged,
    DrawResults(draw::PhysicsDraw2D),
}
impl WorldEvent2D<'_> {
    pub fn to_owned_event(&self) -> OwnedWorldEvent2D {
        match self {
            Self::BeforeStep(dt) => OwnedWorldEvent2D::BeforeStep(*dt),
            Self::AfterStep(dt) => OwnedWorldEvent2D::AfterStep(*dt),
            Self::DefinitionChanged => OwnedWorldEvent2D::DefinitionChanged,
            Self::DrawResults(draw) => OwnedWorldEvent2D::DrawResults((**draw).clone()),
        }
    }
}
#[derive(Clone, Default)]
pub struct SharedPhysicsWorld2D(Arc<RwLock<PhysicsWorld2D>>);
impl From<PhysicsWorld2D> for SharedPhysicsWorld2D {
    fn from(world: PhysicsWorld2D) -> Self {
        Self(Arc::new(RwLock::new(world)))
    }
}
impl SharedPhysicsWorld2D {
    pub fn read(&self) -> Result<RwLockReadGuard<'_, PhysicsWorld2D>> {
        self.0
            .read()
            .map_err(|_| anyhow::anyhow!("Physics world lock was poisoned"))
    }
    pub fn write(&self) -> Result<RwLockWriteGuard<'_, PhysicsWorld2D>> {
        self.0
            .write()
            .map_err(|_| anyhow::anyhow!("Physics world lock was poisoned"))
    }
    /// Run a delegate on a worker, then call completion with its caller-supplied state.
    /// Release any world guard before waiting for a handler which accesses the world.
    pub fn begin_invoke<S: Send + Sync + 'static>(
        &self,
        mut event: OwnedWorldEvent2D,
        state: Arc<S>,
        handler: impl FnOnce(&Self, &mut OwnedWorldEvent2D) -> Result<()> + Send + 'static,
        complete: impl FnOnce(&PendingWorldEvent2D<S>) + Send + 'static,
    ) -> Result<PendingWorldEvent2D<S>> {
        let world = self.clone();
        let job = PendingWorldEvent2D {
            state,
            result: Arc::new((Mutex::new(Outcome::Pending), Condvar::new())),
        };
        let task = PendingWorldEvent2D {
            state: job.state.clone(),
            result: job.result.clone(),
        };
        std::thread::Builder::new()
            .name("physics-event".into())
            .spawn(move || {
                let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                    handler(&world, &mut event)
                }));
                let result = result
                    .map_err(|_| anyhow::anyhow!("Physics event handler panicked"))
                    .and_then(|result| result)
                    .map(|()| event);
                *task.result.0.lock().unwrap() = Outcome::Done(Some(result));
                task.result.1.notify_all();
                complete(&task);
            })?;
        Ok(job)
    }
}
pub struct PendingWorldEvent2D<S> {
    pub state: Arc<S>,
    result: Arc<(Mutex<Outcome>, Condvar)>,
}
enum Outcome {
    Pending,
    Done(Option<Result<OwnedWorldEvent2D>>),
}
impl<S> PendingWorldEvent2D<S> {
    pub fn is_finished(&self) -> bool {
        matches!(*self.result.0.lock().unwrap(), Outcome::Done(_))
    }
    /// Wait for completion. A drawing handler's changes are returned in DrawResults.
    pub fn end_invoke(&self) -> Result<OwnedWorldEvent2D> {
        let mut outcome = self
            .result
            .1
            .wait_while(self.result.0.lock().unwrap(), |v| {
                matches!(v, Outcome::Pending)
            })
            .unwrap();
        let Outcome::Done(result) = &mut *outcome else {
            unreachable!()
        };
        result
            .take()
            .ok_or_else(|| anyhow::anyhow!("Event result already consumed"))?
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn asynchronous_delegate_uses_live_world_returns_modified_draw_and_completes_on_error()
    -> Result<()> {
        let world = SharedPhysicsWorld2D::default();
        world.write()?.set_gravity(Vec2::X)?;
        let (send, recv) = std::sync::mpsc::channel();
        let state = Arc::new(42u32);
        let event = OwnedWorldEvent2D::DrawResults(Default::default());
        let job = world.begin_invoke(
            event,
            state.clone(),
            |world, event| {
                let gravity = world.read()?.gravity();
                if let OwnedWorldEvent2D::DrawResults(draw) = event {
                    draw.line(Vec2::ZERO, gravity, Default::default())?;
                }
                Ok(())
            },
            |_| {},
        )?;
        let OwnedWorldEvent2D::DrawResults(draw) = job.end_invoke()? else {
            panic!("Expected draw results")
        };
        assert_eq!(draw.lines()[0].points, [Vec2::ZERO, Vec2::X]);
        let job = world.begin_invoke(
            OwnedWorldEvent2D::AfterStep(0.1),
            state.clone(),
            |_, _| anyhow::bail!("handler failed"),
            move |job| {
                send.send((*job.state, job.end_invoke().err().unwrap().to_string()))
                    .unwrap()
            },
        )?;
        assert_eq!(recv.recv()?, (42, "handler failed".to_owned()));
        assert!(job.end_invoke().is_err());
        Ok(())
    }
}
