//! Опыт идёт пользователю без умножения на масштаб; заряд меняется у цели с масштабом.

use super::*;
use crate::{battery::charge, testing::{spawn_at, station, world_with}};

#[test]
fn experience_requires_a_user_and_skill_storage_on_target() {
    let mut world = world_with("
- type: skillPoint
  id: TestSkill
- type: kdExperiencePoint
  id: TestXP
  skillPointType: TestSkill
  levelingUpScale: 50
");
    let target = world.spawn(CeSkillStorage::default()).id();
    let user = world.spawn(CeSkillStorage::default()).id();
    let no_storage = world.spawn_empty().id();
    let effect = AddExperience { kind: "TestXP".into(), amount: FixedPoint2::new(50) };

    effect.apply(&mut world, target, 1.0, None);
    effect.apply(&mut world, no_storage, 1.0, Some(user));
    assert!(world.get::<CeSkillStorage>(user).unwrap().experience_points.is_empty());
    effect.apply(&mut world, target, 0.25, Some(user));
    let storage = world.get::<CeSkillStorage>(user).unwrap();
    assert_eq!(storage.experience_points["TestXP"], FixedPoint2::new(50));
    assert_eq!(storage.skill_points["TestSkill"].max, FixedPoint2::new(1));
    assert!(world.get::<CeSkillStorage>(target).unwrap().experience_points.is_empty());
}

#[test]
fn charge_uses_event_scale_on_internal_battery() {
    let mut world = world_with("
- type: entity
  id: TestBattery
  components:
  - type: Battery
    maxCharge: 100
    startingCharge: 20
");
    let grid = station(&mut world);
    let target = spawn_at(&mut world, "TestBattery", grid, 1, 1);
    let effect = ChargeChange { delta: -6.0, safe: true };

    effect.apply(&mut world, target, 0.5, None);
    assert_eq!(charge(&world, target), 17.0);
}
