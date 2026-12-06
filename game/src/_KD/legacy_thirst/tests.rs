use super::*;

#[test]
fn thresholds_use_smallest_upper_bound_and_clamp() {
    let mut thirst = LegacyThirst::default();
    for (amount, expected) in [
        (-1.0, Threshold::Dead),
        (150.0, Threshold::Parched),
        (150.01, Threshold::Thirsty),
        (300.0, Threshold::Thirsty),
        (450.0, Threshold::Okay),
        (451.0, Threshold::OverHydrated),
        (1000.0, Threshold::OverHydrated),
    ] {
        thirst.set(amount);
        assert_eq!(thirst.threshold(), expected);
    }
    assert_eq!(thirst.starting_thirst, 600.0);
}

#[test]
fn kd_bonus_only_applies_to_positive_thirst_factor() {
    assert_eq!(satiation_delta(4.0, 2.0), 9.0);
    assert_eq!(satiation_delta(-4.0, 2.0), -8.0);
    assert_eq!(satiation_delta(0.0, 2.0), 0.0);
}
