//! Однократный перенос при застревании и распределение остатка между целями.

use super::*;
use crate::{
    bloodstream::blood_solution,
    solution_container::solution,
    testing::{spawn_at, station, world_with},
};

const DATA: &str = r#"
- type: reagent
  id: Blood
- type: reagent
  id: DemoToxin
- type: entity
  id: Solution
  components:
  - type: Solution
- type: entity
  id: Target
  components:
  - type: Bloodstream
- type: entity
  id: EmptyTarget
- type: entity
  id: Spike
  components:
  - type: SolutionContainerManager
    solutions:
      needles:
        maxVol: 3
        reagents:
        - ReagentId: DemoToxin
          Quantity: 3
  - type: SolutionInjectOnEmbed
    transferAmount: 1
    solution: needles
"#;

fn content(world: &World, entity: Entity) -> FixedPoint2 {
    let bloodstream = blood_solution(world, entity).unwrap();
    solution(world, bloodstream).unwrap().prototype_quantity("DemoToxin")
}

#[test]
fn embed_does_not_consume_a_dose_on_an_ineligible_target() {
    let mut world = world_with(DATA);
    let grid = station(&mut world);
    let spike = spawn_at(&mut world, "Spike", grid, 1, 1);
    let target = spawn_at(&mut world, "Target", grid, 2, 1);
    let prop = spawn_at(&mut world, "EmptyTarget", grid, 3, 1);
    let reservoir = try_get_solution(&mut world, spike, "needles").unwrap();
    world.raise(spike, &mut Embed { shooter: None, embedded: prop });
    assert_eq!(solution(&world, reservoir).unwrap().volume, FixedPoint2::new(3));
    world.raise(spike, &mut Embed { shooter: None, embedded: target });
    assert_eq!(content(&world, target), FixedPoint2::new(1));
    assert_eq!(solution(&world, reservoir).unwrap().volume, FixedPoint2::new(2));
}

#[test]
fn scarce_reagent_and_efficiency_are_applied_before_sharing() {
    let mut world = world_with(DATA);
    let grid = station(&mut world);
    let spike = spawn_at(&mut world, "Spike", grid, 1, 1);
    let first = spawn_at(&mut world, "Target", grid, 2, 1);
    let second = spawn_at(&mut world, "Target", grid, 3, 1);
    let settings = Settings {
        transfer_amount: FixedPoint2::new(2),
        transfer_efficiency: 0.5,
        solution: "needles".into(),
        ..Settings::default()
    };
    inject(&mut world, spike, settings, &[first, second], None);
    assert_eq!(content(&world, first), FixedPoint2::from_cents(75));
    assert_eq!(content(&world, second), FixedPoint2::from_cents(75));
}
