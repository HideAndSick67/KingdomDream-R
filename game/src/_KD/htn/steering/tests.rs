//! Проверки направления, точной дистанции и таймаута шага (чистая логика).

use super::*;

#[test]
fn direction_keeps_diagonal_and_uses_walk_near_waypoint() {
    assert_eq!(buttons(Vec2::new(1.0, 1.0), false), MoveButtons::RIGHT.union(MoveButtons::UP));
    assert_eq!(buttons(Vec2::new(-1.0, 0.1), true), MoveButtons::LEFT.union(MoveButtons::WALK));
    assert_eq!(buttons(Vec2::ZERO, true), MoveButtons::NONE);
}

#[test]
fn stalls_without_approach_and_resets_on_progress() {
    let mut progress = Progress::default();
    assert!(!progress.stalled(2.0, 0.5));
    assert!(!progress.stalled(2.0, 1.25));
    assert!(!progress.stalled(1.5, 0.5));
    assert!(!progress.stalled(1.49, 1.0));
    assert!(progress.stalled(1.51, 0.5));
}

#[test]
fn positive_range_is_checked_at_actual_position() {
    assert!(!in_range(Vec2::ZERO, Vec2::new(0.7, 0.0), 0.6));
    assert!(in_range(Vec2::ZERO, Vec2::new(0.58, 0.0), 0.6));
    assert!(in_range(Vec2::ZERO, Vec2::new(0.15, 0.0), 0.0));
}
