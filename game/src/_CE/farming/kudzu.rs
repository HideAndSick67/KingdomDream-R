//! Разрастание растений _CE через события нативного EdgeSpreader.
//! Источник: Content.Server/_CE/Farming/CEFarmingSystem.Kudzu.cs и
//! Content.Shared/_CE/Farming/Components/CEPlantKudzuComponent.cs
//! @ bb84097c31a1bab3c6d1712fb9aab865ca1e56c4.
//! Нет пока: клиентского отображения настроек разрастания.

use astrocore_ecs::{EventWorldExt, GameRng, LifecycleWorldExt, RegistryWorldExt};
use astrocore_map::{EntityCoordinates, SpawnWorldExt};
use bevy_ecs::{component::Component, entity::Entity, world::World};
use serde::{Deserialize, Serialize};

use crate::{Side, spreader::{ActiveEdgeSpreader, SpreadNeighbors}};

use super::{growth::Plant, seeds};

#[derive(Component, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Kudzu {
    proto: String,
    #[serde(default = "default_cost")]
    resource_cost: f32,
    #[serde(default = "default_cost")]
    energy_cost: f32,
}

const fn default_cost() -> f32 { 80.0 }

fn enough(energy: f32, resource: f32, cost_energy: f32, cost_resource: f32) -> bool {
    energy >= cost_energy && resource >= cost_resource
}

// Как OnKudzuUpdate в КД: после роста ресурсы решают активность, не зрелость.
pub(super) fn after_update(world: &mut World, entity: Entity) {
    let Some(config) = world.get::<Kudzu>(entity) else { return; };
    let active = world.get::<Plant>(entity).is_some_and(|plant|
        enough(plant.energy, plant.resource, config.energy_cost, config.resource_cost));
    if active {
        world.ensure_comp::<ActiveEdgeSpreader>(entity);
    } else {
        world.remove_comp::<ActiveEdgeSpreader>(entity);
    }
}

fn spread(world: &mut World, entity: Entity, event: &mut SpreadNeighbors) {
    let Some(config) = world.get::<Kudzu>(entity) else { return; };
    let Some(plant) = world.get::<Plant>(entity) else { return; };
    let (energy_cost, resource_cost) = (config.energy_cost, config.resource_cost);
    if plant.growth_level < 1.0 || !enough(plant.energy, plant.resource, energy_cost, resource_cost) {
        return;
    }

    let sites: Vec<_> = event.neighbor_free_tiles.iter().filter_map(|neighbor| {
        let at = EntityCoordinates::on_level(neighbor.grid, neighbor.coord.center(), neighbor.coord.z);
        seeds::valid_location(world, &config.proto, at).then_some(at)
    }).collect();
    let at = match sites.len() {
        0 => return,
        1 => sites[0],
        _ => world.get_resource_mut::<GameRng>()
            .and_then(|mut rng| rng.pick(&sites).copied()).unwrap_or(sites[0]),
    };
    let prototype = world.get::<Kudzu>(entity).map(|config| config.proto.clone());
    let Some(prototype) = prototype else { return; };
    if world.spawn_attached(&prototype, at).is_ok()
        && let Some(mut plant) = world.get_mut::<Plant>(entity)
    {
        plant.adjust_budgets(-energy_cost, -resource_cost);
    }
}

pub(super) fn install(world: &mut World, side: Side) {
    world.register_data_component_as::<Kudzu>("CEPlantKudzu");
    if side.is_server() {
        world.subscribe::<Kudzu, SpreadNeighbors>(spread);
    }
}

#[cfg(test)]
#[path = "kudzu_tests.rs"]
mod tests;
