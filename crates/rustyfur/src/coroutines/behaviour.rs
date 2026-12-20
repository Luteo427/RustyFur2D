//! One scheduler per behaviour instance. Drive it from the behaviour's frame and fixed updates.
use super::{CoroutineId, Coroutines, Yield};
use anyhow::{ensure, Result};
use std::collections::BTreeMap;
use std::rc::Rc;
type Resume<C> = Box<dyn FnMut(&mut C) -> Yield<C>>;
type RoutineFactory<C, A> = Box<dyn Fn(Option<A>) -> Resume<C>>;
type Method<C> = Rc<dyn Fn(&mut C)>;
struct Invocation<C> {
    name: String,
    method: Method<C>,
    remaining: f64,
    interval: f64,
}

/// Even revisions are active. A disable/enable pair must invalidate previous tasks even in one frame.
pub(crate) struct BehaviourLifetime(pub(crate) std::sync::Arc<std::sync::atomic::AtomicU64>);
impl BehaviourLifetime {
    pub(crate) fn transition(&self) {
        self.0.fetch_add(1, std::sync::atomic::Ordering::Release);
    }
}
struct OwnerBinding {
    lifetime: std::sync::Weak<std::sync::atomic::AtomicU64>,
    revision: u64,
}
pub struct BehaviourScheduler<C, A = ()> {
    owner: Option<OwnerBinding>,
    routines: Coroutines<C>,
    factories: BTreeMap<String, RoutineFactory<C, A>>,
    names: BTreeMap<CoroutineId, String>,
    iterator_ids: BTreeMap<CoroutineId, *const ()>,
    methods: BTreeMap<String, Method<C>>,
    invocations: Vec<Invocation<C>>,
}
impl<C, A> Default for BehaviourScheduler<C, A> {
    fn default() -> Self {
        Self {
            owner: None,
            routines: Default::default(),
            factories: Default::default(),
            names: Default::default(),
            iterator_ids: Default::default(),
            methods: Default::default(),
            invocations: Vec::new(),
        }
    }
}
impl<C, A> BehaviourScheduler<C, A> {
    /// Bind one component scheduler to its scene object, including activity inherited from parents.
    pub fn for_object(
        scenes: &mut crate::runtime_scenes::RuntimeScenes,
        object: hecs::Entity,
    ) -> Result<Self> {
        ensure!(scenes.scene_of(object).is_some(), "Unknown scene object");
        if scenes.world().get::<&BehaviourLifetime>(object).is_err() {
            let revision = u64::from(!scenes.active_in_hierarchy(object));
            scenes.world_mut().insert_one(
                object,
                BehaviourLifetime(std::sync::Arc::new(std::sync::atomic::AtomicU64::new(
                    revision,
                ))),
            )?;
        }
        let life = scenes.world().get::<&BehaviourLifetime>(object)?;
        Ok(Self {
            owner: Some(OwnerBinding {
                lifetime: std::sync::Arc::downgrade(&life.0),
                revision: life.0.load(std::sync::atomic::Ordering::Acquire),
            }),
            ..Default::default()
        })
    }
    fn sync_owner(&mut self) -> Option<bool> {
        let Some(binding) = &mut self.owner else {
            return Some(true);
        };
        let Some(life) = binding.lifetime.upgrade() else {
            self.stop_all();
            self.invocations.clear();
            return None;
        };
        let revision = life.load(std::sync::atomic::Ordering::Acquire);
        if revision != binding.revision {
            binding.revision = revision;
            self.stop_all();
        }
        Some(revision % 2 == 0)
    }
    pub fn register_method(&mut self, name: &str, method: impl Fn(&mut C) + 'static) {
        self.methods.insert(name.into(), Rc::new(method));
    }
    pub fn invoke(&mut self, name: &str, delay: f32) -> Result<()> {
        self.invoke_repeating(name, delay, 0.)
    }
    pub fn invoke_repeating(&mut self, name: &str, delay: f32, interval: f32) -> Result<()> {
        ensure!(
            delay.is_finite() && interval.is_finite() && (interval == 0. || interval > 0.00001),
            "Invalid invoke timing"
        );
        let method = self
            .methods
            .get(name)
            .ok_or_else(|| anyhow::anyhow!("Unknown method {name}"))?
            .clone();
        self.invocations.push(Invocation {
            name: name.into(),
            method,
            remaining: f64::from(delay.max(0.)),
            interval: f64::from(interval),
        });
        Ok(())
    }
    pub fn cancel_invoke(&mut self, name: Option<&str>) {
        self.invocations
            .retain(|i| name.is_some_and(|n| i.name != n));
    }
    pub fn is_invoking(&self, name: Option<&str>) -> bool {
        self.invocations
            .iter()
            .any(|i| name.is_none_or(|n| i.name == n))
    }
    pub fn register_coroutine<F>(&mut self, name: &str, factory: impl Fn(Option<A>) -> F + 'static)
    where
        F: FnMut(&mut C) -> Yield<C> + 'static,
    {
        self.factories
            .insert(name.into(), Box::new(move |arg| Box::new(factory(arg))));
    }
    pub fn start_named(
        &mut self,
        context: &mut C,
        name: &str,
        argument: Option<A>,
    ) -> Result<Option<CoroutineId>> {
        ensure!(
            self.sync_owner() == Some(true),
            "Coroutine owner is inactive"
        );
        let factory = self
            .factories
            .get(name)
            .ok_or_else(|| anyhow::anyhow!("Unknown coroutine {name}"))?;
        let id = self.routines.start_boxed(context, factory(argument));
        if let Some(id) = id {
            self.names.insert(id, name.into());
        }
        Ok(id)
    }
    pub fn start(
        &mut self,
        context: &mut C,
        routine: impl FnMut(&mut C) -> Yield<C> + 'static,
    ) -> Option<CoroutineId> {
        if self.sync_owner() != Some(true) {
            return None;
        }
        self.routines.start(context, routine)
    }
    pub fn start_iterator(
        &mut self,
        context: &mut C,
        mut iterator: impl Iterator<Item = Yield<C>> + 'static,
    ) -> Option<CoroutineId> {
        self.start(context, move |_| iterator.next().unwrap_or(Yield::Complete))
    }
    /// Retain the iterator object when callers need to stop it via that same object.
    pub fn start_shared_iterator<I: Iterator<Item = Yield<C>> + 'static>(
        &mut self,
        context: &mut C,
        iterator: Rc<std::cell::RefCell<I>>,
    ) -> Option<CoroutineId> {
        let identity = Rc::as_ptr(&iterator).cast::<()>();
        let id = self.start(context, move |_| {
            iterator.borrow_mut().next().unwrap_or(Yield::Complete)
        })?;
        self.iterator_ids.insert(id, identity);
        Some(id)
    }
    pub fn stop_iterator<I>(&mut self, iterator: &Rc<std::cell::RefCell<I>>) -> bool {
        let identity = Rc::as_ptr(iterator).cast::<()>();
        let id = self
            .iterator_ids
            .iter()
            .find_map(|(&id, &ptr)| (ptr == identity).then_some(id));
        id.is_some_and(|id| self.stop(id))
    }
    pub fn stop_named(&mut self, name: &str) -> bool {
        let first = self
            .names
            .iter()
            .find_map(|(&id, n)| (n == name).then_some(id));
        first.is_some_and(|id| self.stop(id))
    }
    pub fn stop(&mut self, id: CoroutineId) -> bool {
        self.sync_owner();
        self.names.remove(&id);
        self.iterator_ids.remove(&id);
        self.routines.stop(id)
    }
    pub fn stop_all(&mut self) {
        self.names.clear();
        self.iterator_ids.clear();
        self.routines.stop_all();
    }
    pub fn frame(&mut self, context: &mut C, scaled_dt: f32, real_dt: f32) {
        if self.sync_owner().is_none() {
            return;
        }
        let dt = if scaled_dt.is_finite() {
            f64::from(scaled_dt.max(0.))
        } else {
            0.
        };
        self.invocations.retain_mut(|i| {
            i.remaining -= dt;
            if i.remaining > 0. {
                return true;
            }
            (i.method)(context);
            if i.interval == 0. {
                return false;
            }
            // Keep the cadence across long frames, invoking at most once per update.
            i.remaining = i.interval - (-i.remaining).rem_euclid(i.interval);
            true
        });
        self.routines.frame(context, scaled_dt, real_dt);
        self.names.retain(|id, _| self.routines.is_running(*id));
        self.iterator_ids
            .retain(|id, _| self.routines.is_running(*id));
    }
    pub fn fixed_step(&mut self, context: &mut C) {
        if self.sync_owner() != Some(true) {
            return;
        }
        self.routines.fixed_step(context);
        self.names.retain(|id, _| self.routines.is_running(*id));
        self.iterator_ids
            .retain(|id, _| self.routines.is_running(*id));
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn owner_activity_cancels_between_ticks_and_destruction_expires_handles() -> Result<()> {
        use crate::{components::SceneParent, runtime_scenes::RuntimeScenes};
        let mut scenes = RuntimeScenes::default();
        scenes.create("Level");
        let parent = scenes.spawn(())?;
        let child = scenes.spawn((SceneParent(parent),))?;
        let mut tasks = BehaviourScheduler::<usize>::for_object(&mut scenes, child)?;
        let mut count = 0;
        let routine = |count: &mut usize| {
            *count += 1;
            Yield::NextFrame
        };
        let old = tasks.start(&mut count, routine).unwrap();
        scenes.set_object_active(parent, false)?;
        assert!(tasks.start(&mut count, routine).is_none());
        scenes.set_object_active(parent, true)?;
        assert!(!tasks.stop(old));
        tasks.start(&mut count, routine);
        scenes.set_object_active(parent, false)?;
        scenes.set_object_active(parent, true)?;
        tasks.frame(&mut count, 1., 1.);
        assert_eq!(count, 2);
        tasks.start(&mut count, routine);
        scenes.destroy_after(parent, 0.)?;
        scenes.finish_frame(0.)?;
        tasks.frame(&mut count, 1., 1.);
        assert_eq!(count, 3);
        Ok(())
    }
    #[test]
    fn named_calls_and_coroutines_belong_to_one_behaviour() -> Result<()> {
        let mut a = BehaviourScheduler::<Vec<i32>, i32>::default();
        let mut other = BehaviourScheduler::<Vec<i32>, i32>::default();
        a.register_method("Tick", |log| log.push(2));
        a.register_coroutine("Move", |arg| {
            let mut start = true;
            move |log: &mut Vec<i32>| {
                if std::mem::take(&mut start) {
                    log.push(arg.unwrap_or(0));
                    Yield::FixedStep
                } else {
                    log.push(3);
                    Yield::Complete
                }
            }
        });
        let mut log = vec![];
        let first = a.start_named(&mut log, "Move", Some(1))?.unwrap();
        other.start(&mut log, |_| Yield::NextFrame);
        assert!(!other.stop(first));
        a.invoke_repeating("Tick", 0.5, 0.25)?;
        a.frame(&mut log, 0., 1.);
        assert_eq!(log, [1]);
        a.frame(&mut log, 0.5, 0.5);
        a.fixed_step(&mut log);
        assert_eq!(log, [1, 2, 3]);
        assert!(!a.stop_named("Move"));
        let iter = Rc::new(std::cell::RefCell::new(
            vec![Yield::NextFrame, Yield::NextFrame].into_iter(),
        ));
        a.start_shared_iterator(&mut log, iter.clone()).unwrap();
        assert!(!other.stop_iterator(&iter));
        assert!(a.stop_iterator(&iter));
        assert!(!a.stop_iterator(&iter));
        a.stop_all();
        assert!(a.is_invoking(Some("Tick")));
        a.cancel_invoke(None);
        assert!(!a.is_invoking(None));
        Ok(())
    }
}
