use super::*;
use crate::testing::{spawn_at, station, world_with};

#[test]
fn medium_leaks_all_received_power_and_big_leaks_half() {
    let mut world = world_with(r#"
- type: entity
  id: Medium
  components:
  - type: CEEnergyLeak
    leakPercentage: 1
  - type: RadiationSource
    intensity: 0
- type: entity
  id: Big
  components:
  - type: CEEnergyLeak
  - type: RadiationSource
    intensity: 0
"#);
    let grid = station(&mut world);
    for (proto, expected) in [("Medium", 1.0), ("Big", 0.5)] {
        let entity = spawn_at(&mut world, proto, grid, 1, 1);
        let mut event = PowerConsumerReceivedChanged { received_power: 1.0, draw_rate: 2.0 };
        update(&mut world, entity, &mut event);
        assert_eq!(world.get::<RadiationSource>(entity).unwrap().intensity, expected);
        event.received_power = 0.0;
        update(&mut world, entity, &mut event);
        assert_eq!(world.get::<RadiationSource>(entity).unwrap().intensity, 0.0);
    }
}
