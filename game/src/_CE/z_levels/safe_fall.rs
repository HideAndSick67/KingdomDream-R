//! Амулет страховки: отменяет попытку провала и накладывает статус воздушной опоры.
//! Источник: Content.Shared/_CE/SafeFall/{CESafeFallClothingComponent,CESafeFallClothingSystem}.cs
//! @ bb84097c31a1bab3c6d1712fb9aab865ca1e56c4.
//! Нет пока: предсказания на клиенте и подключения исходных прототипов предмета и эффекта.

use std::time::Duration;

use astrocore_ecs::{EventWorldExt, LifecycleWorldExt, RegistryWorldExt};
use astrocore_loc::EntityNameWorldExt;
use astrocore_map::TransformWorldExt;
use bevy_ecs::{component::Component, entity::Entity, world::World};
use serde::{Deserialize, Serialize};

use crate::{
    Side, examine::loc, popups::{PopupType, PopupWorldExt},
    status_effect::try_set_status_effect_duration, stun::try_knockdown,
};

use super::chasm::ChasmAttempt;

#[derive(Component, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
struct SafeFallClothing {
    status_effect: String,
    duration: f64,
    stun_duration: f64,
}

impl Default for SafeFallClothing {
    fn default() -> Self {
        Self { status_effect: "CEStatusEffectAirCaught".into(), duration: 15.0, stun_duration: 1.0 }
    }
}

fn on_fall(world: &mut World, item: Entity, event: &mut ChasmAttempt) {
    if event.cancelled {
        return;
    }
    let Some(config) = world.get::<SafeFallClothing>(item) else { return; };
    // В КД попытка отменяется даже если наложить эффект не удалось.
    event.cancelled = true;
    let Ok(duration) = Duration::try_from_secs_f64(config.duration) else { return; };
    let stun = Duration::try_from_secs_f64(config.stun_duration).ok();
    let effect = config.status_effect.clone();
    if try_set_status_effect_duration(world, event.faller, &effect, Some(duration), None).is_none() {
        return;
    }
    let item_name = world.entity_name(item);
    world.queue_delete(item);
    if let Some(at) = world.map_coordinates(event.faller) {
        let popup = loc(world, "ce-zlevels-safe-fall-amulet-crack", &[("name", item_name.into())]);
        world.popup_coordinates_for(&popup, at, event.faller, PopupType::MediumCaution);
    }
    if let Some(stun) = stun {
        try_knockdown(world, event.faller, Some(stun), true, true, true, false);
    }
}

pub(super) fn install(world: &mut World, side: Side) {
    world.register_data_component_as::<SafeFallClothing>("CESafeFallClothing");
    if side.is_server() {
        // ChasmAttempt уже пересылается носимой экипировке попыткой провала за край сети.
        world.subscribe::<SafeFallClothing, ChasmAttempt>(on_fall);
    }
}
