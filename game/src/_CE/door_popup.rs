//! Отклик двери: Content.Shared/_CE/Door/CP14DoorInteractionPopupComponent.cs и
//! CP14SharedDoorInteractionPopupSystem.cs, KingdomDream @ bb84097c31a1bab3c6d1712fb9aab865ca1e56c4.
//! Нет пока: клиентского предсказания; сообщение и звук исходят с сервера.

use astrocore_audio::{AudioWorldExt, SoundSpecifier};
use astrocore_ecs::{EventWorldExt, GameTime, RegistryWorldExt};
use bevy_ecs::{component::Component, entity::Entity, world::World};
use serde::{Deserialize, Serialize};

use crate::{
    Side,
    examine::loc,
    interaction::ActivateInWorld,
    lock::Lock,
    popups::{PopupType, PopupWorldExt},
};

#[derive(Component, Clone, Debug, Deserialize, Serialize)]
#[serde(default, rename_all = "camelCase")]
struct DoorInteractionPopup {
    interact_delay: f64,
    interact_string: String,
    interact_sound: Option<SoundSpecifier>,
    #[serde(skip)]
    last_interact_time: f64,
}

impl Default for DoorInteractionPopup {
    fn default() -> Self {
        Self {
            interact_delay: 1.0,
            interact_string: "entity-storage-component-locked-message".into(),
            interact_sound: None,
            last_interact_time: 0.0,
        }
    }
}

pub(crate) fn install(world: &mut World, side: Side) {
    world.register_data_component_as::<DoorInteractionPopup>("CEDoorInteractionPopup");
    if side.is_server() {
        world.subscribe::<DoorInteractionPopup, ActivateInWorld>(on_activate);
    }
}

fn on_activate(world: &mut World, target: Entity, event: &mut ActivateInWorld) {
    if world.get::<Lock>(target).is_some_and(|lock| !lock.locked) {
        return;
    }
    let now = world
        .get_resource::<GameTime>()
        .map_or(0.0, |time| time.cur_time().as_secs_f64());
    let Some(mut component) = world.get_mut::<DoorInteractionPopup>(target) else {
        return;
    };
    if now < component.last_interact_time + component.interact_delay {
        return;
    }
    let key = component.interact_string.clone();
    component.last_interact_time = now;
    let text = loc(world, &key, &[]);
    // Door is the popup anchor, not its recipient; this dispatch runs on the server.
    world.popup_entity_for(&text, target, event.user, PopupType::Small);
    play_sound(world, target);
}

pub(super) fn play_sound(world: &mut World, target: Entity) {
    let sound = world
        .get::<DoorInteractionPopup>(target)
        .and_then(|component| component.interact_sound.clone());
    if let Some(sound) = sound {
        world.play_entity(&sound, target, None);
    }
}
