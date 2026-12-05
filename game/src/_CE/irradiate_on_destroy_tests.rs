use super::*;
use crate::{destructible::destroy_entity, testing::{spawn_at, station, world_with}};

#[test]
fn destruction_releases_stored_charge_at_the_original_position() {
    let mut world = world_with(r#"
- type: entity
  id: Crystal
  components:
  - type: Battery
    maxCharge: 30
    startingCharge: 30
  - type: CEIrradiateOnDestroy
    time: 5
    irradiateCoefficient: 0.5
- type: entity
  id: CERadiationSourceVFX
  components:
  - type: RadiationSource
    intensity: 3
  - type: TimedDespawn
    lifetime: 5
"#);
    let grid = station(&mut world);
    let crystal = spawn_at(&mut world, "Crystal", grid, 2, 3);
    let at = world.map_coordinates(crystal).unwrap();
    assert!(destroy_entity(&mut world, crystal));
    let mut sources = world.query::<(Entity, &RadiationSource, &TimedDespawn)>();
    let (source, rad, timer) = sources.single(&world).unwrap();
    assert_eq!(world.map_coordinates(source), Some(at));
    assert_eq!(rad.intensity, 6.0);
    assert_eq!(timer.lifetime, 5.0);
}
