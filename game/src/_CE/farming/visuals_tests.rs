//! Номера стадий в CEClientFarmingSystem.cs @ bb84097c31a1bab3c6d1712fb9aab865ca1e56c4.

use super::growing_stage;

#[test]
fn original_rsi_indices_start_at_one_and_round_to_the_nearest_stage() {
    assert_eq!(growing_stage(0.0, 4), 1);
    assert_eq!(growing_stage(0.375, 4), 2);
    assert_eq!(growing_stage(0.99, 4), 4);
}
