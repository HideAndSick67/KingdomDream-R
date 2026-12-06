//! Расчёт защиты и углов зрения из KDEyesComponent и KDEyesSystem.

use super::*;

#[test]
fn only_best_headgear_changes_the_hit_chance() {
    assert_eq!(hit_chance(0.1, [0.5, 0.5].into_iter()), 0.05);
    assert_eq!(hit_chance(0.1, [1.0, 0.6].into_iter()), 0.0);
}

#[test]
fn two_default_hits_blind_one_eye_and_shrink_only_its_side() {
    let mut eyes = EyeHealth::default();
    eyes.damage_eye(true, 15.0);
    assert_eq!(eyes.cone_halves(180.0), (90.0, 90.0));
    eyes.damage_eye(true, 15.0);
    assert_eq!(eyes.cone_halves(180.0), (60.0, 90.0));
    assert_eq!(eyes.right_eye_hp, 30.0);
    eyes.damage_eye(false, 45.0);
    assert!(eyes.fully_blind());
    assert_eq!(eyes.cone_halves(180.0), (0.0, 0.0));
}

#[test]
fn original_eye_defaults_keep_initial_hp_independent_of_max() {
    let eyes: EyeHealth = serde_json::from_str(r#"{"maxEyeHp":45}"#).unwrap();
    assert_eq!(eyes.max_eye_hp, 45.0);
    assert_eq!(eyes.left_eye_hp, 30.0);
}
