use super::*;

#[test]
fn charge_brackets_and_net_flow_follow_the_reference() {
    assert_eq!([0.0, 1.0, 25.0, 50.0, 99.0, 100.0].map(|c| charge_level(c, 100.0)), [0, 1, 1, 2, 4, 5]);
    assert_eq!(flow(0.0, 4.0), 1);
    assert_eq!(flow(4.0, 4.0), 0);
    assert_eq!(flow(4.0, 0.0), 2);
    assert!(!may_publish(Some((2, Duration::ZERO)), 3, Duration::from_secs(1)));
    assert!(may_publish(Some((2, Duration::ZERO)), 3, Duration::from_millis(1001)));
}
