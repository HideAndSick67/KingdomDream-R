//! Номиналы и формат сумм из CESharedCurrencySystem.cs @ bb84097c31a1bab3c6d1712fb9aab865ca1e56c4.
use super::*;

#[test]
fn platinum_is_paid_out_but_displayed_as_gold() {
    assert_eq!(DENOMINATIONS.map(|coin| coin.value), [1, 10, 100, 1000]);
    assert_eq!(display_values(1023).map(|(_, count)| count), [10, 2, 3]);
    assert_eq!(display_values(0).map(|(_, count)| count), [0, 0, 0]);
}
