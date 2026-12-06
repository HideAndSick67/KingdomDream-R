//! Проверки восстановления обоих глаз от дозы KDHealEyes.

use super::*;

#[test]
fn restores_each_eye_separately_without_exceeding_max() {
    let mut world = World::new();
    let subject = world.spawn(EyeHealth { left_eye_hp: 0.0, right_eye_hp: 28.0, ..EyeHealth::default() }).id();
    let effect = HealEyes { amount: 6.0 };
    effect.apply(&mut world, subject, 0.5, None);
    let eyes = world.get::<EyeHealth>(subject).unwrap();
    assert_eq!((eyes.left_eye_hp, eyes.right_eye_hp), (3.0, 30.0));
    effect.apply(&mut world, subject, -1.0, None);
    assert_eq!(world.get::<EyeHealth>(subject).unwrap().left_eye_hp, 3.0);
}
