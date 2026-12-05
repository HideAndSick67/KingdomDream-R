//! KDRopeStakeSystem.cs, KingdomDream @ bb84097c31a1bab3c6d1712fb9aab865ca1e56c4.
use super::*;

#[test]
fn ordinary_buckle_actions_do_not_bypass_rope_actions() {
    let mut data = KDRopeStake::default();
    assert!(!permitted(&data, false, true));
    assert!(!permitted(&data, true, false));
    data.binding = true;
    assert!(permitted(&data, false, true));
    assert!(!permitted(&data, false, false));
    assert!(!permitted(&data, true, false));
    data.binding = false;
    data.releasing = true;
    assert!(permitted(&data, true, false));
}
