//! Именованный резервуар пополняется отдельно от остальных растворов владельца.

use super::*;
use crate::testing::{spawn_at, station, world_with};

const PROTOTYPES: &str = r#"
- type: reagent
  id: DemoReagent
- type: entity
  id: Solution
  components:
  - type: Solution
- type: entity
  id: Critter
  components:
  - type: SolutionContainerManager
    solutions:
      melee:
        maxVol: 3
      other:
        maxVol: 5
  - type: SolutionRegeneration
    solution: melee
    generated:
      reagents:
      - ReagentId: DemoReagent
        Quantity: 1
"#;

#[test]
fn refill_targets_only_the_named_solution_and_respects_capacity() {
    let mut world = world_with(PROTOTYPES);
    let grid = station(&mut world);
    let critter = spawn_at(&mut world, "Critter", grid, 1, 1);
    let melee = containers::try_get_solution(&mut world, critter, "melee").unwrap();
    let other = containers::try_get_solution(&mut world, critter, "other").unwrap();
    assert_eq!(containers::solution(&world, melee).unwrap().volume, FixedPoint2::ZERO);
    let rate = usize::from(world.resource::<GameTime>().tick_rate);
    for _ in 0..rate * 4 + 1 {
        world.run_tick();
    }
    assert_eq!(containers::solution(&world, melee).unwrap().volume, FixedPoint2::new(3));
    assert_eq!(containers::solution(&world, other).unwrap().volume, FixedPoint2::ZERO);
}
