//! У исторического эффекта масштаб зависит от наличия раствора на самой цели.

use super::*;

#[test]
fn legacy_ordinary_body_takes_full_fatigue() {
    let effect = StaminaChange { delta: -5.0, scaling: Scaling::Legacy { by_quantity: true } };
    assert_eq!(effect.delta_at(0.25, None), -5.0);
    assert_eq!(effect.delta_at(0.25, Some(8.0)), -10.0);
    let effect = StaminaChange { delta: -5.0, scaling: Scaling::Legacy { by_quantity: false } };
    assert_eq!(effect.delta_at(0.25, Some(8.0)), -1.25);
}

#[test]
fn modern_effect_always_uses_event_scale() {
    let effect = StaminaChange { delta: 10.0, scaling: Scaling::Modern };
    assert_eq!(effect.delta_at(0.5, None), 5.0);
    assert_eq!(effect.delta_at(0.5, Some(8.0)), 5.0);
}
