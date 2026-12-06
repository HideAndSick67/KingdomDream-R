use super::*;

#[test]
fn collision_scale_and_cooldown_match_source_boundaries() {
    assert_eq!(impact_scale(19.99, 20.0, 0.5, None, 2.0), None);
    assert_eq!(impact_scale(20.0, 20.0, 0.5, None, 2.0), Some(0.5));
    assert_eq!(impact_scale(40.0, 20.0, 0.5, Some(1.99), 2.0), None);
    assert_eq!(impact_scale(40.0, 20.0, 0.5, Some(2.0), 2.0), Some(1.0));
    assert_eq!(impact_scale(60.0, 20.0, 0.5, None, 2.0), Some(1.5));
}
