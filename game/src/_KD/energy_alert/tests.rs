use super::*;

#[test]
fn kd_rounding_uses_the_alert_max_severity_as_level_count() {
    assert_eq!(severity(0.0, 100.0, 11), Some(0));
    assert_eq!(severity(0.01, 100.0, 11), Some(1));
    assert_eq!(severity(50.0, 100.0, 11), Some(5));
    assert_eq!(severity(99.9, 100.0, 11), Some(9));
    assert_eq!(severity(100.0, 100.0, 11), Some(10));
    assert_eq!(severity(50.0, 100.0, 0), None);
}
