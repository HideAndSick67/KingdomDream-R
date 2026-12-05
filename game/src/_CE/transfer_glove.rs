//! Content.Shared/_CE/Power/{CESharedPowerSystem.TransferGlove,Components/CEEnergyTransferGloveComponent}.cs
//! и Content.Client/_CE/Power/CEClientPowerSystem.cs, KingdomDream @ bb84097c31a1bab3c6d1712fb9aab865ca1e56c4.
//! Нет пока: клиентского предсказания и цветной строки над руками.
//! Поля толчка есть в исходном компоненте, но его обработчик их не использует.

use astrocore_audio::{AudioWorldExt, SoundSpecifier};
use astrocore_ecs::{EventWorldExt, RegistryWorldExt};
use astrocore_loc::LocArg;
use astrocore_map::{SpawnWorldExt, TransformWorldExt};
use astrocore_net::NetRegistryWorldExt;
use bevy_ecs::{component::Component, entity::Entity, world::World};
use serde::{Deserialize, Serialize};

use crate::{
    Side,
    battery::change_charge,
    examine::{Examined, loc},
    interaction::{AfterInteract, UseInHand},
    popups::{PopupType, PopupWorldExt},
    power::Battery,
    power_cell::battery_in_slot,
    use_delay::{DEFAULT_ID, is_delayed, try_reset_delay},
};

#[derive(Component, Clone, Debug, Deserialize, Serialize)]
#[serde(default, rename_all = "camelCase")]
struct CEEnergyTransferGlove {
    transfer_amount: f32,
    consume_mode: bool,
    use_sound: SoundSpecifier,
    consume_mode_sound: SoundSpecifier,
    transfer_mode_sound: SoundSpecifier,
    vfx: String,
}

impl Default for CEEnergyTransferGlove {
    fn default() -> Self {
        Self {
            transfer_amount: 5.0,
            consume_mode: true,
            use_sound: SoundSpecifier::collection("sparks"),
            consume_mode_sound: SoundSpecifier::path("/Audio/Items/flashlight_on.ogg"),
            transfer_mode_sound: SoundSpecifier::path("/Audio/Items/flashlight_off.ogg"),
            vfx: "CEOverchargeSmallVFX".to_owned(),
        }
    }
}

fn transfer(world: &mut World, user: Entity, target: Entity, mode: &CEEnergyTransferGlove) -> bool {
    let amount = mode.transfer_amount;
    if !amount.is_finite() || amount <= 0.0 {
        return false;
    }
    // Как в KD, слот имеет приоритет даже при наличии собственной батареи цели.
    let battery = battery_in_slot(world, target)
        .or_else(|| world.get::<Battery>(target).map(|_| target));
    let (source, destination) = if mode.consume_mode {
        let Some(battery) = battery else { return false; };
        (battery, Some(user))
    } else {
        (user, battery)
    };
    let removed = -change_charge(world, source, -amount);
    if removed <= 0.0 {
        return false;
    }
    // Исходник тратит заряд и в пустую цель или в уже полный накопитель.
    if let Some(destination) = destination {
        change_charge(world, destination, removed);
    }
    true
}

fn after_interact(world: &mut World, glove: Entity, event: &mut AfterInteract) {
    let Some(target) = event.target else { return; };
    if !event.can_reach || target == event.user || is_delayed(world, glove, DEFAULT_ID) {
        return;
    }
    let Some(mode) = world.get::<CEEnergyTransferGlove>(glove).cloned() else { return; };
    try_reset_delay(world, glove, false, DEFAULT_ID);
    world.play_entity(&mode.use_sound, glove, None);
    if world.get::<Battery>(event.user).is_none() {
        let message = loc(world, "ce-energy-transfer-glove-cant-use", &[]);
        world.popup_entity_for(&message, glove, event.user, PopupType::Small);
        return;
    }
    if let Some(at) = world.coordinates(target) {
        let _ = world.spawn_attached(&mode.vfx, at);
    }
    if transfer(world, event.user, target, &mode) {
        event.handled = true;
    }
}

fn use_in_hand(world: &mut World, glove: Entity, event: &mut UseInHand) {
    if event.handled || is_delayed(world, glove, DEFAULT_ID) {
        return;
    }
    let Some(mut mode) = world.get_mut::<CEEnergyTransferGlove>(glove) else { return; };
    mode.consume_mode = !mode.consume_mode;
    let sound = if mode.consume_mode { mode.consume_mode_sound.clone() } else { mode.transfer_mode_sound.clone() };
    event.handled = true;
    world.play_entity(&sound, glove, None);
    // Общий обработчик UseInHand запустит штатную паузу этого предмета.
}

fn mode_text(world: &mut World, glove: Entity, key: &str) -> Option<String> {
    let mode_key = if world.get::<CEEnergyTransferGlove>(glove)?.consume_mode {
        "ce-energy-transfer-glove-mode-drain"
    } else {
        "ce-energy-transfer-glove-mode-transfer"
    };
    let mode = loc(world, mode_key, &[]);
    Some(loc(world, key, &[("mode", LocArg::from(mode))]))
}

#[cfg(feature = "client")]
pub(crate) fn item_status(world: &mut World, glove: Entity) -> Option<String> {
    mode_text(world, glove, "ce-energy-transfer-glove-status")
}

pub(crate) fn install(world: &mut World, side: Side) {
    world.register_data_component::<CEEnergyTransferGlove>();
    world.register_net_serde::<CEEnergyTransferGlove>();
    if side.is_server() {
        world.subscribe::<CEEnergyTransferGlove, AfterInteract>(after_interact);
        world.subscribe::<CEEnergyTransferGlove, UseInHand>(use_in_hand);
        world.subscribe::<CEEnergyTransferGlove, Examined>(|world, glove, event| {
            if let Some(text) = mode_text(world, glove, "ce-energy-transfer-glove-examine") {
                event.push_markup(text, 0);
            }
        });
    }
}

#[cfg(test)]
#[path = "transfer_glove_tests.rs"]
mod tests;
