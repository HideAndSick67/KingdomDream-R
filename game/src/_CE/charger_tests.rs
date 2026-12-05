use super::*;
use crate::battery::charge;
use crate::power::ApcPowered;
use crate::testing::{spawn_at, station, world_with};

#[test]
fn power_and_all_items_determine_the_share_of_charge() {
    let mut world = world_with(r#"
- type: entity
  id: Platform
  components:
  - type: ApcPowerReceiver
  - type: CEChargingPlatform
    charge: 3
  - type: ItemPlacer
    maxEntities: 0
- type: entity
  id: Cell
  components:
  - type: Battery
    maxCharge: 10
- type: entity
  id: NoBattery
"#);
    let grid = station(&mut world);
    let platform = spawn_at(&mut world, "Platform", grid, 1, 1);
    let cell = spawn_at(&mut world, "Cell", grid, 1, 1);
    let other = spawn_at(&mut world, "NoBattery", grid, 1, 1);
    world.get_mut::<ItemPlacer>(platform).unwrap().placed_entities.extend([cell, other]);

    update(&mut world);
    assert_eq!(charge(&world, cell), 0.0);
    world.entity_mut(platform).insert(ApcPowered(true));
    update(&mut world);
    update(&mut world);
    assert_eq!(charge(&world, cell), 1.5);
}
