//! KDCompassClientSystem.cs, KingdomDream @ bb84097c31a1bab3c6d1712fb9aab865ca1e56c4.
use super::*;

#[test]
fn arrow_stays_a_dot_for_another_floor_or_the_same_tile() {
    let start = Vec2::new(1.0, 1.0);
    assert_eq!(needle(start, Vec2::new(5.0, 7.0), false), Needle::Dot);
    assert_eq!(needle(start, Vec2::new(1.9, 1.9), true), Needle::Dot);
    assert_eq!(needle(start, Vec2::new(1.0, 0.6), true), Needle::Dot);
    assert_eq!(needle(start, Vec2::new(1.0, 3.0), true), Needle::Arrow(Angle::ZERO));
}
