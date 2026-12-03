//! UseKeyOnLock и AfterInteract из CESharedLockKeySystem(.Interactions).cs,
//! KingdomDream @ bb84097c31a1bab3c6d1712fb9aab865ca1e56c4.
//! Нет пока: осмотра бородки и встраивания замка.

use astrocore_ecs::EventWorldExt;
use bevy_ecs::{entity::Entity, world::World};

use crate::{
    doors::{self, Door, DoorState},
    examine::loc,
    interaction::AfterInteract,
    lock::{self, Lock},
    popups::{PopupType, PopupWorldExt},
    storage::Storage,
};

use super::{Key, KeyRing, ShapedLock, UniversalKey};

fn lock_target(world: &World, event: &AfterInteract) -> Option<Entity> {
    if event.handled || !event.can_reach {
        return None;
    }
    let target = event.target?;
    (world.get::<Lock>(target).is_some() && world.get::<ShapedLock>(target).is_some())
        .then_some(target)
}

fn notify(world: &mut World, key: &str, target: Entity, user: Entity) {
    let text = loc(world, key, &[]);
    world.popup_entity_for(&text, target, user, PopupType::Small);
}

fn apply(world: &mut World, user: Entity, target: Entity, key: Entity) {
    if world.get::<Door>(target).is_some_and(|door| door.state == DoorState::Open)
        && !doors::try_close(world, target, Some(user))
    {
        return;
    }
    let (Some(lock_shape), Some(key_shape)) = (
        world.get::<ShapedLock>(target).map(|c| c.shape.clone()),
        world.get::<Key>(key).map(|c| c.shape.clone()),
    ) else {
        return;
    };
    if key_shape != lock_shape {
        if lock_shape.is_empty() || world.get::<UniversalKey>(key).is_none() {
            notify(world, "ce-lock-key-no-fit", target, user);
            return;
        }
        if let Some(mut data) = world.get_mut::<Key>(key) {
            data.shape = lock_shape;
        }
        notify(world, "ce-lock-key-transforming", key, user);
    }
    if lock::is_locked(world, target) {
        lock::try_unlock(world, target, user);
    } else {
        lock::try_lock(world, target, user);
    }
}

pub(super) fn install(world: &mut World) {
    world.subscribe::<Key, AfterInteract>(|world, key, event| {
        let Some(target) = lock_target(world, event) else {
            return;
        };
        event.handled = true;
        apply(world, event.user, target, key);
    });
    world.subscribe::<KeyRing, AfterInteract>(|world, ring, event| {
        let Some(target) = lock_target(world, event) else {
            return;
        };
        let (Some(storage), Some(lock)) =
            (world.get::<Storage>(ring), world.get::<ShapedLock>(target))
        else {
            return;
        };
        let key = storage.stored_items.keys().copied().find(|&candidate| {
            world.get::<Key>(candidate).is_some_and(|key| key.shape == lock.shape)
        });
        event.handled = true;
        if let Some(key) = key {
            apply(world, event.user, target, key);
        } else {
            notify(world, "ce-lock-key-no-fit", target, event.user);
        }
    });
}
