//! Созревание плодов _CE после завершения роста растения.
//! Источник: Content.Shared/_CE/Farming/Components/CEPlantProducingComponent.cs,
//! Content.Server/_CE/Farming/CEFarmingSystem.Resourse.cs
//! @ bb84097c31a1bab3c6d1712fb9aab865ca1e56c4.
//! Нет пока: сбор, выдача урожая и метаболизм реагентов.

use bevy_ecs::component::Component;
use indexmap::IndexMap;
use serde::{Deserialize, Serialize};

use super::growth::Plant;

#[derive(Component, Debug, Clone, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub(super) struct Producing {
    // Как в словаре исходного конфига: при нехватке ресурсов важен порядок ключей.
    pub(super) gather_keys: IndexMap<String, GatherEntry>,
    pub(super) gather_offset: f32,
}

impl Default for Producing {
    fn default() -> Self {
        Self { gather_keys: IndexMap::new(), gather_offset: 0.7 }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct GatherEntry {
    pub(super) result: String,
    #[serde(default)]
    pub(super) growth: f32,
    #[serde(default = "one_item")]
    pub(super) max_produce: i32,
    #[serde(default = "one")]
    resource_cost: f32,
    #[serde(default = "one")]
    energy_cost: f32,
    #[serde(default = "growth_per_update")]
    growth_per_update: f32,
    #[serde(default)]
    pub(super) visual_state_count: Option<i32>,
}

const fn one_item() -> i32 { 1 }
const fn one() -> f32 { 1.0 }
const fn growth_per_update() -> f32 { 0.1 }

impl Producing {
    pub(super) fn grow_fruit(&mut self, plant: &mut Plant) -> bool {
        if !plant.growth_level.is_finite() || plant.growth_level < 1.0 {
            return false;
        }
        let mut changed = false;
        for entry in self.gather_keys.values_mut() {
            let step = entry.growth_per_update;
            let energy = entry.energy_cost * step;
            let resource = entry.resource_cost * step;
            if !step.is_finite() || step <= 0.0 || !energy.is_finite() || !resource.is_finite()
                || !entry.growth.is_finite() || entry.growth >= 1.0
                || plant.energy < energy || plant.resource < resource
            {
                continue;
            }
            plant.adjust_budgets(-energy, -resource);
            entry.growth = (entry.growth + step).min(1.0);
            changed = true;
        }
        changed
    }
}

#[cfg(test)]
#[path = "produce_tests.rs"]
mod tests;
