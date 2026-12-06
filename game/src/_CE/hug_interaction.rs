//! Объятие с пустой рукой: Content.Shared/Interaction/InteractionPopupSystem.cs
//! и Resources/Prototypes/_CE/Entities/Mobs/Species/base.yml,
//! KingdomDream @ bb84097c31a1bab3c6d1712fb9aab865ca1e56c4.
//! Перенесён только настроенный в КД сценарий. Нет пока: блокировки по сну,
//! клиентского предсказания и подстановки скрытой личности вместо имени.

use astrocore_audio::{AudioWorldExt, SoundSpecifier};
use astrocore_ecs::{EventWorldExt, GameTime, RegistryWorldExt};
use astrocore_loc::EntityNameWorldExt;
use bevy_ecs::{component::Component, entity::Entity, world::World};
use serde::{Deserialize, Serialize};

use crate::{
    Side,
    examine::loc,
    interaction::InteractHand,
    mobs::{MobState, MobStateWorldExt},
    popups::{PopupType, PopupWorldExt},
};

const INTERACT_DELAY: f64 = 1.0;

#[derive(Component, Clone, Debug, Default, Deserialize, Serialize)]
struct CeHugInteraction {
    #[serde(skip)]
    last_interaction: f64,
}

fn can_hug(event: &InteractHand, state: Option<MobState>) -> bool {
    !event.handled && event.user != event.target && state.is_none_or(|state| state == MobState::Alive)
}

fn on_interact(world: &mut World, target: Entity, event: &mut InteractHand) {
    if !can_hug(event, world.mob_state(target)) {
        return;
    }
    // В оригинале обработка клика гасит дальнейшее действие даже во время задержки.
    event.handled = true;
    let now = world.resource::<GameTime>().cur_time().as_secs_f64();
    let Some(mut hug) = world.get_mut::<CeHugInteraction>(target) else {
        return;
    };
    if now < hug.last_interaction + INTERACT_DELAY {
        return;
    }
    hug.last_interaction = now;

    let name = world.entity_name(target);
    let actor = world.entity_name(event.user);
    let own = loc(world, "hugging-success-generic", &[("target", name.clone().into())]);
    let others = loc(
        world,
        "hugging-success-generic-others",
        &[("user", actor.into()), ("target", name.into())],
    );
    world.popup_entity_for(&own, target, event.user, PopupType::Small);
    world.popup_entity_split("", &others, target, event.user, PopupType::Small);
    world.play_entity(&SoundSpecifier::path("/Audio/Effects/thudswoosh.ogg"), target, None);
}

pub(crate) fn install(world: &mut World, side: Side) {
    world.register_data_component_as::<CeHugInteraction>("CEHugInteraction");
    if side.is_server() {
        world.subscribe::<CeHugInteraction, InteractHand>(on_interact);
    }
}

#[cfg(test)]
mod tests;
