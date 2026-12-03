use super::{BTreeSet, next_level};

#[test]
fn extends_signed_range_without_replacing_existing_floor() {
    let levels = BTreeSet::from([-1, 0, 2]);
    assert_eq!(next_level(&levels, true), Some(3));
    assert_eq!(next_level(&levels, false), Some(-2));
}

#[test]
fn rejects_overflow_in_either_direction() {
    let levels = BTreeSet::from([i16::MIN, 0, i16::MAX]);
    assert_eq!(next_level(&levels, true), None);
    assert_eq!(next_level(&levels, false), None);
}
