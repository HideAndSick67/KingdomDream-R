//! Условия грунта из CESharedFarmingSystem.Seeds.cs @ bb84097c31a1bab3c6d1712fb9aab865ca1e56c4.

use astrocore_data::parse_yaml;

use super::soil_allowed;

#[test]
fn an_allowed_tile_can_supply_zero_nutrients() {
    let data = parse_yaml("CEGrass: 0\nCEDirtSeedbed: 0.2\n").unwrap();
    assert!(soil_allowed(data.as_map(), Some("CEGrass")));
    assert!(soil_allowed(data.as_map(), Some("CEDirtSeedbed")));
    assert!(!soil_allowed(data.as_map(), Some("Plating")));
    assert!(!soil_allowed(data.as_map(), None));
    assert!(soil_allowed(None, Some("Plating")));
}
