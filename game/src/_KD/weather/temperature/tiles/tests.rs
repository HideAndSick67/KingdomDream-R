//! Проверки правил SetTemperature из KDWeatherTemperatureSystem.cs,
//! KingdomDream @ bb84097c31a1bab3c6d1712fb9aab865ca1e56c4.
//! Нет пока: проверки в загруженной Vicho.

use super::{GasMixture, apply_temperature, target};

#[test]
fn storm_cools_sheltered_and_exposed_cells_differently() {
    let base = 293.15;
    assert_eq!(target(base, -9.0, false), base - 4.5);
    assert_eq!(target(base, -9.0, true), base - 13.5);
    assert_eq!(target(base, 0.0, false), base);
}

#[test]
fn cooling_changes_neither_gas_composition_nor_immutable_mixtures() {
    let mut air = GasMixture::standard_air(2500.0);
    let moles = air.moles;
    apply_temperature(&mut air, 280.0);
    assert_eq!(air.temperature(), 280.0);
    assert_eq!(air.moles, moles);
    assert_eq!(air.volume, 2500.0);
    air.immutable = true;
    apply_temperature(&mut air, 270.0);
    assert_eq!(air.temperature(), 280.0);
}
