//! Питание растений из именованного раствора: расход смеси и эффекты реагентов.
//! Источник: Content.Server/_CE/Farming/CEFarmingSystem.Resourse.cs,
//! Content.Shared/_CE/Farming/{Components/CEPlantMetabolizerComponent,Metabolizer/AffectPlantValues}.cs
//! @ bb84097c31a1bab3c6d1712fb9aab865ca1e56c4. Нет пока: погодного пополнения.

use std::collections::BTreeMap;

use astrocore_ecs::{ComponentInit, EventWorldExt, RegistryWorldExt};
use bevy_ecs::{component::Component, entity::Entity, world::World};
use serde::{Deserialize, Serialize};

use crate::{fixed_point::FixedPoint2, solution::Solution, solution_container as containers};

use super::growth::Plant;

#[derive(Component, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct Metabolizer {
    #[serde(default = "default_dose")]
    solution_per_update: FixedPoint2,
    #[serde(default)]
    metabolization: BTreeMap<String, Vec<Effect>>,
    #[serde(default = "default_solution")]
    solution: String,
}

fn default_solution() -> String { "plant".into() }
const fn default_dose() -> FixedPoint2 { FixedPoint2::new(5) }

#[derive(Serialize, Deserialize)]
enum Effect {
    AffectPlantValues {
        #[serde(default)]
        energy: f32,
        #[serde(default)]
        resource: f32,
        #[serde(default)]
        growth: f32,
    },
}

pub(super) struct Dose {
    requested: FixedPoint2,
    consumed: Solution,
}

pub(super) fn consume(world: &mut World, entity: Entity) -> Option<Dose> {
    let metabolism = world.get::<Metabolizer>(entity)?;
    // Нулевая или отрицательная доза не может питать растение.
    let requested = metabolism.solution_per_update;
    if requested <= FixedPoint2::ZERO {
        return None;
    }
    let name = metabolism.solution.clone();
    let soln = containers::try_get_solution(world, entity, &name)?;
    let consumed = containers::split_solution(world, soln, requested);
    Some(Dose { requested, consumed })
}

impl Metabolizer {
    pub(super) fn apply(&self, plant: &mut Plant, dose: Dose) {
        for (reagent, quantity) in dose.consumed.contents {
            let Some(effects) = self.metabolization.get(&reagent.prototype) else { continue; };
            // Делим на настроенную дозу, а не на остаток в ёмкости; C# округляет через FixedPoint2.
            let fraction = (quantity / dose.requested).float();
            for &Effect::AffectPlantValues { energy, resource, growth } in effects {
                plant.adjust_budgets(energy * fraction, resource * fraction);
                plant.adjust_growth(growth * fraction);
            }
        }
    }
}

pub(super) fn install(world: &mut World, side: crate::Side) {
    world.register_data_component_as::<Metabolizer>("CEPlantMetabolizer");
    if side.is_server() {
        world.subscribe::<Metabolizer, ComponentInit>(|world, entity, _| {
            if let Some(name) = world.get::<Metabolizer>(entity).map(|config| config.solution.clone()) {
                super::plant_solution::initialize(world, entity, &name);
            }
        });
    }
}

#[cfg(test)]
#[path = "metabolism_tests.rs"]
mod tests;
