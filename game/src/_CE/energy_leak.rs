//! Content.Server/_CE/Power/CEPowerSystem.cs и Content.Shared/_CE/Power/Components/
//! CEEnergyLeakComponent.cs, KingdomDream @ bb84097c31a1bab3c6d1712fb9aab865ca1e56c4.
//! Полученная мощность даёт излучение по исходному множителю, а искры видны при ненулевой утечке.
//! Нет пока: случайного клиентского мерцания PointLight и выброса при разрушении аккумуляторов.

use astrocore_ecs::{EventWorldExt, RegistryWorldExt};
use astrocore_light::PointLight;
use astrocore_net::AppearanceWorldExt;
use bevy_ecs::{component::Component, entity::Entity, world::World};
use serde::{Deserialize, Serialize};

use crate::{Side, power::PowerConsumerReceivedChanged, radiation::RadiationSource};

const ACTIVE: &str = "enum.CEPowerConsumerVisuals.Active";

#[derive(Component, Debug, Deserialize, Serialize)]
#[serde(default, rename_all = "camelCase")]
struct CEEnergyLeak {
    leak_percentage: f32,
}

impl Default for CEEnergyLeak {
    fn default() -> Self {
        Self { leak_percentage: 0.5 }
    }
}

fn update(world: &mut World, entity: Entity, event: &mut PowerConsumerReceivedChanged) {
    let Some(leak) = world.get::<CEEnergyLeak>(entity) else { return; };
    let received = event.received_power;
    let enabled = received.is_finite() && received >= 0.0;
    let intensity = if enabled { (received * leak.leak_percentage).max(0.0) } else { 0.0 };
    if let Some(mut source) = world.get_mut::<RadiationSource>(entity) {
        source.enabled = enabled;
        source.intensity = intensity;
    }
    if let Some(mut light) = world.get_mut::<PointLight>(entity) {
        light.enabled = enabled;
    }
    // Связь, на которую подписан оригинальный GenericVisualizer: без заряда нет искр.
    world.set_appearance(entity, ACTIVE, intensity > 0.0);
}

pub(crate) fn install(world: &mut World, side: Side) {
    world.register_data_component::<CEEnergyLeak>();
    if side.is_server() {
        world.subscribe::<CEEnergyLeak, PowerConsumerReceivedChanged>(update);
    }
}

#[cfg(test)]
#[path = "energy_leak_tests.rs"]
mod tests;
