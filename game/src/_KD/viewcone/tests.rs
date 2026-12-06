//! Исходные углы, сложение экипировки, ближняя область и сглаживание конуса.

use super::*;

#[test]
fn equipped_modifiers_multiply_then_eye_loss_only_narrows_its_side() {
    assert_eq!(angle_after_gear(300.0, [0.5, 2.0].into_iter()), 300.0);
    assert_eq!(angle_after_gear(300.0, [1.5, 2.0].into_iter()), 360.0);
    let eyes = EyeHealth { right_eye_hp: 0.0, ..EyeHealth::default() };
    let halves = target_halves(300.0, Some(eyes));
    assert_eq!(halves, ConeHalves { left: 150.0, right: 60.0 });
    assert!(halves.contains(-90.0, 4.0, 1.0));
    assert!(!halves.contains(90.0, 4.0, 1.0));
    assert!(halves.contains(90.0, 0.25, 1.0));
    assert!(!halves.contains(60.0, 4.0, 1.0));
}

#[test]
fn first_frame_snaps_and_existing_values_follow_the_original_half_life() {
    let target = ConeHalves { left: 60.0, right: 150.0 };
    assert_eq!(ConeHalves::default().approach(target, LERP_HALF_LIFE), target);
    let initial = ConeHalves { left: 150.0, right: 150.0 };
    assert_eq!(initial.approach(target, LERP_HALF_LIFE), ConeHalves { left: 105.0, right: 150.0 });
}
