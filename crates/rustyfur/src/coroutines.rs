use std::collections::BTreeMap;
pub mod behaviour;

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub struct CoroutineId(u64);

/// Returned by a coroutine after each resumption.
pub enum Yield<C> {
    NextFrame,
    FixedStep,
    Seconds(f32),
    RealSeconds(f32),
    Until(Box<dyn FnMut(&C) -> bool>),
    While(Box<dyn FnMut(&C) -> bool>),
    TimedCondition(TimedCondition<C>),
    Complete,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WaitClock {
    Scaled,
    Real,
}

pub struct TimedCondition<C> {
    predicate: Box<dyn FnMut(&C) -> bool>,
    ready_value: bool,
    remaining: f64,
    clock: WaitClock,
    on_timeout: Box<dyn FnMut(&mut C)>,
}

impl<C> Yield<C> {
    pub fn until_timeout(
        predicate: impl FnMut(&C) -> bool + 'static,
        timeout: std::time::Duration,
        clock: WaitClock,
        on_timeout: impl FnMut(&mut C) + 'static,
    ) -> Self {
        Self::condition_timeout(predicate, true, timeout, clock, on_timeout)
    }
    pub fn while_timeout(
        predicate: impl FnMut(&C) -> bool + 'static,
        timeout: std::time::Duration,
        clock: WaitClock,
        on_timeout: impl FnMut(&mut C) + 'static,
    ) -> Self {
        Self::condition_timeout(predicate, false, timeout, clock, on_timeout)
    }
    fn condition_timeout(
        predicate: impl FnMut(&C) -> bool + 'static,
        ready_value: bool,
        timeout: std::time::Duration,
        clock: WaitClock,
        on_timeout: impl FnMut(&mut C) + 'static,
    ) -> Self {
        assert!(!timeout.is_zero(), "timeout must be positive");
        Self::TimedCondition(TimedCondition {
            predicate: Box::new(predicate),
            ready_value,
            remaining: timeout.as_secs_f64(),
            clock,
            on_timeout: Box::new(on_timeout),
        })
    }
}
struct Task<C> {
    resume: Box<dyn FnMut(&mut C) -> Yield<C>>,
    waiting: Yield<C>,
}

/// Drive once from Game::update and once from Game::fixed_update.
/// Resumes tasks in submission order, at most once per matching tick.
pub struct Coroutines<C> {
    tasks: BTreeMap<CoroutineId, Task<C>>,
}
impl<C> Default for Coroutines<C> {
    fn default() -> Self {
        Self {
            tasks: BTreeMap::new(),
        }
    }
}
impl<C> Coroutines<C> {
    /// Runs immediately to the first yield. A completed routine has no live handle.
    pub fn start(
        &mut self,
        context: &mut C,
        resume: impl FnMut(&mut C) -> Yield<C> + 'static,
    ) -> Option<CoroutineId> {
        self.start_boxed(context, Box::new(resume))
    }
    fn start_boxed(
        &mut self,
        context: &mut C,
        mut resume: Box<dyn FnMut(&mut C) -> Yield<C>>,
    ) -> Option<CoroutineId> {
        let waiting = resume(context);
        if matches!(waiting, Yield::Complete) {
            return None;
        }
        static NEXT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(1);
        let id = CoroutineId(
            NEXT.try_update(
                std::sync::atomic::Ordering::Relaxed,
                std::sync::atomic::Ordering::Relaxed,
                |v| v.checked_add(1),
            )
            .expect("coroutine id exhausted"),
        );
        self.tasks.insert(id, Task { resume, waiting });
        Some(id)
    }
    pub fn stop(&mut self, id: CoroutineId) -> bool {
        self.tasks.remove(&id).is_some()
    }
    pub fn stop_all(&mut self) {
        self.tasks.clear();
    }
    pub fn is_running(&self, id: CoroutineId) -> bool {
        self.tasks.contains_key(&id)
    }
    pub fn frame(&mut self, context: &mut C, scaled_dt: f32, real_dt: f32) {
        self.tick(context, Some((scaled_dt, real_dt)));
    }
    pub fn fixed_step(&mut self, context: &mut C) {
        self.tick(context, None);
    }
    fn tick(&mut self, context: &mut C, frame: Option<(f32, f32)>) {
        fn elapsed(remaining: &mut f32, dt: f32) -> bool {
            if dt.is_finite() && dt > 0.0 {
                *remaining -= dt;
            }
            *remaining <= 0.0
        }
        self.tasks.retain(|_, task| {
            let ready = match (&mut task.waiting, frame) {
                (Yield::NextFrame, Some(_)) | (Yield::FixedStep, None) => true,
                (Yield::Seconds(t), Some((dt, _))) => elapsed(t, dt),
                (Yield::RealSeconds(t), Some((_, dt))) => elapsed(t, dt),
                (Yield::Until(predicate), Some(_)) => predicate(context),
                (Yield::While(predicate), Some(_)) => !predicate(context),
                (Yield::TimedCondition(wait), Some((scaled, real))) => {
                    let dt = match wait.clock {
                        WaitClock::Scaled => scaled,
                        WaitClock::Real => real,
                    };
                    if dt.is_finite() && dt > 0.0 {
                        wait.remaining -= f64::from(dt);
                    }
                    if wait.remaining < 0.0 {
                        (wait.on_timeout)(context);
                        true
                    } else {
                        (wait.predicate)(context) == wait.ready_value
                    }
                }
                _ => false,
            };
            if ready {
                task.waiting = (task.resume)(context);
            }
            !matches!(task.waiting, Yield::Complete)
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn routines_observe_phases_real_time_predicates_and_cancellation() {
        let mut tasks = Coroutines::default();
        let mut log = vec![];
        let id = tasks
            .start(&mut log, |log| {
                log.push(log.len());
                match log.len() {
                    1 => Yield::FixedStep,
                    2 => Yield::RealSeconds(1.0),
                    3 => Yield::Until(Box::new(|v| v.len() > 3)),
                    _ => Yield::Complete,
                }
            })
            .unwrap();
        tasks.frame(&mut log, 1.0, 1.0);
        assert_eq!(log.len(), 1);
        tasks.fixed_step(&mut log);
        tasks.frame(&mut log, 0.0, 0.5);
        assert_eq!(log.len(), 2);
        tasks.frame(&mut log, 0.0, 0.5);
        tasks.frame(&mut log, 0.0, 1.0);
        assert_eq!(log.len(), 3);
        log.push(9);
        tasks.frame(&mut log, 0.0, 0.0);
        assert!(!tasks.is_running(id));
        let id = tasks.start(&mut log, |_| Yield::NextFrame).unwrap();
        assert!(tasks.stop(id));
        tasks.frame(&mut log, 1.0, 1.0);
        assert_eq!(log.len(), 5);
    }
}

#[cfg(test)]
mod timed_tests {
    use super::*;
    use std::time::Duration;
    #[test]
    fn deadlines_use_selected_clock_and_timeout_precedes_predicate() {
        let mut tasks = Coroutines::default();
        let mut log = Vec::new();
        let mut started = false;
        tasks.start(&mut log, move |log| {
            if started {
                log.push("resumed");
                Yield::Complete
            } else {
                started = true;
                Yield::<Vec<&'static str>>::until_timeout(
                    |_| false,
                    Duration::from_secs(1),
                    WaitClock::Scaled,
                    |log| log.push("expired"),
                )
            }
        });
        tasks.frame(&mut log, 0., 10.);
        tasks.fixed_step(&mut log);
        tasks.frame(&mut log, 1., 1.);
        assert!(log.is_empty());
        tasks.frame(&mut log, 0.1, 0.);
        tasks.frame(&mut log, 1., 1.);
        assert_eq!(log, ["expired", "resumed"]);
        let mut started = false;
        tasks.start(&mut log, move |_| {
            if started {
                Yield::Complete
            } else {
                started = true;
                Yield::while_timeout(
                    |_| false,
                    Duration::from_secs(1),
                    WaitClock::Real,
                    |_| panic!("early timeout"),
                )
            }
        });
        tasks.frame(&mut log, 30., 0.25);
        assert!(tasks.tasks.is_empty());
    }
}
