use super::*;

#[test]
fn hunger_uses_an_authoritative_anchor_and_upper_thresholds() {
    let mut state = LegacyHunger::default();
    state.set_anchor(150.0, 7.0);
    assert!(state.recalc(7.0));
    assert_eq!(state.current_threshold, Threshold::Okay);
    assert!((state.value(17.0) - 149.605).abs() < 0.001);
    assert_eq!(state.threshold(100.0), Threshold::Peckish);
    assert_eq!(state.threshold(50.0), Threshold::Starving);
    assert_eq!(state.threshold(50.01), Threshold::Peckish);
    assert_eq!(state.threshold(0.0), Threshold::Dead);
}

#[test]
fn reagent_bonus_doubles_positive_amount_only() {
    assert_eq!(reagent_delta(1.5, 3.0), 9.0);
    assert_eq!(reagent_delta(-1.5, 3.0), -4.5);
    assert_eq!(reagent_delta(1.5, 0.0), 0.0);
}
