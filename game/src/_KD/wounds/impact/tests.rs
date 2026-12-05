//! Отдельные зоны, смешанные игровые типы урона и пороги прототипа.

use crate::fixed_point::FixedPoint2;

use super::*;

fn damage(entries: &[(&str, i32)]) -> DamageSpecifier {
    DamageSpecifier::new(entries.iter().map(|(id, amount)| (*id, FixedPoint2::new(*amount))))
}

#[test]
fn unmapped_damage_does_not_create_empty_zone_and_full_protection_blocks_it() {
    let mut wounds = Wounds::default();
    assert!(record(&mut wounds, BodyZone::Head, &damage(&[("Poison", 100)]), ZoneProtection::default(), 0.02, None, false).is_none());
    assert!(record(&mut wounds, BodyZone::Head, &damage(&[("Slash", 100)]), ZoneProtection { slash: 1.0, ..ZoneProtection::default() }, 0.02, None, false).is_none());
    assert!(wounds.zones.is_empty());
}

#[test]
fn cut_reopens_suture_but_does_not_trigger_physical_removal_by_itself() {
    let mut wounds = Wounds::default();
    wounds.zones.entry(BodyZone::LeftArm).or_default().sutured = true;
    let hit = record(&mut wounds, BodyZone::LeftArm, &damage(&[("Slash", 60), ("Heat", 20)]), ZoneProtection::default(), 0.02, None, false).unwrap();
    assert!(hit.removal.sever);
    assert_eq!(wounds.zones[&BodyZone::LeftArm].slash_severity, 1.0);
    assert!(wounds.zones[&BodyZone::LeftArm].bleeding());
    assert!(!wounds.zones[&BodyZone::LeftArm].severed);
}
