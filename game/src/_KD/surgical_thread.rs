//! Content.{Shared,Server}/_KD/Surgery/{KDSurgicalThreadComponent,KDSurgeryDoAfterEvents,KDSurgerySystem}.cs,
//! KingdomDream @ bb84097c31a1bab3c6d1712fb9aab865ca1e56c4.
//! Игровая нить закрывает открытые раны после действия; списание только при успехе.
//! Нет пока: пришивания и сращивания конечностей; для них нужна модель связей частей тела.

use astrocore_audio::{AudioWorldExt, SoundSpecifier};
use astrocore_ecs::{EventWorldExt, LifecycleWorldExt, RegistryWorldExt};
use astrocore_net::NetRegistryWorldExt;
use bevy_ecs::{component::Component, entity::Entity, world::World};
use serde::{Deserialize, Serialize};

use crate::{
    Side,
    ce::skill_points::CeSkillStorage,
    do_after::{AttemptFrequency, DoAfterArgs, DoAfterAttempt, DoAfterDone, DoAfterWorldExt},
    examine::{Examined, loc},
    hands::HandsWorldExt,
    interaction::{AfterInteract, UseInHand},
    popups::{PopupType, PopupWorldExt},
    wounds::{Wounds, has_bleeding_wounds, try_suture_bleeding},
};

const ALCHEMY_VISION: &str = "AlchemyVision";
const BEGIN_SOUND: &str = "/Audio/Items/Medical/brutepack_begin.ogg";
const END_SOUND: &str = "/Audio/Items/Medical/brutepack_end.ogg";

#[derive(Component, Clone, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(default, rename_all = "camelCase")]
struct SurgicalThread {
    uses_remaining: i32,
}

impl Default for SurgicalThread {
    fn default() -> Self { Self { uses_remaining: 5 } }
}

#[derive(Clone, Copy, Debug)]
struct Suture;

fn has_alchemy_vision(world: &World, user: Entity) -> bool {
    world.get::<CeSkillStorage>(user).is_some_and(|skills| {
        skills.learned_skills.iter().any(|skill| skill == ALCHEMY_VISION)
    })
}

fn popup(world: &mut World, key: &str, at: Entity, user: Entity) {
    let message = loc(world, key, &[]);
    world.popup_entity_for(&message, at, user, PopupType::Small);
}

fn can_spend(world: &mut World, needle: Entity, user: Entity) -> bool {
    let Some(thread) = world.get::<SurgicalThread>(needle) else { return false; };
    if thread.uses_remaining > 0 { return true; }
    popup(world, "kd-surgery-thread-used-up", user, user);
    false
}

fn start(world: &mut World, needle: Entity, user: Entity, patient: Entity) -> bool {
    if world.get::<Wounds>(patient).is_none() || world.hand_holding(user, needle).is_none() {
        return false;
    }
    if !can_spend(world, needle, user) { return false; }
    if !has_alchemy_vision(world, user) {
        popup(world, "kd-surgery-cannot", user, user);
        return false;
    }
    if !has_bleeding_wounds(world, patient) {
        popup(world, "kd-surgery-no-bleeding", patient, user);
        return false;
    }

    let mut args = DoAfterArgs::new(user, 2.0, Some(patient), Some(needle), Some(needle));
    args.need_hand = true;
    args.break_on_move = true;
    args.break_on_damage = false;
    args.break_on_drop_item = true;
    args.break_on_hand_change = true;
    // DoAfter отслеживает предмет активной руки, поэтому дополнительно проверяем именно нить.
    args.attempt_frequency = AttemptFrequency::EveryTick;
    if !world.try_start_do_after(args, Suture).ok() { return false; }
    world.play_entity(&SoundSpecifier::path(BEGIN_SOUND), patient, None);
    true
}

fn complete(world: &mut World, needle: Entity, event: &mut DoAfterDone<Suture>) {
    if event.handled || event.cancelled || event.used != Some(needle) { return; }
    let Some(patient) = event.target.filter(|target| world.get::<Wounds>(*target).is_some()) else { return; };
    let user = event.user;
    if world.hand_holding(user, needle).is_none() || !can_spend(world, needle, user) { return; }
    if !has_alchemy_vision(world, user) {
        popup(world, "kd-surgery-cannot", user, user);
        return;
    }
    if !try_suture_bleeding(world, patient) { return; }

    world.play_entity(&SoundSpecifier::path(END_SOUND), patient, None);
    popup(world, "kd-surgery-sutured", patient, user);
    if let Some(mut thread) = world.get_mut::<SurgicalThread>(needle) {
        thread.uses_remaining = thread.uses_remaining.saturating_sub(1);
        if thread.uses_remaining <= 0 {
            popup(world, "kd-surgery-thread-used-up", user, user);
            world.queue_delete(needle);
        }
    }
    event.handled = true;
}

pub(super) fn install(world: &mut World, side: Side) {
    world.register_data_component_as::<SurgicalThread>("KDSurgicalThread");
    world.register_net_serde::<SurgicalThread>();
    if !side.is_server() { return; }
    world.subscribe::<SurgicalThread, AfterInteract>(|world, needle, event| {
        if !event.handled && event.can_reach && let Some(patient) = event.target {
            event.handled = start(world, needle, event.user, patient);
        }
    });
    world.subscribe::<SurgicalThread, UseInHand>(|world, needle, event| {
        if !event.handled {
            event.handled = start(world, needle, event.user, event.user);
        }
    });
    world.subscribe::<SurgicalThread, Examined>(|world, needle, event| {
        if event.is_in_details_range && let Some(thread) = world.get::<SurgicalThread>(needle) {
            event.push_markup(loc(world, "kd-surgery-thread-uses", &[("uses", thread.uses_remaining.into())]), 0);
        }
    });
    world.subscribe::<SurgicalThread, DoAfterAttempt<Suture>>(|world, needle, event| {
        event.cancelled |= world.hand_holding(event.user, needle).is_none();
    });
    world.subscribe::<SurgicalThread, DoAfterDone<Suture>>(complete);
}

#[cfg(test)]
mod tests;
