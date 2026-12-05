//! OnDamageModify: урон зоны, чистое лечение и сущности без KDWounds.

use super::*;

fn damage(values: &[(&str, i32)]) -> DamageSpecifier {
    DamageSpecifier::new(values.iter().map(|(key, amount)| (*key, FixedPoint2::new(*amount))))
}

#[test]
fn only_positive_known_types_are_resisted() {
    let mut hit = damage(&[("Slash", 20), ("Blunt", -2), ("Heat", 10), ("Poison", 5)]);
    scale_health_damage(&mut hit, ZoneProtection {
        slash: 0.5, burn: 1.0, ..ZoneProtection::default()
    }, false);
    assert_eq!(hit, damage(&[("Slash", 10), ("Blunt", -2), ("Poison", 5)]));
}

#[test]
fn already_missing_zone_absorbs_mapped_damage_only() {
    let mut hit = damage(&[("Slash", 20), ("Cold", 2), ("Blunt", -2), ("Poison", 5)]);
    scale_health_damage(&mut hit, ZoneProtection::default(), true);
    assert_eq!(hit, damage(&[("Blunt", -2), ("Poison", 5)]));
}

#[test]
fn stock_targets_and_net_healing_bypass_zone_logic() {
    let mut world = World::new();
    install_server(&mut world);
    let stock = world.spawn_empty().id();
    let patient = world.spawn(Wounds::default()).id();
    for (target, initial) in [
        (stock, damage(&[("Slash", 20)])),
        (patient, damage(&[("Slash", 3), ("Heat", -5)])),
    ] {
        let mut event = DamageModify { original_damage: initial.clone(), damage: initial.clone(), origin: None };
        modify_health_damage(&mut world, target, &mut event);
        assert_eq!(event.damage, initial);
    }
    assert!(world.get::<Wounds>(patient).unwrap().zones.is_empty());
}
