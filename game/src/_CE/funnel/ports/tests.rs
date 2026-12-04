//! Направление воронки по Content.Server/_CE/Funnel/CEFunnelSystem.cs,
//! KingdomDream @ bb84097c31a1bab3c6d1712fb9aab865ca1e56c4.
//! Нет пока: игровой проверки с конвейером и хранилищем.

use super::{Angle, TileCoord, inlet};

#[test]
fn input_follows_rotation_and_never_jumps_between_floors() {
    let at = TileCoord::new(5, -4, -2);
    assert_eq!(inlet(at, Angle::ZERO), Some(TileCoord::new(5, -3, -2)));
    assert_eq!(inlet(at, Angle::degrees(90.0)), Some(TileCoord::new(4, -4, -2)));
    assert_eq!(inlet(at, Angle::degrees(180.0)), Some(TileCoord::new(5, -5, -2)));
}
