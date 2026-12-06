//! Сложное действие уменьшает число стаков, повтор на задержке не действует.

use super::*;
use crate::testing::{spawn_at, station, world_with};

#[test]
fn only_complex_activation_affects_burning_object_when_ready() {
    let mut world = world_with("
- type: entity
  id: Flame
  components:
  - type: Flammable
    fireStacks: 10
    onFire: true
    damage:
      types:
        Heat: 0
  - type: UseDelay
  - type: KDExtinguishOnInteract
    probability: 1
    extinguishAttemptSound: null
");
    let grid = station(&mut world);
    let target = spawn_at(&mut world, "Flame", grid, 2, 2);
    let user = world.spawn_empty().id();
    let mut event = ActivateInWorld { user, target, complex: false, handled: false };
    activate(&mut world, target, &mut event);
    assert!(!event.handled);
    assert_eq!(world.get::<Flammable>(target).unwrap().fire_stacks, 10.0);

    event.complex = true;
    activate(&mut world, target, &mut event);
    assert!(event.handled);
    assert_eq!(world.get::<Flammable>(target).unwrap().fire_stacks, 5.0);
    event.handled = false;
    activate(&mut world, target, &mut event);
    assert!(event.handled);
    assert_eq!(world.get::<Flammable>(target).unwrap().fire_stacks, 5.0);
}
