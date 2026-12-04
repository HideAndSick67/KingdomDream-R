use super::*;
use crate::testing::{spawn_at, station, world_with};

#[test]
fn a_frame_counts_parts_from_containers_and_splits_only_what_is_missing() {
    let mut world = world_with(r#"
- type: stack
  id: FrameSheet
  name: frame-sheet
  spawn: ExampleSheet
  maxCount: 20
- type: entity
  id: ExampleFrame
  components:
  - type: MachineFrame
- type: entity
  id: ExampleBoard
  components:
  - type: MachineBoard
    prototype: ExampleFrame
    stackRequirements: { FrameSheet: 2 }
    tagRequirements:
      FramePart:
        amount: 1
        defaultPrototype: ExamplePart
    componentRequirements:
      Tag:
        amount: 1
        defaultPrototype: ExamplePart
- type: entity
  id: ExampleSheet
  components:
  - type: Stack
    stackType: FrameSheet
    count: 5
- type: entity
  id: ExamplePart
  components:
  - type: Tag
    tags: [FramePart]
"#);
    let grid = station(&mut world);
    let frame = spawn_at(&mut world, "ExampleFrame", grid, 1, 1);
    let board = spawn_at(&mut world, "ExampleBoard", grid, 2, 1);
    let sheet = spawn_at(&mut world, "ExampleSheet", grid, 2, 1);
    let part = spawn_at(&mut world, "ExamplePart", grid, 2, 1);
    assert!(!insert_item(&mut world, frame, sheet, frame));
    assert!(insert_item(&mut world, frame, board, frame));
    assert!(!complete(&world, frame));
    assert!(insert_item(&mut world, frame, sheet, frame));
    assert_eq!(world.stack_count(sheet), 3);
    assert!(!complete(&world, frame));
    assert!(insert_item(&mut world, frame, part, frame));
    assert!(complete(&world, frame));
    assert!(!insert_item(&mut world, frame, part, frame));
    world.empty_container(frame, BOARD);
    assert!(!complete(&world, frame));
}
