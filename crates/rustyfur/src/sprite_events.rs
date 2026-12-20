use crate::assets::runtime_sprite::RuntimeSprite2D;
use crate::object_reference::JsonObjectRef;
use crate::sprite_library::SpriteLibraryBinding;
use crate::{
    assets::{SpriteTexture, TextureAsset},
    components::Sprite,
};
use anyhow::{Context, Result};
use hecs::{Entity, World};
use std::collections::BTreeMap;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Weak};

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct SpriteCallbackId(u64);
#[derive(Clone, Copy, Debug)]
pub struct SpriteChange {
    pub entity: Entity,
    pub old_uv: [f32; 4],
    pub new_uv: [f32; 4],
    pub texture_changed: bool,
    pub is_null: bool,
}

#[derive(Clone)]
enum ImageState {
    Atlas,
    Missing,
    Image(Weak<TextureAsset>),
}
impl ImageState {
    fn capture(texture: Option<&SpriteTexture>) -> Self {
        match texture {
            None => Self::Atlas,
            Some(SpriteTexture::Missing) => Self::Missing,
            Some(texture) => {
                Self::Image(Arc::downgrade(texture.image_arc().expect("loaded texture")))
            }
        }
    }
    fn same(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::Atlas, Self::Atlas) | (Self::Missing, Self::Missing) => true,
            (Self::Image(a), Self::Image(b)) => Weak::ptr_eq(a, b),
            _ => false,
        }
    }
}

pub type SpriteDelegate2D = Arc<dyn Fn(SpriteChange) + Send + Sync>;

enum Callback {
    Mutable(Box<dyn FnMut(SpriteChange) + Send + Sync>),
    Shared(SpriteDelegate2D),
}

struct Listeners {
    identity: Option<JsonObjectRef>,
    last: [f32; 4],
    texture: ImageState,
    is_null: bool,
    callbacks: BTreeMap<SpriteCallbackId, Callback>,
}

pub fn register_sprite_change(
    world: &mut World,
    entity: Entity,
    callback: impl FnMut(SpriteChange) + Send + Sync + 'static,
) -> Result<SpriteCallbackId> {
    register(world, entity, Callback::Mutable(Box::new(callback)))
}

pub fn register_sprite_delegate(
    world: &mut World,
    entity: Entity,
    callback: SpriteDelegate2D,
) -> Result<SpriteCallbackId> {
    register(world, entity, Callback::Shared(callback))
}

/// Remove every registration of this delegate on this renderer only.
pub fn unregister_sprite_delegate(
    world: &mut World,
    entity: Entity,
    callback: &SpriteDelegate2D,
) -> usize {
    let (removed, empty) = {
        let Ok(mut listeners) = world.get::<&mut Listeners>(entity) else {
            return 0;
        };
        let before = listeners.callbacks.len();
        listeners.callbacks.retain(
            |_, item| !matches!(item, Callback::Shared(other) if Arc::ptr_eq(other, callback)),
        );
        (
            before - listeners.callbacks.len(),
            listeners.callbacks.is_empty(),
        )
    };
    if empty {
        let _ = world.remove_one::<Listeners>(entity);
    }
    removed
}

fn register(world: &mut World, entity: Entity, callback: Callback) -> Result<SpriteCallbackId> {
    if world.get::<&Listeners>(entity).is_err() {
        let identity = world
            .get::<&RuntimeSprite2D>(entity)
            .ok()
            .map(|s| s.identity);
        let last = world.get::<&Sprite>(entity)?.uv;
        let texture = ImageState::capture(world.get::<&SpriteTexture>(entity).ok().as_deref());
        let is_null = world
            .get::<&SpriteLibraryBinding>(entity)
            .is_ok_and(|b| b.hidden_size.is_some());
        world.insert_one(
            entity,
            Listeners {
                identity,
                last,
                texture,
                is_null,
                callbacks: BTreeMap::new(),
            },
        )?;
    }
    let mut listeners = world.get::<&mut Listeners>(entity)?;
    static NEXT_ID: AtomicU64 = AtomicU64::new(0);
    let id = SpriteCallbackId(
        NEXT_ID
            .try_update(Ordering::Relaxed, Ordering::Relaxed, |v| v.checked_add(1))
            .ok()
            .context("Sprite callback IDs exhausted")?,
    );
    listeners.callbacks.insert(id, callback);
    Ok(id)
}
pub fn unregister_sprite_change(world: &mut World, entity: Entity, id: SpriteCallbackId) -> bool {
    let (removed, empty) = {
        let Ok(mut l) = world.get::<&mut Listeners>(entity) else {
            return false;
        };
        (l.callbacks.remove(&id).is_some(), l.callbacks.is_empty())
    };
    if empty {
        let _ = world.remove_one::<Listeners>(entity);
    }
    removed
}

impl Listeners {
    fn notify(
        &mut self,
        entity: Entity,
        sprite: &Sprite,
        texture: Option<&SpriteTexture>,
        binding: Option<&SpriteLibraryBinding>,
        runtime: Option<&RuntimeSprite2D>,
    ) {
        let next = ImageState::capture(texture);
        let texture_changed = !self.texture.same(&next);
        let is_null = binding.is_some_and(|b| b.hidden_size.is_some());
        let identity = runtime.map(|s| s.identity);
        if self.is_null == is_null
            && (is_null
                || (identity == self.identity && !texture_changed && self.last == sprite.uv))
        {
            return;
        }
        let change = SpriteChange {
            entity,
            old_uv: self.last,
            new_uv: sprite.uv,
            texture_changed,
            is_null,
        };
        self.identity = identity;
        self.last = sprite.uv;
        self.texture = next;
        self.is_null = is_null;
        for callback in self.callbacks.values_mut() {
            match callback {
                Callback::Mutable(f) => f(change),
                Callback::Shared(f) => f(change),
            }
        }
    }
}

type ObservedSprite<'a> = (
    &'a mut Listeners,
    &'a Sprite,
    Option<&'a SpriteTexture>,
    Option<&'a SpriteLibraryBinding>,
    Option<&'a RuntimeSprite2D>,
);

pub(crate) fn finish_sprite_assignment(world: &World, entity: Entity) {
    if let Ok(mut binding) = world.get::<&mut SpriteLibraryBinding>(entity) {
        binding.hidden_size = None;
    }
    dispatch_sprite_change(world, entity);
}

/// Clear the reference while retaining the renderer and its listeners.
pub fn clear_sprite(world: &mut World, entity: Entity) -> Result<()> {
    let size = world.get::<&Sprite>(entity)?.size;
    if !world.entity(entity)?.has::<SpriteLibraryBinding>() {
        world.insert_one(entity, SpriteLibraryBinding::default())?;
    }
    world
        .get::<&mut SpriteLibraryBinding>(entity)?
        .hidden_size
        .get_or_insert(size);
    world.get::<&mut Sprite>(entity)?.size = glam::Vec2::ZERO;
    if world.entity(entity)?.has::<RuntimeSprite2D>() {
        world.remove_one::<RuntimeSprite2D>(entity)?;
    }
    dispatch_sprite_change(world, entity);
    Ok(())
}

/// Deliver a completed sprite assignment before the next change to the same renderer.
pub fn dispatch_sprite_change(world: &World, entity: Entity) {
    if let Ok(mut query) = world.query_one::<ObservedSprite>(entity) {
        if let Some((listeners, sprite, texture, binding, runtime)) = query.get() {
            listeners.notify(entity, sprite, texture, binding, runtime);
        }
    }
}

/// Catch direct ECS writes after gameplay, animation and library resolution.
pub fn dispatch_sprite_changes(world: &World) {
    for (entity, (listeners, sprite, texture, binding, runtime)) in
        world.query::<ObservedSprite>().iter()
    {
        listeners.notify(entity, sprite, texture, binding, runtime);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn unity_duplicate_delegates_and_runtime_asset_identity() -> Result<()> {
        use crate::assets::runtime_sprite::SpriteCreate2D;
        use std::sync::Mutex;
        let texture = Arc::new(TextureAsset {
            width: 4,
            height: 4,
            rgba: vec![255; 64],
        });
        let settings = SpriteCreate2D::new([0, 0, 4, 4], glam::Vec2::ZERO);
        let a = RuntimeSprite2D::create(texture.clone(), settings.clone())?;
        let b = RuntimeSprite2D::create(texture, settings)?;
        let mut world = World::new();
        let e = world.spawn((Sprite::solid(glam::Vec2::ONE, [1.; 4]),));
        let trace = Arc::new(Mutex::new(String::new()));
        let delegate = |letter: char| -> SpriteDelegate2D {
            let trace = trace.clone();
            Arc::new(move |_| trace.lock().unwrap().push(letter))
        };
        let f = delegate('F');
        for callback in [f.clone(), delegate('G'), f.clone()] {
            register_sprite_delegate(&mut world, e, callback)?;
        }
        for asset in [&a, &a.clone(), &b] {
            asset.attach(&mut world, e)?;
            trace.lock().unwrap().push('|');
        }
        assert_eq!(unregister_sprite_delegate(&mut world, e, &f), 2);
        clear_sprite(&mut world, e)?;
        trace.lock().unwrap().push('|');
        clear_sprite(&mut world, e)?;
        assert_eq!(*trace.lock().unwrap(), "FGF||FGF|G|");
        a.attach(&mut world, e)?;
        dispatch_sprite_changes(&world);
        assert_eq!(*trace.lock().unwrap(), "FGF||FGF|G|G");
        Ok(())
    }
    #[test]
    fn callbacks_observe_replacement_and_unregister() -> Result<()> {
        use std::sync::atomic::{AtomicUsize, Ordering};
        let count = Arc::new(AtomicUsize::new(0));
        let captured = count.clone();
        let mut w = World::new();
        let e = w.spawn((Sprite::solid(glam::Vec2::ONE, [1.; 4]),));
        let id = register_sprite_change(&mut w, e, move |c| {
            assert!(c.texture_changed);
            captured.fetch_add(1, Ordering::Relaxed);
        })?;
        w.insert_one(e, SpriteTexture::Missing)?;
        dispatch_sprite_changes(&w);
        dispatch_sprite_changes(&w);
        assert!(unregister_sprite_change(&mut w, e, id));
        w.remove_one::<SpriteTexture>(e)?;
        dispatch_sprite_changes(&w);
        assert_eq!(count.load(Ordering::Relaxed), 1);
        let current = register_sprite_change(&mut w, e, |_| {})?;
        assert!(!unregister_sprite_change(&mut w, e, id));
        assert!(unregister_sprite_change(&mut w, e, current));
        Ok(())
    }
}
