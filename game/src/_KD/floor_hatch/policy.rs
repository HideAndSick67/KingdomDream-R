//! Правила смены пола под люком: KDFloorDoorSystem.cs и KDFloorDoorComponent.cs,
//! KingdomDream @ bb84097c31a1bab3c6d1712fb9aab865ca1e56c4.
//! Нет пока: применение к гриду, физика, сохранение исходных тайлов и сигналы.

use serde::{Deserialize, Serialize};

use crate::doors::DoorState;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum FloorChange {
    None,
    CoverWithWalkableTile,
    OpenHole,
    Remove { remember: bool },
    Restore,
}

#[derive(Clone, Copy, Debug, Deserialize, Serialize)]
#[serde(default, rename_all = "camelCase")]
pub(super) struct HatchPolicy {
    pub(super) hide_visually_only: bool,
    pub(super) always_hide_tiles: bool,
    pub(super) remove_tile_on_open: bool,
    pub(super) restore_tile_on_close: bool,
    pub(super) remove_on_opening: bool,
    pub(super) tiles_removed: bool,
    pub(super) last_state: DoorState,
}

impl Default for HatchPolicy {
    fn default() -> Self {
        Self {
            hide_visually_only: false,
            always_hide_tiles: false,
            remove_tile_on_open: true,
            restore_tile_on_close: true,
            remove_on_opening: true,
            tiles_removed: false,
            last_state: DoorState::Closed,
        }
    }
}

impl HatchPolicy {
    pub(super) fn start(&mut self, state: DoorState) -> FloorChange {
        if self.hide_visually_only {
            self.remove_tile_on_open = false;
            self.restore_tile_on_close = false;
            self.remove_on_opening = false;
            self.tiles_removed = false;
            self.last_state = DoorState::Closed;
            return Self::visual_floor_at_start(state);
        }
        if self.always_hide_tiles {
            self.set_always_hide_options();
            self.tiles_removed = false;
            self.last_state = DoorState::Closed;
        }
        FloorChange::None
    }

    pub(super) fn change_state(&mut self, state: DoorState, has_stored: bool) -> FloorChange {
        let old = self.last_state;
        self.last_state = state;
        if self.hide_visually_only {
            self.remove_tile_on_open = false;
            self.restore_tile_on_close = false;
            self.remove_on_opening = false;
            return match state {
                DoorState::Opening | DoorState::Open => FloorChange::OpenHole,
                DoorState::Closing | DoorState::Closed => FloorChange::CoverWithWalkableTile,
                DoorState::Denying | DoorState::Emagging => FloorChange::None,
            };
        }
        if self.always_hide_tiles {
            self.set_always_hide_options();
        }
        if state == DoorState::Closed {
            self.tiles_removed = false;
            return if self.always_hide_tiles || (self.restore_tile_on_close && has_stored) {
                FloorChange::Restore
            } else {
                FloorChange::None
            };
        }
        let remove_now = if self.remove_on_opening {
            state == DoorState::Opening
        } else {
            state == DoorState::Open && old != DoorState::Open
        };
        if !self.remove_tile_on_open || self.tiles_removed || !remove_now {
            return FloorChange::None;
        }
        self.tiles_removed = true;
        if self.always_hide_tiles {
            FloorChange::CoverWithWalkableTile
        } else if !self.restore_tile_on_close && has_stored {
            FloorChange::None
        } else {
            FloorChange::Remove {
                remember: self.restore_tile_on_close,
            }
        }
    }

    pub(super) fn visual_floor_at_start(state: DoorState) -> FloorChange {
        match state {
            DoorState::Opening | DoorState::Open => FloorChange::OpenHole,
            _ => FloorChange::CoverWithWalkableTile,
        }
    }

    fn set_always_hide_options(&mut self) {
        self.remove_tile_on_open = true;
        self.restore_tile_on_close = true;
        self.remove_on_opening = true;
    }
}

#[cfg(test)]
#[path = "policy_tests.rs"]
mod tests;
