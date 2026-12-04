//! Проверка обоих бюджетов из CEFarmingSystem.Kudzu.cs @ bb84097c31a1bab3c6d1712fb9aab865ca1e56c4.

use super::enough;

#[test]
fn both_budgets_must_cover_the_same_spread_attempt() {
    assert!(!enough(49.0, 50.0, 50.0, 50.0));
    assert!(!enough(50.0, 49.0, 50.0, 50.0));
    assert!(enough(50.0, 50.0, 50.0, 50.0));
    assert!(!enough(5.0, 5.0, 50.0, 50.0));
}
