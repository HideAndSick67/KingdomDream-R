use super::level;

#[test]
fn first_threshold_grants_the_first_level() {
    assert_eq!(level(0.0, 50.0), 0);
    assert_eq!(level(49.99, 50.0), 0);
    assert_eq!(level(50.0, 50.0), 1);
    assert_eq!(level(149.99, 50.0), 1);
    assert_eq!(level(150.0, 50.0), 2);
}
