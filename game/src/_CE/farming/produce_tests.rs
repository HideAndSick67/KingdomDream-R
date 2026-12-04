//! Границы созревания из CEFarmingSystem.Resourse.cs @ bb84097c31a1bab3c6d1712fb9aab865ca1e56c4.

use super::*;

#[test]
fn fruit_waits_for_maturity_and_both_budgets() {
    let mut plant = Plant::default();
    let mut producing = Producing {
        gather_keys: BTreeMap::from([("apple".into(), GatherEntry {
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
