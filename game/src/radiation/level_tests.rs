//! По модели отдельных карт референса: источники и стены работают на своём этаже.

use astrocore_ecs::GameWorldExt;
use astrocore_map::{EntityCoordinates, SpawnWorldExt};

use super::*;
use crate::testing::{spawn_at, station, world_with};

#[test]
fn radiation_and_shielding_stay_on_their_own_level() {
    let mut world = world_with(r#"
- type: entity
  id: Source
  components:
  - type: RadiationSource
    intensity: 10
    slope: 1
- type: entity
  id: Receiver
  components:
  - type: RadiationReceiver
"#);
    let grid = station(&mut world);
    spawn_at(&mut world, "Source", grid, 2, 8);
    let same = spawn_at(&mut world, "Receiver", grid, 6, 8);
    let at = EntityCoordinates::on_level(grid, TileCoord::new(6, 8, -1).center(), -1);
    let below = world.spawn_attached("Receiver", at).unwrap();
    // Помещаем преграду в тот же XY другого этажа. Сетка station имеет пол только на нулевом.
    world.resource_mut::<RadiationResistance>().per_tile.insert(
        (grid, TileCoord::new(4, 8, -1)),
        2.0,
    );
    for _ in 0..32 {
        world.run_tick();
    }
    assert_eq!(world.get::<RadiationReceiver>(same).unwrap().current_radiation, 6.0);
    assert_eq!(world.get::<RadiationReceiver>(below).unwrap().current_radiation, 0.0);
}
