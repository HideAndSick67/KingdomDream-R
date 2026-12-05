//! Порог открытой раны и швы из оригинального SharedKDWoundsSystem.

use super::super::{BodyZone, WoundKind, ZoneWounds};
use super::*;

#[test]
fn strongest_open_type_per_zone_counts_once_and_sutures_do_not_heal() {
    let mut wounds = Wounds::default();
    wounds.zones.insert(BodyZone::Head, ZoneWounds { slash_severity: 0.5, puncture_severity: 0.25, ..ZoneWounds::default() });
    wounds.zones.insert(BodyZone::Torso, ZoneWounds { puncture_severity: 0.25, ..ZoneWounds::default() });
    wounds.zones.insert(BodyZone::LeftHand, ZoneWounds { slash_severity: 0.1, burn_severity: 0.75, ..ZoneWounds::default() });
    assert_eq!(bleed_from_wounds(&wounds), 1.5);
    assert!(suture(&mut wounds));
    assert!(!suture(&mut wounds));
    assert_eq!(bleed_from_wounds(&wounds), 0.0);
    let zone = wounds.zones.get_mut(&BodyZone::Head).unwrap();
    assert_eq!(zone.slash_severity, 0.5);
    zone.add_severity(WoundKind::Slash, 0.125);
    assert_eq!(bleed_from_wounds(&wounds), 1.25);
}
