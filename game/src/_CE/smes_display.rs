//! Content.{Client,Server}/Power/SMES/{SmesSystem,SmesComponent}.cs,
//! KingdomDream @ bb84097c31a1bab3c6d1712fb9aab865ca1e56c4. Дисплей только у импортированных устройств _CE.
//! Показания берутся после нативного решателя: обновление заряда сети в Astrocore
//! не поднимает ChargeChanged. Сохраняем исходные шесть уровней и задержку в секунду.

use std::time::Duration;

use astrocore_ecs::{GameTime, GameWorldExt, Paused, RegistryWorldExt, Update};
use astrocore_net::AppearanceWorldExt;
use bevy_ecs::{component::Component, entity::Entity, query::Without, schedule::IntoScheduleConfigs, world::World};
use serde::{Deserialize, Serialize};

use crate::{Side, battery, power::{Battery, PowerNetworkBattery}};

const LEVEL: &str = "enum.SmesVisuals.LastChargeLevel";
const FLOW: &str = "enum.SmesVisuals.LastChargeState";
const WAIT: Duration = Duration::from_secs(1);

#[derive(Component, Clone, Debug, Deserialize, Serialize)]
#[serde(default, rename_all = "camelCase")]
struct CESmesVisuals {
    charge_overlay_prefix: String,
    input_overlay_prefix: String,
    output_overlay_prefix: String,
    #[serde(skip)]
    last_level: Option<(i64, Duration)>,
    #[serde(skip)]
    last_flow: Option<(i64, Duration)>,
}

impl Default for CESmesVisuals {
    fn default() -> Self {
        Self {
            charge_overlay_prefix: "smes-og".into(),
            input_overlay_prefix: "smes-oc".into(),
            output_overlay_prefix: "smes-op".into(),
            last_level: None,
            last_flow: None,
        }
    }
}

fn charge_level(charge: f32, max: f32) -> i64 {
    if !charge.is_finite() || max <= 0.0 || !max.is_finite() || charge <= 0.0 {
        0
    } else if charge >= max {
        5
    } else {
        (f64::from(charge) / f64::from(max) * 4.0).ceil() as i64
    }
}

fn flow(supply: f32, receiving: f32) -> i64 {
    if supply > receiving { 2 } else if supply < receiving { 1 } else { 0 }
}

fn may_publish(last: Option<(i64, Duration)>, value: i64, now: Duration) -> bool {
    last.is_none_or(|(previous, since)| previous != value && since.saturating_add(WAIT) < now)
}

fn update(world: &mut World) {
    let now = world.resource::<GameTime>().cur_time();
    let readings: Vec<_> = world
        .query_filtered::<(Entity, &CESmesVisuals, &Battery, &PowerNetworkBattery), Without<Paused>>()
        .iter(world)
        .filter_map(|(entity, display, storage, network)| {
            let level = charge_level(battery::charge_at(storage, now), storage.max_charge);
            let flow = flow(network.current_supply, network.current_receiving);
            let level = may_publish(display.last_level, level, now).then_some(level);
            let flow = may_publish(display.last_flow, flow, now).then_some(flow);
            (level.is_some() || flow.is_some()).then_some((entity, level, flow))
        }).collect();
    for (entity, level, flow) in readings {
        if let Some(mut display) = world.get_mut::<CESmesVisuals>(entity) {
            if let Some(level) = level { display.last_level = Some((level, now)); }
            if let Some(flow) = flow { display.last_flow = Some((flow, now)); }
        }
        if let Some(level) = level { world.set_appearance(entity, LEVEL, level); }
        if let Some(flow) = flow { world.set_appearance(entity, FLOW, flow); }
    }
}

pub(crate) fn install(world: &mut World, side: Side) {
    world.register_data_component::<CESmesVisuals>();
    if side.is_server() {
        world.add_game_systems(Update, update.after(crate::power::update));
    }
    #[cfg(feature = "client")]
    if !side.is_server() {
        view::install(world);
    }
}

#[cfg(feature = "client")]
#[path = "smes_display_view.rs"]
mod view;

#[cfg(test)]
#[path = "smes_display_tests.rs"]
mod tests;
