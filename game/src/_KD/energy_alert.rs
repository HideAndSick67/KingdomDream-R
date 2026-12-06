//! Индикатор маны из KingdomDream @ bb84097c31a1bab3c6d1712fb9aab865ca1e56c4:
//! Content.Shared/_KD/Power/{Components/KDEnergyAlertComponent,Systems/SharedKDEnergyAlertSystem}.cs,
//! Content.Shared/Rounding/ContentHelpers.cs.
//! Нет пока: лицензированных исходных иконок CEMagicEnergy, поэтому компонент не добавлен персонажам.

use astrocore_ecs::{ComponentShutdown, ComponentStartup, EventWorldExt, RegistryWorldExt};
use bevy_ecs::{component::Component, entity::Entity, world::World};
use serde::{Deserialize, Serialize};

use crate::{Side, alerts, battery::ChargeChanged, power::Battery};

fn default_alert() -> String {
    "CEMagicEnergy".into()
}

#[derive(Component, Debug, Deserialize, Serialize)]
struct KDEnergyAlert {
    #[serde(default = "default_alert")]
    alert: String,
}

fn severity(actual: f32, max: f32, levels: i16) -> Option<i16> {
    if levels <= 0 || !actual.is_finite() || !max.is_finite() {
        return None;
    }
    if actual >= max {
        return Some(levels - 1);
    }
    if actual <= 0.0 {
        return Some(0);
    }
    Some((f64::from(actual) / f64::from(max) * f64::from(levels - 2)).ceil() as i16)
}

fn update(world: &mut World, entity: Entity) {
    let Some(energy) = world.get::<KDEnergyAlert>(entity) else { return; };
    let Some(battery) = world.get::<Battery>(entity) else { return; };
    let Some(prototypes) = world.get_resource::<astrocore_prototypes::Prototypes>() else { return; };
    let Some(prototype) = alerts::alert_prototype(prototypes, &energy.alert) else { return; };
    let Some(level) = severity(battery.last_charge, battery.max_charge, prototype.max_severity) else { return; };
    let alert = energy.alert.clone();
    alerts::show_alert(world, entity, &alert, Some(level));
}

pub(super) fn install(world: &mut World, side: Side) {
    world.register_data_component::<KDEnergyAlert>();
    if !side.is_server() {
        return;
    }
    world.subscribe::<KDEnergyAlert, ComponentStartup>(|world, entity, _| update(world, entity));
    world.subscribe::<KDEnergyAlert, ChargeChanged>(|world, entity, _| update(world, entity));
    world.subscribe::<KDEnergyAlert, ComponentShutdown>(|world, entity, _| {
        if let Some(alert) = world.get::<KDEnergyAlert>(entity).map(|energy| energy.alert.clone()) {
            alerts::clear_alert(world, entity, &alert);
        }
    });
}

#[cfg(test)]
mod tests;
