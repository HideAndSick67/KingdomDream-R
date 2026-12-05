//! Электрический нагрев предметов на платформе: Content.Server/_CE/Temperature/
//! CETemperatureSystem.cs и CEEntityHeaterComponent.cs,
//! KingdomDream @ bb84097c31a1bab3c6d1712fb9aab865ca1e56c4.

use std::time::Duration;

use astrocore_ecs::{EntityUnpaused, EventWorldExt, GameTime, GameWorldExt, Paused, RegistryWorldExt, Update};
use astrocore_light::PointLight;
use bevy_ecs::{component::Component, entity::Entity, query::Without, world::World};
use serde::{Deserialize, Serialize};

use crate::{
    Side, ambient_sound::set_ambience, kd::solution_heat, placeable::ItemPlacer,
    power::{PowerChanged, is_powered}, temperature::change_heat,
};

#[derive(Component, Debug, Clone, Copy, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
struct CEEntityHeater {
    power: f32,
    #[serde(deserialize_with = "crate::signal_timer::seconds")]
    frequency: f64,
    #[serde(skip)]
    next_heat: Duration,
}

impl Default for CEEntityHeater {
    fn default() -> Self {
        Self { power: 500.0, frequency: 0.5, next_heat: Duration::ZERO }
    }
}

fn update(world: &mut World) {
    let now = world.resource::<GameTime>().cur_time();
    let mut query = world.query_filtered::<(Entity, &CEEntityHeater, &ItemPlacer), Without<Paused>>();
    let due: Vec<_> = query.iter(world)
        .filter(|(entity, heater, _)| heater.next_heat <= now && is_powered(world, *entity))
        .map(|(entity, heater, placer)| (entity, *heater, placer.placed_entities.iter().copied().collect::<Vec<_>>()))
        .collect();
    for (entity, heater, placed) in due {
        let Ok(interval) = Duration::try_from_secs_f64(heater.frequency) else {
            continue;
        };
        if !heater.power.is_finite() {
            continue;
        }
        if let Some(mut live) = world.get_mut::<CEEntityHeater>(entity) {
            live.next_heat = now.saturating_add(interval);
        }
        for item in placed {
            change_heat(world, item, heater.power, false);
        }
        // В исходнике эти проходы вызываются каждым сработавшим нагревателем.
        solution_heat::apply_fire_and_normalize(world);
    }
}

pub(crate) fn install(world: &mut World, side: Side) {
    world.register_data_component::<CEEntityHeater>();
    if side.is_server() {
        world.subscribe::<CEEntityHeater, PowerChanged>(|world, entity, event| {
            set_ambience(world, entity, event.powered);
            if let Some(mut light) = world.get_mut::<PointLight>(entity) {
                light.enabled = event.powered;
            }
        });
        world.subscribe::<CEEntityHeater, EntityUnpaused>(|world, entity, event| {
            if let Some(mut heater) = world.get_mut::<CEEntityHeater>(entity) {
                heater.next_heat = heater.next_heat.saturating_add(event.paused_for);
            }
        });
        world.add_game_systems(Update, update);
    }
}
