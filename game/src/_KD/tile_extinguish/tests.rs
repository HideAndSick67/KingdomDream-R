//! Исходное событие шага тушит и затем корректирует стаки.

use super::*;
use crate::{
    flammable::Flammable,
    testing::{spawn_at, station, world_with},
};

const DATA: &str = "
- type: entity
  id: Water
  components:
  - type: StepTrigger
    requiredTriggeredSpeed: 0
    intersectRatio: 0.1
  - type: KDTileExtinguish
- type: entity
  id: OrdinaryFloor
- type: entity
  id: Target
  components:
  - type: Flammable
    fireStacks: 5
    onFire: true
    damage: {}
- type: entity
  id: ProtectedTarget
  parent: Target
  components:
  - type: Flammable
    canExtinguish: false
";

#[test]
fn only_opted_in_tile_allows_trigger_and_extinguishes_before_adjusting_stacks() {
    let mut world = world_with(DATA);
    let grid = station(&mut world);
    let water = spawn_at(&mut world, "Water", grid, 1, 1);
    let floor = spawn_at(&mut world, "OrdinaryFloor", grid, 2, 1);
    let target = spawn_at(&mut world, "Target", grid, 1, 1);
    let protected = spawn_at(&mut world, "ProtectedTarget", grid, 1, 1);

    for (source, allowed) in [(floor, false), (water, true)] {
        let mut event = StepTriggerAttempt {
            source,
            tripper: target,
            continues: false,
            cancelled: false,
        };
        world.raise(source, &mut event);
        assert_eq!(event.continues, allowed);
    }
    world.raise(floor, &mut StepTriggeredOff { source: floor, tripper: target });
    assert!(world.get::<Flammable>(target).unwrap().on_fire);

    for tripper in [target, protected] {
        world.raise(water, &mut StepTriggeredOff { source: water, tripper });
    }
    assert!(!world.get::<Flammable>(target).unwrap().on_fire);
    let fire = world.get::<Flammable>(protected).unwrap();
    assert!(fire.on_fire);
    assert!((fire.fire_stacks - 3.5).abs() < f32::EPSILON);
}
