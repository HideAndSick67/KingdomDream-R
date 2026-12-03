//! Профиль высоты лестницы из CESharedZLevelsSystem.Movement.cs, KingdomDream
//! @ bb84097c31a1bab3c6d1712fb9aab865ca1e56c4.

use super::{Direction, Vec2, curve_position, sample};

#[test]
fn interpolates_original_stairs_and_handles_empty_curves() {
    assert_eq!(sample(&[], 0.5), None);
    assert_eq!(sample(&[1.05], 0.5), Some(1.05));
    assert_eq!(sample(&[1.05, 1.05, 0.1], 0.5), Some(1.05));
    assert!((sample(&[1.05, 1.05, 0.1], 1.0).unwrap() - 0.1).abs() < 1e-6);
}

#[test]
fn rotating_a_stair_changes_its_ascent_direction() {
    let local = Vec2::new(0.25, 0.75);
    assert_eq!(curve_position(Direction::West, false, local), 0.75);
    assert_eq!(curve_position(Direction::East, false, local), 0.25);
    assert_eq!(curve_position(Direction::North, true, local), 0.5);
}
