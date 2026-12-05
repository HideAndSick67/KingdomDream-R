//! Эффект не переносит раствор до застревания или после извлечения.

use super::*;
use crate::{
    fixed_point::FixedPoint2,
    solution_container::{solution, try_get_solution},
    testing::{spawn_at, station, world_with},
};

const PROTOTYPES: &str = r#"
- type: reagent
  id: Blood
- type: reagent
  id: DemoReagent
- type: entity
  id: Solution
  components:
  - type: Solution
- type: entity
  id: Target
  components:
  - type: Bloodstream
- type: entity
  id: Tip
  components:
  - type: EmbeddableProjectile
  - type: SolutionContainerManager
    solutions:
      payload:
        maxVol: 3
        reagents:
        - ReagentId: DemoReagent
          Quantity: 3
  - type: SolutionInjectWhileEmbedded
    solution: payload
    updateInterval: 1
"#;

#[test]
fn only_embedded_ticks_consume_the_reservoir() {
    let mut world = world_with(PROTOTYPES);
    let grid = station(&mut world);
    let tip = spawn_at(&mut world, "Tip", grid, 1, 1);
    let target = spawn_at(&mut world, "Target", grid, 2, 1);
    let reservoir = try_get_solution(&mut world, tip, "payload").unwrap();
    let rate = usize::from(world.resource::<GameTime>().tick_rate);
    let advance = |world: &mut World| {
        for _ in 0..rate + 1 {
            world.run_tick();
        }
    };

    advance(&mut world);
    assert_eq!(solution(&world, reservoir).unwrap().volume, FixedPoint2::new(3));
    world.get_mut::<EmbeddableProjectile>(tip).unwrap().embedded_into = Some(target);

    advance(&mut world);
    assert_eq!(solution(&world, reservoir).unwrap().volume, FixedPoint2::new(2));
    world.get_mut::<EmbeddableProjectile>(tip).unwrap().embedded_into = None;

    advance(&mut world);
    assert_eq!(solution(&world, reservoir).unwrap().volume, FixedPoint2::new(2));
}
