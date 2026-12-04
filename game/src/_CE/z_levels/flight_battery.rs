//! Питание полёта по CEZFlyerBatteryComponent.cs и CEZFlyerBatterySystem.cs
//! (Content.Shared/_CE/FlyerBattery, KingdomDream @ bb84097c31a1bab3c6d1712fb9aab865ca1e56c4).
//! Нет пока: клиентского предсказания расхода.

use astrocore_ecs::{
    EntityUnpaused, EventWorldExt, GameTime, GameWorldExt, Paused, RegistryWorldExt, Update,
};
use bevy_ecs::{component::Component, entity::Entity, query::{With, Without}, world::World};
use serde::{Deserialize, Serialize};

use super::flight::{self, CeZFlyer, StartFlightAttempt};
use crate::{Side, battery::{self, BatteryState, BatteryStateChanged}, power::Battery};

#[derive(Component, Debug, Clone, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
struct FlyerBattery {
    energy_draw: f32,
    energy_consume_frequency: f64,
    next_consume_time: f64,
}

impl Default for FlyerBattery {
    fn default() -> Self {
        Self {
            energy_draw: 2.0,
            energy_consume_frequency: 1.0,
            next_consume_time: 0.0,
        }
    }
}

fn update(world: &mut World) {
    let now = world.resource::<GameTime>().cur_time().as_secs_f64();
    let mut due = Vec::new();
    let mut query = world.query_filtered::<
        (Entity, &mut FlyerBattery),
        (With<CeZFlyer>, With<Battery>, Without<Paused>),
    >();
    for (entity, mut battery) in query.iter_mut(world) {
        if now < battery.next_consume_time || !battery.energy_consume_frequency.is_finite() {
            continue;
        }
        // Как в оригинале: отсчёт обновляется даже когда полёт выключен.
        battery.next_consume_time = now + battery.energy_consume_frequency;
        if battery.energy_draw.is_finite() && battery.energy_draw > 0.0 {
            due.push((entity, battery.energy_draw));
        }
    }
    for (entity, draw) in due {
        if flight::is_active(world, entity) {
            battery::use_charge(world, entity, draw);
        }
    }
}

pub(super) fn install(world: &mut World, side: Side) {
    world.register_data_component_as::<FlyerBattery>("CEZFlyerBattery");
    if !side.is_server() {
        return;
    }
    world.subscribe::<FlyerBattery, StartFlightAttempt>(|world, entity, event| {
        if world.get::<Battery>(entity).is_some_and(|battery| battery.last_charge <= 0.0) {
            event.cancelled = true;
        }
    });
    world.subscribe::<FlyerBattery, BatteryStateChanged>(|world, entity, event| {
        if event.new_state == BatteryState::Empty {
            flight::deactivate(world, entity);
        }
    });
    world.subscribe::<FlyerBattery, EntityUnpaused>(|world, entity, event| {
        if let Some(mut battery) = world.get_mut::<FlyerBattery>(entity) {
            battery.next_consume_time += event.paused_for.as_secs_f64();
        }
    });
    world.add_game_systems(Update, update);
}
