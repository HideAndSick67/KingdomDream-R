//! Данные AlchoholmakingSystem.cs @ bb84097c31a1bab3c6d1712fb9aab865ca1e56c4.
use std::collections::BTreeMap;
use super::*;

#[test]
fn stacked_ingredients_count_per_prototype() {
    let actual = recipes::counts([("wheat".into(), 4), ("wheat".into(), 2), ("apple".into(), 1)]);
    assert_eq!(actual, BTreeMap::from([("apple".to_owned(), 1), ("wheat".to_owned(), 6)]));
}
