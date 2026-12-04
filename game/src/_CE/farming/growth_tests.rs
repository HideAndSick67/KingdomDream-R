//! Баланс ресурсов и условия света из CEFarmingSystem.Resourse.cs @ bb84097c31a1bab3c6d1712fb9aab865ca1e56c4.

use super::{EnergyFromLight, Growing, Plant};

#[test]
fn growth_spends_both_budgets_only_when_both_are_available() {
    let mut plant = Plant::default();
    let growing = Growing { growth_per_update: 0.5, ..Default::default() };
    plant.adjust_budgets(2.0, 0.0);
    plant.grow(growing);
    assert_eq!(plant.growth_level, 0.0);
    assert_eq!(plant.energy, 2.0);
    plant.adjust_budgets(0.0, 1.0);
    plant.grow(growing);
    assert_eq!(plant.growth_level, 0.5);
    assert_eq!((plant.energy, plant.resource), (1.0, 0.0));
}

#[test]
fn day_and_night_energy_follow_exposure() {
    let day = EnergyFromLight { energy: 2.0, ..Default::default() };
    let night = EnergyFromLight { energy: 3.0, daytime: false, nighttime: true };
    assert_eq!((day.gain(true), day.gain(false)), (2.0, 0.0));
    assert_eq!((night.gain(true), night.gain(false)), (0.0, 3.0));
}
