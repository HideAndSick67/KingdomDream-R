use super::*;

#[test]
fn only_solutions_use_the_reaction_scale() {
    let volume = Some(FixedPoint2::new(6));
    assert_eq!(delta_for(2.0, 0.25, None, true), 2.0);
    assert_eq!(delta_for(2.0, 0.25, volume, false), 0.5);
    assert_eq!(delta_for(2.0, 0.25, volume, true), 3.0);
}

#[test]
fn changes_keep_legacy_fixed_point_rounding_and_sign() {
    let volume = Some(FixedPoint2::new(10));
    assert_eq!(delta_for(-2.0, 0.125, volume, true), -2.5);
    assert_eq!(delta_for(0.125, 0.384, volume, false), 0.04);
}
