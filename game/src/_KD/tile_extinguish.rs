//! Тушение напольной водой: Content.Server/Tiles/TileEntityEffect{Component,System}.cs,
//! Content.Shared/EntityEffects/Effects/Atmos/ExtinguishEntityEffectSystem.cs и
//! Content.Server/Atmos/EntitySystems/FlammableSystem.cs,
//! KingdomDream @ bb84097c31a1bab3c6d1712fb9aab865ca1e56c4.
//! Использует StepTrigger и Flammable. Нет пока: произвольные эффекты TileEntityEffect.

use astrocore_ecs::{EventWorldExt, RegistryWorldExt};
use bevy_ecs::{component::Component, world::World};
use serde::{Deserialize, Serialize};

use crate::{
    Side,
    flammable::{adjust_fire_stacks, try_extinguish},
    step_trigger::{StepTriggerAttempt, StepTriggeredOff},
};

fn default_adjustment() -> f32 {
    -1.5
}

#[derive(Component, Debug, Clone, Copy, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
struct KDTileExtinguish {
    #[serde(default = "default_adjustment")]
    fire_stacks_adjustment: f32,
}

fn on_step(world: &mut World, tile: bevy_ecs::entity::Entity, event: &mut StepTriggeredOff) {
    let Some(config) = world.get::<KDTileExtinguish>(tile).copied() else {
        return;
    };

    // Таков порядок ExtinguishEvent в оригинале: сначала тушение, затем поправка стаков.
    try_extinguish(world, event.tripper);
    adjust_fire_stacks(world, event.tripper, config.fire_stacks_adjustment, false);
}

pub(super) fn install(world: &mut World, side: Side) {
    world.register_data_component::<KDTileExtinguish>();
    if side.is_server() {
        world.subscribe::<KDTileExtinguish, StepTriggerAttempt>(|_, _, event| {
            event.continues = true;
        });
        // Для исходного stepOn=false это событие приходит при наступании, не при сходе.
        world.subscribe::<KDTileExtinguish, StepTriggeredOff>(on_step);
    }
}

#[cfg(test)]
mod tests;
