//! Зональное лечение из SharedKDWoundsSystem, KingdomDream @ bb84097c31a1bab3c6d1712fb9aab865ca1e56c4.

use super::*;
use crate::fixed_point::FixedPoint2;

#[test]
fn ranks_only_types_the_item_heals_and_never_picks_a_missing_part() {
    let mut wounds = Wounds::default();
    wounds.zones.entry(BodyZone::Head).or_default().burn_severity = 1.0;
    wounds.zones.entry(BodyZone::Torso).or_default().slash_severity = 0.4;
    let lost = wounds.zones.entry(BodyZone::LeftArm).or_default();
    lost.slash_severity = 0.9;
    lost.severed = true;
    let damage = DamageSpecifier::new([("Slash", FixedPoint2::new(-100)), ("Heat", FixedPoint2::new(10))]);
    let types = healable_wound_types(&damage);
    assert_eq!(most_wounded(&wounds, types), Some(BodyZone::Torso));
    assert_eq!(apply_zone(&mut wounds, BodyZone::LeftArm, &damage, 0.02), 0.0);
    assert!((apply_zone(&mut wounds, BodyZone::Torso, &damage, 0.02) - 20.0).abs() < 0.0001);
    assert_eq!(wounds.zones[&BodyZone::Torso].slash_severity, 0.0);
    assert_eq!(wounds.zones[&BodyZone::Head].burn_severity, 1.0);
}
