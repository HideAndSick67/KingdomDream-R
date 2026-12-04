//! Границы RoundToEqualLevels из KingdomDream @ bb84097c31a1bab3c6d1712fb9aab865ca1e56c4.

use super::produce_count;

#[test]
fn apple_yield_steps() {
    assert_eq!(produce_count(0.199, 4), 0);
    assert_eq!(produce_count(0.201, 4), 1);
    assert_eq!(produce_count(0.5, 4), 2);
    assert_eq!(produce_count(0.79, 4), 3);
    assert_eq!(produce_count(0.9, 4), 4);
    assert_eq!(produce_count(1.0, 4), 4);
}
