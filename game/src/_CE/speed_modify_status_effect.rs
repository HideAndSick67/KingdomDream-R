//! Множители ходьбы и бега на время статус-эффекта.
//! Референс: `Content.Shared/_CE/StatusEffect/SpeedModify/CESpeedModifyStatusEffect{Component,System}.cs`
//! в KingdomDream @ bb84097c31a1bab3c6d1712fb9aab865ca1e56c4.
//! Нет пока: клиентского предсказания жизненного цикла статус-эффектов.

use astrocore_ecs::{EventWorldExt, RegistryWorldExt};
use bevy_ecs::component::Component;
use bevy_ecs::world::World;
use serde::{Deserialize, Serialize};

use crate::Side;
use crate::movement_speed::{RefreshMovementSpeedModifiers, refresh_movement_speed_modifiers};
use crate::status_effect::{
    StatusEffectApplied, StatusEffectRelayed, StatusEffectRemoved, relay_event,
};

fn one() -> f32 {
    1.0
}

#[derive(Component, Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct SpeedModifyStatusEffect {
    #[serde(default = "one")]
    pub sprint: f32,
    #[serde(default = "one")]
    pub walk: f32,
}

pub(crate) fn install(world: &mut World, side: Side) {
    world.register_data_component_as::<SpeedModifyStatusEffect>("CESpeedModifyStatusEffect");
    if !side.is_server() {
        return;
    }

    relay_event::<RefreshMovementSpeedModifiers>(world);
    world.subscribe::<SpeedModifyStatusEffect, StatusEffectApplied>(|world, _, event| {
        refresh_movement_speed_modifiers(world, event.target);
    });
    world.subscribe::<SpeedModifyStatusEffect, StatusEffectRemoved>(|world, _, event| {
        refresh_movement_speed_modifiers(world, event.target);
    });
    world.subscribe::<SpeedModifyStatusEffect, StatusEffectRelayed<RefreshMovementSpeedModifiers>>(
        |world, effect, event| {
            if let Some(speed) = world.get::<SpeedModifyStatusEffect>(effect) {
                event.args.modify_speed(speed.walk, speed.sprint);
            }
        },
    );
}
