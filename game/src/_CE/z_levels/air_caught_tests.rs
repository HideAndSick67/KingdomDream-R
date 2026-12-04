//! Знаковая поправка высоты из CEGravityCaughtStatusEffectSystem.cs @ bb84097c31a1bab3c6d1712fb9aab865ca1e56c4.

use super::correction;

#[test]
fn vertical_velocity_guides_back_to_half_a_level() {
    assert!(correction(0.25) > 0.0);
    assert_eq!(correction(0.5), 0.0);
    assert!(correction(0.75) < 0.0);
}
