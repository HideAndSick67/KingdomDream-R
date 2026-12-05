//! Content.Server/_CE/{MagicEnergy/CEMagicEnergySystem,Radiation/CERadiationReceiverVisualsSystem}.cs,
//! и Content.Shared/_CE/MagicEnergy/Components, KingdomDream @ bb84097c31a1bab3c6d1712fb9aab865ca1e56c4.
//! Конденсатор и другие владельцы батареи получают ману из облучения своего этажа.
//! Нет пока: обработчиков урона и эффектов переполнения батареи.

use std::time::Duration;

use astrocore_ecs::{EntityUnpaused, EventWorldExt, GameTime, GameWorldExt, Paused, RegistryWorldExt, Update};
use astrocore_net::AppearanceWorldExt;
use bevy_ecs::{component::Component, entity::Entity, query::Without, world::World};
use serde::{Deserialize, Serialize};

use crate::{Side, battery::change_charge, power::Battery, radiation::RadiationReceiver};

mod armor;

const ACTIVE: &str = "enum.CERadiationReceiverVisuals.Active";

#[derive(Component, Debug, Deserialize, Serialize)]
#[serde(default, rename_all = "camelCase")]
struct CEEnergyRadiationRegeneration {
    energy: f32,
    #[serde(deserialize_with = "crate::signal_timer::seconds")]
    update_frequency: f64,
    #[serde(skip)]
    next_update: Duration,
}

impl Default for CEEnergyRadiationRegeneration {
    fn default() -> Self {
        Self { energy: 1.0, update_frequency: 1.0, next_update: Duration::ZERO }
    }
}

#[derive(Component, Debug, Default, Deserialize, Serialize)]
#[serde(default)]
struct CERadiationReceiverVisuals {
    active: bool,
}

fn apply_energy(world: &mut World, entity: Entity, energy: f32) {
    if !energy.is_finite() || energy == 0.0 {
        return;
    }
    let multiplier = armor::multiplier(world, entity);
    if multiplier > 0.0 {
        change_charge(world, entity, energy * multiplier);
    }
}

fn regenerate(world: &mut World) {
    let now = world.resource::<GameTime>().cur_time();
    let work: Vec<_> = world.query_filtered::<
        (Entity, &CEEnergyRadiationRegeneration, &RadiationReceiver, &Battery),
        Without<Paused>,
    >().iter(world).filter_map(|(entity, state, receiver, _)| {
        if state.next_update > now {
            return None;
        }
        let delay = Duration::try_from_secs_f64(state.update_frequency).ok()?;
        Some((entity, receiver.current_radiation * state.energy, delay))
    }).collect();
    for (entity, energy, delay) in work {
        if let Some(mut state) = world.get_mut::<CEEnergyRadiationRegeneration>(entity) {
            state.next_update = now.saturating_add(delay);
        }
        apply_energy(world, entity, energy);
    }
}

fn update_visuals(world: &mut World) {
    let changed: Vec<_> = world.query_filtered::<(Entity, &CERadiationReceiverVisuals, &RadiationReceiver), Without<Paused>>()
        .iter(world).filter_map(|(entity, visuals, receiver)| {
            let active = receiver.current_radiation > 0.0;
            (visuals.active != active).then_some((entity, active))
        }).collect();
    for (entity, active) in changed {
        if let Some(mut visuals) = world.get_mut::<CERadiationReceiverVisuals>(entity) {
            visuals.active = active;
        }
        world.set_appearance(entity, ACTIVE, active);
    }
}

pub(crate) fn install(world: &mut World, side: Side) {
    world.register_data_component::<CEEnergyRadiationRegeneration>();
    world.register_data_component::<CERadiationReceiverVisuals>();
    armor::install(world, side);
    if side.is_server() {
        world.subscribe::<CEEnergyRadiationRegeneration, EntityUnpaused>(|world, entity, event| {
            if let Some(mut state) = world.get_mut::<CEEnergyRadiationRegeneration>(entity)
                && !state.next_update.is_zero()
            {
                state.next_update = state.next_update.saturating_add(event.paused_for);
            }
        });
        world.add_game_systems(Update, regenerate);
        world.add_game_systems(Update, update_visuals);
    }
}

#[cfg(test)]
#[path = "radiation_energy_tests.rs"]
mod tests;
