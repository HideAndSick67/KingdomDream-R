use super::*;

#[test]
fn damage_uses_highest_crossed_positive_threshold() {
    let fp = FixedPoint2::from_f32;
    let thresholds = BTreeMap::from([(fp(0.0), 0.1), (fp(60.0), 0.7), (fp(70.0), 0.6), (fp(80.0), 0.5)]);
    for (damage, expected) in [
        (0.0, None), (59.99, None), (60.0, Some(0.7)), (69.99, Some(0.7)),
        (70.0, Some(0.6)), (80.0, Some(0.5)), (200.0, Some(0.5)),
    ] {
        assert_eq!(threshold_speed(fp(damage), &thresholds), expected);
    }
}

#[test]
fn clothing_only_modifies_remaining_slowdown() {
    let speed = clothing_speed(0.5, 0.5);
    assert!((speed - 0.75).abs() < f32::EPSILON);
    assert!((clothing_speed(speed, 0.5) - 0.875).abs() < f32::EPSILON);
    assert_eq!(clothing_speed(1.2, 0.5), 1.2);
}
