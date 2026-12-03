//! Встраивание и осмотр из CESharedLockKeySystem.cs/.Interactions.cs,
//! KingdomDream @ bb84097c31a1bab3c6d1712fb9aab865ca1e56c4.
//! Нет пока: подбора бородки отмычкой и направленной защёлки.

use astrocore_audio::AudioWorldExt;
use astrocore_ecs::{EventWorldExt, LifecycleWorldExt};
use astrocore_loc::{EntityNameWorldExt, LocArg};
use astrocore_map::TransformWorldExt;
use bevy_ecs::{entity::Entity, world::World};

use crate::{
    do_after::{DoAfterArgs, DoAfterDone, DoAfterWorldExt},
    examine::{Examined, loc},
    interaction::AfterInteract,
    lock::Lock,
    popups::{PopupType, PopupWorldExt},
};

use super::{Key, ShapedLock};

#[derive(Clone)]
struct EmbedLock;

fn examine_shape(world: &World, item: Entity, event: &mut Examined, shape: &[i32]) {
    if world.parent(item) != Some(event.examiner) {
        return;
    }
    let header = loc(
        world,
        "ce-lock-examine-key",
        &[("item", LocArg::from(world.entity_name(item)))],
    );
    let profile = shape.iter().map(i32::to_string).collect::<Vec<_>>().join(" ");
    event.push_markup(format!("{header} ({profile})"), 0);
}

fn start(world: &mut World, item: Entity, event: &mut AfterInteract) {
    if event.handled || !event.can_reach {
        return;
    }
    let Some(target) = event.target.filter(|&target| target != item) else {
        return;
    };
    if world.get::<Lock>(target).is_none() || world.get::<ShapedLock>(target).is_none() {
        return;
    }
    let Some(part) = world.get::<ShapedLock>(item).filter(|part| part.can_embedded) else {
        return;
    };
    let delay = part.embed_delay;
    event.handled = true;

    let message = loc(
        world,
        "ce-lock-insert-start",
        &[
            ("name", LocArg::from(world.entity_name(target))),
            ("player", LocArg::from(world.entity_name(event.user))),
        ],
    );
    world.popup_entity_for(&message, item, event.user, PopupType::Small);
    let mut args = DoAfterArgs::new(event.user, delay, Some(target), Some(item), Some(target));
    args.break_on_damage = true;
    args.break_on_move = true;
    args.need_hand = true;
    world.try_start_do_after(args, EmbedLock);
}

fn finish(world: &mut World, target: Entity, event: &mut DoAfterDone<EmbedLock>) {
    if event.cancelled || event.handled || world.get::<Lock>(target).is_none() {
        return;
    }
    let Some(item) = event.used.filter(|&item| item != target) else {
        return;
    };
    let Some(part) = world.get::<ShapedLock>(item) else {
        return;
    };
    if !part.can_embedded || part.shape.is_empty() {
        return;
    }
    let shape = part.shape.clone();
    let sound = part.embed_sound.clone();
    // Снимаем признак до событий звука/удаления, чтобы другой DoAfter не взял ту же деталь.
    if let Some(mut data) = world.get_mut::<ShapedLock>(item) {
        data.can_embedded = false;
    }
    if let Some(mut lock) = world.get_mut::<ShapedLock>(target) {
        lock.shape = shape;
    }
    event.handled = true;
    let message = loc(
        world,
        "ce-lock-insert-success",
        &[("name", LocArg::from(world.entity_name(target)))],
    );
    world.popup_entity_for(&message, target, event.user, PopupType::Small);
    world.play_entity(&sound, target, None);
    world.queue_delete(item);
}

pub(super) fn install(world: &mut World) {
    world.subscribe::<Key, Examined>(|world, item, event| {
        if let Some(key) = world.get::<Key>(item) {
            examine_shape(world, item, event, &key.shape);
        }
    });
    world.subscribe::<ShapedLock, Examined>(|world, item, event| {
        if let Some(part) = world.get::<ShapedLock>(item).filter(|part| part.can_embedded) {
            examine_shape(world, item, event, &part.shape);
        }
    });
    world.subscribe::<ShapedLock, AfterInteract>(start);
    world.subscribe::<ShapedLock, DoAfterDone<EmbedLock>>(finish);
}
