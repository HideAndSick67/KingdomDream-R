//! Подбор профиля и износ отмычки: CELockpickComponent.cs и CESharedLockKeySystem,
//! KingdomDream @ bb84097c31a1bab3c6d1712fb9aab865ca1e56c4.
//! Опыт вора начисляется отдельно, через CEThiefLockpickEvent.

use astrocore_audio::{AudioParams, AudioWorldExt, SoundSpecifier};
use astrocore_ecs::{EventWorldExt, LifecycleWorldExt, RegistryWorldExt};
use astrocore_loc::{EntityNameWorldExt, LocArg};
use bevy_ecs::{component::Component, entity::Entity, world::World};
use serde::{Deserialize, Serialize};

use crate::{
    Side,
    ce::thief::{self, PickResult, ThiefLockpick},
    do_after::{DoAfterArgs, DoAfterDone, DoAfterWorldExt},
    examine::loc,
    lock::{self, Lock},
    popups::{PopupType, PopupWorldExt},
    verbs::{GetVerbs, Verb, VerbKind},
};

use super::ShapedLock;

const MAX_HEIGHT: i32 = 2;

#[derive(Component, Clone, Debug, Deserialize, Serialize)]
#[serde(default, rename_all = "camelCase")]
struct Lockpick {
    health: i32,
    hack_time: f64,
    success_sound: SoundSpecifier,
    fail_sound: SoundSpecifier,
}

impl Default for Lockpick {
    fn default() -> Self {
        let params = AudioParams {
            volume: 0.5,
            variation: Some(0.05),
            ..Default::default()
        };
        Self {
            health: 10,
            hack_time: 1.0,
            success_sound: SoundSpecifier::path("/Audio/_CE/Effects/lockpick_use.ogg")
                .with_params(params),
            fail_sound: SoundSpecifier::path("/Audio/_CE/Effects/lockpick_fail.ogg")
                .with_params(params),
        }
    }
}

#[derive(Clone)]
struct TryPin(i32);

pub(super) fn install(world: &mut World, side: Side) {
    world.register_data_component_as::<Lockpick>("CELockpick");
    if side.is_server() {
        world.subscribe::<Lockpick, GetVerbs>(add_verbs);
        world.subscribe::<ShapedLock, DoAfterDone<TryPin>>(finish);
        world.subscribe::<ShapedLock, ThiefLockpick>(thief::award_lockpick);
    }
}

fn add_verbs(world: &mut World, pick: Entity, event: &mut GetVerbs) {
    if event.kind != VerbKind::Utility || !event.can_access || !event.can_interact {
        return;
    }
    let (target, user) = (event.target, event.user);
    if !lock::is_locked(world, target)
        || world.get::<ShapedLock>(target).is_none_or(|lock| lock.shape.is_empty())
    {
        return;
    }
    let title = loc(world, "ce-lock-verb-lock-pick-use-text", &[]);
    let category = loc(world, "ce-lock-verb-category", &[]);
    for height in (-MAX_HEIGHT..=MAX_HEIGHT).rev() {
        let mut verb = Verb::new(VerbKind::Utility, format!("{title} {height}"), move |world| {
            let Some(tool) = world.get::<Lockpick>(pick).filter(|tool| tool.health > 0) else {
                return;
            };
            let mut args =
                DoAfterArgs::new(user, tool.hack_time, Some(target), Some(pick), Some(target));
            args.break_on_move = true;
            args.break_on_damage = true;
            args.need_hand = true;
            world.try_start_do_after(args, TryPin(height));
        });
        verb.category = Some(category.clone());
        verb.priority = height;
        verb.close_menu = Some(false);
        event.verbs.push(verb);
    }
}

fn finish(world: &mut World, target: Entity, event: &mut DoAfterDone<TryPin>) {
    if event.cancelled || event.handled || world.get::<Lock>(target).is_none() {
        return;
    }
    let Some(pick) = event.used else {
        return;
    };
    let Some(tool) = world.get::<Lockpick>(pick).filter(|tool| tool.health > 0).cloned() else {
        return;
    };
    let (matched, completed, progress, total) = {
        let Some(mut state) = world.get_mut::<ShapedLock>(target) else {
            return;
        };
        let index = usize::try_from(state.lock_pick_status).unwrap_or(0);
        let Some(&expected) = state.shape.get(index) else {
            state.lock_pick_status = 0;
            return;
        };
        let matched = event.event.0 == expected;
        let next = index + 1;
        let completed = matched && next == state.shape.len();
        state.lock_pick_status = if matched && !completed { next as i32 } else { 0 };
        (matched, completed, next, state.shape.len())
    };
    event.handled = true;
    let result = if completed {
        PickResult::OpenedProfile
    } else if matched {
        PickResult::CorrectPin
    } else {
        PickResult::FailedPin
    };
    if matched {
        world.play_entity(&tool.success_sound, target, None);
        if completed {
            let (changed, label) = if lock::is_locked(world, target) {
                (lock::try_unlock(world, target, event.user), "ce-lock-unlock")
            } else {
                (lock::try_lock(world, target, event.user), "ce-lock-lock")
            };
            if changed {
                notice(world, label, target, event.user);
            }
        } else {
            let text = loc(world, "ce-lock-lock-pick-success", &[]);
            world.popup_entity_for(
                &format!("{text} ({progress}/{total})"),
                target,
                event.user,
                PopupType::Small,
            );
        }
    } else {
        let broken = if let Some(mut tool) = world.get_mut::<Lockpick>(pick) {
            tool.health -= 1;
            tool.health == 0
        } else {
            false
        };
        world.play_entity(&tool.fail_sound, target, None);
        let label = if broken {
            world.queue_delete(pick);
            "ce-lock-lock-pick-failed-break"
        } else {
            "ce-lock-lock-pick-failed"
        };
        notice(world, label, target, event.user);
    }
    world.raise_and_broadcast(target, &mut ThiefLockpick { user: event.user, result });
}

fn notice(world: &mut World, label: &str, target: Entity, user: Entity) {
    let name = LocArg::from(world.entity_name(target));
    let text = loc(world, label, &[("lock", name)]);
    world.popup_entity_for(&text, target, user, PopupType::Small);
}
