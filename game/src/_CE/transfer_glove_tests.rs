use super::*;
use crate::{battery::{charge, set_charge}, testing::{spawn_at, station, world_with}};

#[test]
fn drains_actual_charge_and_spends_into_targets_without_batteries() {
    let mut world = world_with(r#"
- type: entity
  id: Cell
  components:
  - type: Battery
    maxCharge: 10
- type: entity
  id: EmptyTarget
"#);
    let grid = station(&mut world);
    let user = spawn_at(&mut world, "Cell", grid, 1, 1);
    let target = spawn_at(&mut world, "Cell", grid, 1, 2);
    let empty = spawn_at(&mut world, "EmptyTarget", grid, 2, 1);
    set_charge(&mut world, target, 3.0);
    let mut mode = CEEnergyTransferGlove::default();

    assert!(transfer(&mut world, user, target, &mode));
    assert_eq!(charge(&world, target), 0.0);
    assert_eq!(charge(&world, user), 3.0);
    assert!(!transfer(&mut world, user, empty, &mode));

    mode.consume_mode = false;
    assert!(transfer(&mut world, user, empty, &mode));
    assert_eq!(charge(&world, user), 0.0);
}
