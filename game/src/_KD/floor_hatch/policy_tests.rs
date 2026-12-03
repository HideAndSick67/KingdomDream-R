//! Таблица переходов KDFloorDoorSystem.cs, KingdomDream @ bb84097c31a1bab3c6d1712fb9aab865ca1e56c4.
//! Нет пока: проверки применения изменений к карте, сохранения и привязки люка.

use super::{DoorState, FloorChange, HatchPolicy};

#[test]
fn original_visual_hatch_is_walkable_when_closed_and_a_real_hole_when_open() {
    let mut hatch = HatchPolicy {
        hide_visually_only: true,
        ..Default::default()
    };
    assert_eq!(hatch.start(DoorState::Open), FloorChange::OpenHole);
    assert_eq!(
        hatch.change_state(DoorState::Closing, true),
        FloorChange::CoverWithWalkableTile
    );
    assert_eq!(
        hatch.change_state(DoorState::Closed, true),
        FloorChange::CoverWithWalkableTile
    );
    assert_eq!(
        hatch.change_state(DoorState::Denying, true),
        FloorChange::None
    );
    assert_eq!(
        hatch.change_state(DoorState::Opening, true),
        FloorChange::OpenHole
    );
}

#[test]
fn deferred_removal_waits_until_open_and_restores_only_once() {
    let mut hatch = HatchPolicy {
        remove_on_opening: false,
        ..Default::default()
    };
    assert_eq!(
        hatch.change_state(DoorState::Opening, false),
        FloorChange::None
    );
    assert_eq!(
        hatch.change_state(DoorState::Open, false),
        FloorChange::Remove { remember: true }
    );
    assert_eq!(hatch.change_state(DoorState::Open, true), FloorChange::None);
    assert_eq!(
        hatch.change_state(DoorState::Closing, true),
        FloorChange::None
    );
    assert_eq!(
        hatch.change_state(DoorState::Closed, true),
        FloorChange::Restore
    );
    assert!(!hatch.tiles_removed);
}

#[test]
fn always_hide_mode_covers_on_opening_and_restores_on_closed() {
    let mut hatch = HatchPolicy {
        always_hide_tiles: true,
        remove_on_opening: false,
        ..Default::default()
    };
    assert_eq!(hatch.start(DoorState::Closed), FloorChange::None);
    assert_eq!(
        hatch.change_state(DoorState::Opening, false),
        FloorChange::CoverWithWalkableTile
    );
    assert_eq!(
        hatch.change_state(DoorState::Closed, true),
        FloorChange::Restore
    );
}

#[test]
fn non_restoring_mode_does_not_change_saved_tiles() {
    let options = HatchPolicy {
        restore_tile_on_close: false,
        ..Default::default()
    };
    assert_eq!(
        options.clone().change_state(DoorState::Opening, true),
        FloorChange::None
    );
    let mut hatch = options;
    assert_eq!(
        hatch.change_state(DoorState::Opening, false),
        FloorChange::Remove { remember: false }
    );
    assert_eq!(
        hatch.change_state(DoorState::Closed, true),
        FloorChange::None
    );
}
