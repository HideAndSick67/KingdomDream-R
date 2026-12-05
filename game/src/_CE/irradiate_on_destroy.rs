//! Content.Shared/_CE/Power/CESharedPowerSystem.cs и CEIrradiateOnDestroyComponent.cs,
//! KingdomDream @ bb84097c31a1bab3c6d1712fb9aab865ca1e56c4. Как в исходнике, коэффициент из YAML
//! читается, но выброс использует LastCharge целиком. Световое мерцание пока не портировано.

use astrocore_ecs::{EventWorldExt, RegistryWorldExt};
use astrocore_map::{SpawnWorldExt, TransformWorldExt};
use bevy_ecs::{component::Component, entity::Entity, world::World};
use serde::{Deserialize, Serialize};

use crate::{Side, destructible::Destroyed, power::Battery, projectiles::TimedDespawn, radiation::RadiationSource};

#[derive(Component, Debug, Deserialize, Serialize)]
#[serde(default)]
struct CEIrradiateOnDestroy {
    #[serde(deserialize_with = "crate::signal_timer::seconds")]
    time: f64,
    #[serde(rename = "irradiateCoefficient")]
    _irradiate_coefficient: f32,
}

impl Default for CEIrradiateOnDestroy {
    fn default() -> Self {
        Self { time: 5.0, _irradiate_coefficient: 0.5 }
    }
}

#[derive(Component, Debug, Default, Deserialize, Serialize)]
struct CEMagicSparkVariant {}

fn flash(world: &mut World, entity: Entity) {
    let (Some(data), Some(battery), Some(at)) = (
        world.get::<CEIrradiateOnDestroy>(entity),
        world.get::<Battery>(entity),
        world.map_coordinates(entity),
    ) else { return; };
    let lifetime = data.time as f32;
    let charge = battery.last_charge;
    let intensity = charge / lifetime;
    if !lifetime.is_finite() || lifetime <= 0.0 || !intensity.is_finite() || charge <= 0.0 {
        return;
    }
    let Ok(effect) = world.spawn_on_map("CERadiationSourceVFX", at) else { return; };
    if let Some(mut radiation) = world.get_mut::<RadiationSource>(effect) {
        radiation.enabled = true;
        radiation.intensity = intensity;
    }
    if let Some(mut timer) = world.get_mut::<TimedDespawn>(effect) {
        timer.lifetime = lifetime;
    }
}

pub(crate) fn install(world: &mut World, side: Side) {
    world.register_data_component::<CEIrradiateOnDestroy>();
    world.register_data_component::<CEMagicSparkVariant>();
    if side.is_server() {
        world.subscribe::<CEIrradiateOnDestroy, Destroyed>(|world, entity, _| flash(world, entity));
    }
    #[cfg(feature = "client")]
    if !side.is_server() {
        view::install(world);
    }
}

#[cfg(feature = "client")]
#[path = "irradiate_spark_view.rs"]
mod view;

#[cfg(test)]
#[path = "irradiate_on_destroy_tests.rs"]
mod tests;
