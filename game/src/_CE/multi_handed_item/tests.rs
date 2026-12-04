//! Поведение хвата из MultiHandedItemSystem.cs, KingdomDream
//! @ bb84097c31a1bab3c6d1712fb9aab865ca1e56c4.

use astrocore_ecs::GameWorldExt;

use crate::hands::HandsWorldExt;
use crate::testing::{spawn_at, station, world_with};
use crate::virtual_item::VirtualItem;

const PROTOTYPES: &str = r#"
- type: entity
  id: Human
  components:
  - type: ComplexInteraction
  - type: Hands
    startingHands:
      hand_right: { location: Right }
      hand_left: { location: Left }
- type: entity
  id: Board
  components:
  - type: Item
  - type: MultiHandedItem
- type: entity
  id: Cup
  components:
  - type: Item
- type: entity
  id: VirtualItem
  components:
  - type: Item
  - type: VirtualItem
"#;

#[test]
fn multi_handed_item_uses_two_hands_and_releases_both() {
    let mut world = world_with(PROTOTYPES);
    let grid = station(&mut world);
    let human = spawn_at(&mut world, "Human", grid, 2, 2);
    let board = spawn_at(&mut world, "Board", grid, 3, 2);
    let cup = spawn_at(&mut world, "Cup", grid, 2, 3);

    assert!(world.try_pickup(human, cup, Some("hand_left"), true));
    assert!(!world.try_pickup(human, board, Some("hand_right"), true));
    assert!(world.try_drop(human, "hand_left", None, true));
    assert!(world.try_pickup(human, board, Some("hand_right"), true));
    let grip = world.held_item(human, "hand_left").unwrap();
    assert_eq!(world.get::<VirtualItem>(grip).unwrap().blocking_entity, board);

    assert!(world.try_drop(human, "hand_left", None, true));
    world.run_tick();
    assert!(world.held_items(human).is_empty());

    assert!(world.try_pickup(human, board, Some("hand_right"), true));
    assert!(world.try_drop(human, "hand_right", None, true));
    world.run_tick();
    assert!(world.held_items(human).is_empty());
}
