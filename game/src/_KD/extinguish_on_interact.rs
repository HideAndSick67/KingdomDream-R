//! Тушение действием: Content.Shared/Atmos/Components/ExtinguishOnInteractComponent.cs и
//! Content.Server/Atmos/EntitySystems/FlammableSystem.cs,
//! KingdomDream @ bb84097c31a1bab3c6d1712fb9aab865ca1e56c4.
//! Только прототипы КД. Правила таймера ExpendableLight не меняются.

use astrocore_audio::{AudioWorldExt, SoundSpecifier};
use astrocore_ecs::{EventWorldExt, RegistryWorldExt};
use bevy_ecs::{component::Component, entity::Entity, world::World};
use serde::{Deserialize, Serialize};

use crate::{
    Side,
    examine::loc,
    flammable::{Flammable, adjust_fire_stacks},
    interaction::ActivateInWorld,
    popups::{PopupType, PopupWorldExt},
    random::random,
    use_delay::{DEFAULT_ID, try_reset_delay},
};

#[derive(Component, Clone, Debug, Deserialize, Serialize)]
#[serde(default, rename_all = "camelCase")]
struct ExtinguishOnInteract {
    extinguish_attempt_sound: Option<SoundSpecifier>,
    probability: f32,
    stack_delta: f32,
    extinguish_failed: String,
}

impl Default for ExtinguishOnInteract {
    fn default() -> Self {
        Self {
            extinguish_attempt_sound: Some(SoundSpecifier::path("/Audio/Items/candle_blowing.ogg")),
            probability: 0.9,
            stack_delta: -5.0,
            extinguish_failed: "candle-extinguish-failed".into(),
        }
    }
}

fn activate(world: &mut World, entity: Entity, event: &mut ActivateInWorld) {
    if event.handled
        || !event.complex
        || world.get::<Flammable>(entity).is_none_or(|fire| !fire.on_fire)
    {
        return;
    }
    let Some(config) = world.get::<ExtinguishOnInteract>(entity).cloned() else {
        return;
    };

    // Считается обработанным даже при отсутствии UseDelay или в течение задержки.
    event.handled = true;
    if !try_reset_delay(world, entity, true, DEFAULT_ID) {
        return;
    }
    if let Some(sound) = config.extinguish_attempt_sound {
        world.play_entity(&sound, entity, None);
    }
    if random(world).prob(config.probability) {
        adjust_fire_stacks(world, entity, config.stack_delta, false);
    } else {
        let message = loc(world, &config.extinguish_failed, &[]);
        world.popup_entity(&message, entity, PopupType::Small);
    }
}

pub(super) fn install(world: &mut World, side: Side) {
    world.register_data_component_as::<ExtinguishOnInteract>("KDExtinguishOnInteract");
    if side.is_server() {
        world.subscribe::<ExtinguishOnInteract, ActivateInWorld>(activate);
    }
}

#[cfg(test)]
mod tests;
