//! Множители и пересылка урона активному эффекту.

use std::time::Duration;

use crate::{
    damage::DamageableWorldExt,
    fixed_point::FixedPoint2,
    status_effect::try_add_status_effect_duration,
    testing::{spawn_at, station, world_with},
};

use super::*;

#[test]
fn per_type_multiplier_is_applied_after_global() {
    let settings = Modifiers {
        global_defence: 0.6,
        defence: Some(BTreeMap::from([("Heat".to_owned(), 0.5)])),
    };
    let mut damage = DamageSpecifier::new([
        ("Heat", FixedPoint2::new(10)),
        ("Blunt", FixedPoint2::new(20)),
    ]);
    settings.apply(&mut damage);
    assert_eq!(damage.types["Heat"], FixedPoint2::new(3));
    assert_eq!(damage.types["Blunt"], FixedPoint2::new(12));
}

#[test]
fn only_active_effect_modifies_resistible_damage() {
    let mut world = world_with(r#"
- type: entity
  id: Target
  components:
  - type: Damageable
- type: entity
  id: Effect
  components:
  - type: StatusEffect
  - type: CP14DamageModifierStatusEffect
    globalDefence: 1.4
"#);
    let grid = station(&mut world);
    let target = spawn_at(&mut world, "Target", grid, 1, 1);
    let damage = DamageSpecifier::new([("Blunt", FixedPoint2::new(10))]);
    let apply = |world: &mut World, ignore| world.change_damage(target, &damage, ignore, false, None);
    assert_eq!(apply(&mut world, false).total(), FixedPoint2::new(10));
    assert!(try_add_status_effect_duration(&mut world, target, "Effect", Duration::from_secs(10), None).is_some());
    assert_eq!(apply(&mut world, false).total(), FixedPoint2::new(14));
    assert_eq!(apply(&mut world, true).total(), FixedPoint2::new(10));
}
