//! Данные роста и баланс ресурсов по CEFarmingSystem.Resourse.cs,
//! KingdomDream @ bb84097c31a1bab3c6d1712fb9aab865ca1e56c4.

use std::collections::BTreeMap;

use bevy_ecs::component::Component;
use serde::{Deserialize, Serialize};

#[derive(Component, Debug, Clone, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub(super) struct Plant {
    pub(super) energy: f32,
    energy_max: f32,
    pub(super) resource: f32,
    resource_max: f32,
    pub(super) growth_level: f32,
    pub(super) random_growth_level: bool,
    pub(super) update_frequency: f32,
    pub(super) soil_resource_gathering: BTreeMap<String, f32>,
}

impl Default for Plant {
    fn default() -> Self {
        Self {
            energy: 0.0, energy_max: 10.0, resource: 0.0, resource_max: 10.0,
            growth_level: 0.0, random_growth_level: false, update_frequency: 60.0,
            soil_resource_gathering: BTreeMap::new(),
        }
    }
}

#[derive(Component, Debug, Clone, Copy, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub(super) struct Growing {
    energy_cost: f32,
    resource_cost: f32,
    growth_per_update: f32,
}

impl Default for Growing {
    fn default() -> Self {
        Self { energy_cost: 1.0, resource_cost: 1.0, growth_per_update: 0.0 }
    }
}

#[derive(Component, Debug, Clone, Copy, Serialize, Deserialize)]
#[serde(default)]
pub(super) struct EnergyFromLight {
    energy: f32,
    pub(super) daytime: bool,
    pub(super) nighttime: bool,
}

impl Default for EnergyFromLight {
    fn default() -> Self {
        Self { energy: 0.0, daytime: true, nighttime: false }
    }
}

impl EnergyFromLight {
    pub(super) fn gain(self, under_sunlight: bool) -> f32 {
        if (under_sunlight && self.daytime) || (!under_sunlight && self.nighttime) {
            self.energy
        } else {
            0.0
        }
    }
}

fn adjusted(value: f32, delta: f32, max: f32) -> f32 {
    if delta == 0.0 || !delta.is_finite() {
        return value;
    }
    (value + delta).clamp(0.0, max.max(0.0))
}

impl Plant {
    pub(super) fn adjust_budgets(&mut self, energy: f32, soil: f32) {
        self.energy = adjusted(self.energy, energy, self.energy_max);
        self.resource = adjusted(self.resource, soil, self.resource_max);
    }

    pub(super) fn adjust_growth(&mut self, delta: f32) {
        self.growth_level = adjusted(self.growth_level, delta, 1.0);
    }

    pub(super) fn grow(&mut self, input: Growing) {
        if self.growth_level >= 1.0 || self.energy < input.energy_cost || self.resource < input.resource_cost
            || !input.energy_cost.is_finite() || !input.resource_cost.is_finite()
            || !input.growth_per_update.is_finite()
        {
            return;
        }
        self.adjust_budgets(-input.energy_cost, -input.resource_cost);
        self.adjust_growth(input.growth_per_update);
    }
}

#[cfg(test)]
#[path = "growth_tests.rs"]
mod tests;
