use std::{
    any::{Any, TypeId},
    cell::RefCell,
    collections::{BTreeMap, BTreeSet, HashMap, HashSet, VecDeque},
    ops::{Deref, DerefMut},
    rc::Rc,
};

/// Bounded storage for reusable game objects. Moving a value into the pool
/// transfers ownership; dropping or clearing the pool drops its idle values.
pub struct ObjectPool<T, Create, Reset> {
    idle: Vec<T>,
    first: Option<T>,
    acquired: Option<Box<dyn FnMut(&mut T)>>,
    destroy: Option<Box<dyn FnMut(T)>>,
    max_idle: usize,
    create: Create,
    reset: Reset,
}

impl<T, Create: FnMut() -> T, Reset: FnMut(&mut T)> ObjectPool<T, Create, Reset> {
    pub fn new(max_idle: usize, create: Create, reset: Reset) -> Self {
        Self {
            idle: Vec::new(),
            first: None,
            acquired: None,
            destroy: None,
            max_idle,
            create,
            reset,
        }
    }
    pub fn with_callbacks(
        mut self,
        acquired: impl FnMut(&mut T) + 'static,
        destroy: impl FnMut(T) + 'static,
    ) -> Self {
        self.acquired = Some(Box::new(acquired));
        self.destroy = Some(Box::new(destroy));
        self
    }
    pub fn get(&mut self) -> T {
        let mut item = self
            .first
            .take()
            .or_else(|| self.idle.pop())
            .unwrap_or_else(&mut self.create);
        if let Some(action) = &mut self.acquired {
            action(&mut item);
        }
        item
    }
    pub fn release(&mut self, mut value: T) {
        (self.reset)(&mut value);
        if self.idle_count() < self.max_idle {
            if self.first.is_none() {
                self.first = Some(value);
            } else {
                self.idle.push(value);
            }
        } else if let Some(destroy) = &mut self.destroy {
            destroy(value);
        }
    }
    pub fn clear(&mut self) {
        if let Some(destroy) = &mut self.destroy {
            for item in self.idle.drain(..).chain(self.first.take()) {
                destroy(item);
            }
        } else {
            self.first = None;
            self.idle.clear();
        }
    }
    pub fn idle_count(&self) -> usize {
        self.idle.len() + usize::from(self.first.is_some())
    }
}

/// A checked-out value returns to its originating pool at the end of its scope.
pub struct Pooled<T, Create: FnMut() -> T, Reset: FnMut(&mut T)> {
    pool: Rc<RefCell<ObjectPool<T, Create, Reset>>>,
    value: Option<T>,
}
impl<T, C: FnMut() -> T, R: FnMut(&mut T)> Pooled<T, C, R> {
    pub fn get(pool: &Rc<RefCell<ObjectPool<T, C, R>>>) -> Self {
        let value = pool.borrow_mut().get();
        Self {
            pool: pool.clone(),
            value: Some(value),
        }
    }
}
impl<T, C: FnMut() -> T, R: FnMut(&mut T)> Deref for Pooled<T, C, R> {
    type Target = T;
    fn deref(&self) -> &T {
        self.value.as_ref().unwrap()
    }
}
impl<T, C: FnMut() -> T, R: FnMut(&mut T)> DerefMut for Pooled<T, C, R> {
    fn deref_mut(&mut self) -> &mut T {
        self.value.as_mut().unwrap()
    }
}
impl<T, C: FnMut() -> T, R: FnMut(&mut T)> Drop for Pooled<T, C, R> {
    fn drop(&mut self) {
        if let Some(value) = self.value.take() {
            self.pool.borrow_mut().release(value);
        }
    }
}
/// Collections may implement this trait to participate in the thread's shared typed pool.
pub trait PoolCollection: Default + 'static {
    fn clear_for_reuse(&mut self);
}
macro_rules! collection {
    ($collection:ident<$($param:ident),+>) => {
        impl<$($param: 'static),+> PoolCollection for $collection<$($param),+> {
            fn clear_for_reuse(&mut self) { self.clear(); }
        }
    };
}
collection!(Vec<T>);
collection!(VecDeque<T>);
collection!(HashMap<K,V>);
collection!(HashSet<T>);
collection!(BTreeMap<K,V>);
collection!(BTreeSet<T>);

pub type CollectionPool<T> = ObjectPool<T, fn() -> T, fn(&mut T)>;
thread_local! {
    static COLLECTIONS: RefCell<HashMap<TypeId, Box<dyn Any>>> = RefCell::new(HashMap::new());
}
pub fn collection_pool<T: PoolCollection>() -> Rc<RefCell<CollectionPool<T>>> {
    COLLECTIONS.with(|all| {
        let mut all = all.borrow_mut();
        let entry = all.entry(TypeId::of::<T>()).or_insert_with(|| {
            let pool: CollectionPool<T> = ObjectPool::new(10_000, T::default, T::clear_for_reuse);
            Box::new(Rc::new(RefCell::new(pool)))
        });
        entry
            .downcast_ref::<Rc<RefCell<CollectionPool<T>>>>()
            .unwrap()
            .clone()
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn scopes_share_collection_storage_and_destroy_overflow() {
        let p = collection_pool::<Vec<u64>>();
        let mut a = Pooled::get(&p);
        a.push(123);
        let ptr = a.as_ptr();
        let b = Pooled::get(&p);
        drop(a);
        drop(b);
        let c = Pooled::get(&collection_pool::<Vec<u64>>());
        assert!(c.is_empty());
        assert_eq!(c.as_ptr(), ptr);
        let destroyed = Rc::new(RefCell::new(Vec::new()));
        let log = destroyed.clone();
        let mut pool = ObjectPool::new(1, || 0, |v| *v += 1)
            .with_callbacks(|v| *v += 2, move |v| log.borrow_mut().push(v));
        let v = pool.get();
        pool.release(v);
        pool.release(5);
        pool.clear();
        assert_eq!(*destroyed.borrow(), [6, 3]);
    }
    #[test]
    fn reuses_cleared_buffers_and_limits_residency() {
        let mut pool = ObjectPool::new(1, Vec::<u8>::new, Vec::clear);
        let mut buf = pool.get();
        buf.extend([1, 2, 3]);
        let ptr = buf.as_ptr();
        pool.release(buf);
        pool.release(vec![4]);
        assert_eq!(pool.idle_count(), 1);
        let buf = pool.get();
        assert!(buf.is_empty());
        assert_eq!(ptr, buf.as_ptr());
        pool.release(buf);
        pool.clear();
        assert_eq!(pool.idle_count(), 0);
    }
}
