//! Зарядная платформа по Content.Server/_CE/Power/CEPowerSystem.Charger.cs
//! и CEChargingPlatformComponent.cs (KingdomDream @ bb84097c31a1bab3c6d1712fb9aab865ca1e56c4).
//! Как в исходнике, нужна энергия, а data-флаг Active самим циклом не читается.

use std::time::Duration;

use astrocore_ecs::{EntityUnpaused, EventWorldExt, GameTime, GameWorldExt, Paused, RegistryWorldExt, Update};
use bevy_ecs::{component::Component, entity::Entity, query::Without, world::World};
use serde::{Deserialize, Serialize};

use crate::{
    Side,
    battery::change_charge,
    placeable::ItemPlacer,
    power::{Battery, is_powered},
    power_cell::battery_in_slot,
};

#[derive(Component, Debug, Clone, Copy, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
struct CEChargingPlatform {
    charge: f32,
    #[serde(deserialize_with = "crate::signal_timer::seconds")]
    frequency: f64,
    #[serde(skip)]
    next_charge: Duration,
}

impl Default for CEChargingPlatform {
    fn default() -> Self {
        Self {
            charge: 1.0,
            frequency: 0.5,
            next_charge: Duration::ZERO,
        }
    }
}

fn update(world: &mut World) {
    let now = world.resource::<GameTime>().cur_time();
    let mut query = world.query_filtered::<(Entity, &CEChargingPlatform, &ItemPlacer), Without<Paused>>();
    let due: Vec<_> = query.iter(world)
        .filter(|(platform, state, _)| state.next_charge <= now && is_powered(world, *platform))
        .map(|(entity, state, placer)| (*state, entity, placer.placed_entities.iter().copied().collect::<Vec<_>>()))
        .collect();
    for (state, platform, placed) in due {
        let Ok(interval) = Duration::try_from_secs_f64(state.frequency) else {
            continue;
        };
        if let Some(mut charger) = world.get_mut::<CEChargingPlatform>(platform) {
            charger.next_charge = now.saturating_add(interval);
        }
        if placed.is_empty() || !state.charge.is_finite() {
            continue;
        }
        // Незаряжаемые предметы тоже занимают долю общего импульса.
        let portion = state.charge / placed.len() as f32;
        for item in placed {
            let battery = battery_in_slot(world, item)
                .or_else(|| world.get::<Battery>(item).map(|_| item));
            if let Some(battery) = battery {
                change_charge(world, battery, portion);
            }
        }
    }
}

pub(crate) fn install(world: &mut World, side: Side) {
    world.register_data_component::<CEChargingPlatform>();
    if side.is_server() {
        world.subscribe::<CEChargingPlatform, EntityUnpaused>(|world, entity, event| {
            if let Some(mut platform) = world.get_mut::<CEChargingPlatform>(entity) {
                platform.next_charge = platform.next_charge.saturating_add(event.paused_for);
            }
        });
        world.add_game_systems(Update, update);
    }
}

#[cfg(test)]
#[path = "charger_tests.rs"]
mod tests;
