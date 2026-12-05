//! Объём порции по SliceableFoodSystem.cs @ bb84097c31a1bab3c6d1712fb9aab865ca1e56c4.
use super::*;

#[test]
fn portions_derive_from_current_food_volume() {
    assert_eq!(portion(FixedPoint2::new(9), 4), Some(FixedPoint2::from_f32(2.25)));
    assert_eq!(portion(FixedPoint2::new(9), 0), None);
}
