//! Границы созревания из CEFarmingSystem.Resourse.cs @ bb84097c31a1bab3c6d1712fb9aab865ca1e56c4.

use super::*;

#[test]
fn fruit_waits_for_maturity_and_both_budgets() {
    let mut plant = Plant::default();
    let mut producing = Producing {
        gather_keys: IndexMap::from([("apple".into(), GatherEntry {
            result: "CEFoodAppleFalling".into(),
            growth: 0.875,
            max_produce: 4,
            resource_cost: 2.0,
            energy_cost: 1.0,
            growth_per_update: 0.25,
            visual_state_count: Some(2),
        })]),
        ..Default::default()
    };
    plant.adjust_budgets(0.25, 0.25);
    assert!(!producing.grow_fruit(&mut plant));
    plant.growth_level = 1.0;
    assert!(!producing.grow_fruit(&mut plant));
    assert_eq!((plant.energy, plant.resource), (0.25, 0.25));

    plant.adjust_budgets(0.0, 0.25);
    assert!(producing.grow_fruit(&mut plant));
    assert_eq!(producing.gather_keys["apple"].growth, 1.0);
    assert_eq!((plant.energy, plant.resource), (0.0, 0.0));
    plant.adjust_budgets(1.0, 1.0);
    assert!(!producing.grow_fruit(&mut plant));
    assert_eq!((plant.energy, plant.resource), (1.0, 1.0));
}

#[test]
fn fruit_with_limited_resources_grows_in_definition_order() {
    let mut plant = Plant::default();
    plant.growth_level = 1.0;
    plant.adjust_budgets(0.5, 0.5);
    let entry = GatherEntry {
        result: "CEFoodAppleFalling".into(),
        growth: 0.0,
        max_produce: 1,
        resource_cost: 1.0,
        energy_cost: 1.0,
        growth_per_update: 0.5,
        visual_state_count: None,
    };
    let mut producing = Producing {
        gather_keys: IndexMap::from([
            ("second-in-alphabet".into(), entry.clone()),
            ("first-in-alphabet".into(), entry),
        ]),
        ..Default::default()
    };
    assert!(producing.grow_fruit(&mut plant));
    assert_eq!(producing.gather_keys["second-in-alphabet"].growth, 0.5);
    assert_eq!(producing.gather_keys["first-in-alphabet"].growth, 0.0);
}
