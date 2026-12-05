use super::*;
use crate::{battery::charge, testing::{spawn_at, station, world_with}};

#[test]
fn regeneration_uses_current_radiation_and_respects_the_battery_limit() {
    let mut world = world_with(r#"
- type: entity
  id: Capacitor
  components:
  - type: Battery
    maxCharge: 100
  - type: RadiationReceiver
  - type: CEEnergyRadiationRegeneration
    energy: 2
- type: entity
  id: Panel
  components:
  - type: RadiationReceiver
  - type: CERadiationReceiverVisuals
"#);
    let grid = station(&mut world);
    let capacitor = spawn_at(&mut world, "Capacitor", grid, 1, 1);
    let panel = spawn_at(&mut world, "Panel", grid, 2, 1);
    world.get_mut::<RadiationReceiver>(capacitor).unwrap().current_radiation = 3.0;
    regenerate(&mut world);
    regenerate(&mut world);
    assert_eq!(charge(&world, capacitor), 6.0);
    apply_energy(&mut world, capacitor, 200.0);
    assert_eq!(charge(&world, capacitor), 100.0);
    world.get_mut::<RadiationReceiver>(panel).unwrap().current_radiation = 1.0;
    update_visuals(&mut world);
    assert!(world.get::<CERadiationReceiverVisuals>(panel).unwrap().active);
    world.get_mut::<RadiationReceiver>(panel).unwrap().current_radiation = 0.0;
    update_visuals(&mut world);
    assert!(!world.get::<CERadiationReceiverVisuals>(panel).unwrap().active);
}
