//! Тайминг Content.Server/_KD/LocationTrigger/KDLocationTriggerSystem.cs @ bb84097c31a1bab3c6d1712fb9aab865ca1e56c4.
use super::playback_time;

#[test]
fn configured_hold_does_not_outlive_source() {
    assert_eq!(playback_time(30.0, 12.0, 5.0), (7.0, true));
    assert_eq!(playback_time(30.0, 4.0, 5.0), (4.0, false));
}

#[test]
fn no_configured_hold_uses_natural_length() {
    assert_eq!(playback_time(0.0, 16.0, 5.0), (16.0, false));
}
