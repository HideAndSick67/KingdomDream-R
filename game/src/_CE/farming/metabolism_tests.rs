//! Доля воды, остаток раствора и последовательность эффектов по CEFarmingSystem.Resourse.cs
//! @ bb84097c31a1bab3c6d1712fb9aab865ca1e56c4.

use astrocore_data::{from_node, parse_yaml};

use super::*;

#[test]
fn watered_plant_uses_requested_dose_as_denominator() {
    let config: Metabolizer = from_node(&parse_yaml(
        "solution: plant\nsolutionPerUpdate: 2\nmetabolization:\n  Water:\n  - !type:AffectPlantValues\n    resource: 1\n",
    ).unwrap()).unwrap();
    let mut plant = Plant::default();
    let mut mixture = Solution::of("Water", FixedPoint2::from_cents(50));
    config.apply(&mut plant, Dose {
        requested: config.solution_per_update,
        consumed: mixture.split(config.solution_per_update),
    });
    assert!(mixture.is_empty());
    assert_eq!(plant.resource, 0.25);
}

#[test]
fn effects_are_clamped_in_configuration_order() {
    let config: Metabolizer = from_node(&parse_yaml(
        "metabolization:\n  Water:\n  - !type:AffectPlantValues\n    growth: -1\n  - !type:AffectPlantValues\n    growth: 0.5\n",
    ).unwrap()).unwrap();
    let mut plant = Plant::default();
    config.apply(&mut plant, Dose {
        requested: config.solution_per_update,
        consumed: Solution::of("Water", config.solution_per_update),
    });
    assert_eq!(plant.growth_level, 0.5);
}
