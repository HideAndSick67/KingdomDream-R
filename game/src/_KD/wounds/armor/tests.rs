//! Проверки выбора защиты GetKDZoneProtectionEvent, KingdomDream @ bb84097c31a1bab3c6d1712fb9aab865ca1e56c4.

use super::*;

fn piece(base: f32, typed: &[(WoundKind, f32)]) -> Armor {
    Armor {
        modifiers: Default::default(),
        price_multiplier: 1.0,
        show_armor_on_examine: true,
        zone_protection: [(BodyZone::Torso, base)].into(),
        type_zone_protection: typed.iter().map(|(kind, value)| {
            (*kind, [(BodyZone::Torso, *value)].into())
        }).collect(),
    }
}

#[test]
fn strongest_explicit_type_overrides_the_strongest_base() {
    let inner = piece(0.5, &[(WoundKind::Slash, 0.4), (WoundKind::Blunt, 0.0)]);
    let outer = piece(0.9, &[(WoundKind::Slash, 0.6), (WoundKind::Burn, 1.3)]);
    let result = resolve_zone([&inner, &outer], BodyZone::Torso);
    assert_eq!(result, ZoneProtection { blunt: 0.0, slash: 0.6, puncture: 0.9, burn: 1.0 });
    assert_eq!(resolve_zone([&inner, &outer], BodyZone::Head), ZoneProtection::default());
}

#[test]
fn consumes_original_fields_and_defaults_for_existing_armor() {
    let stock: Armor = serde_json::from_str(r#"{"modifiers":{}}"#).unwrap();
    assert_eq!(resolve_zone([&stock], BodyZone::Head), ZoneProtection::default());
    let kd: Armor = serde_json::from_str(r#"{
        "modifiers":{},
        "zoneProtection":{"Head":0.5},
        "typeZoneProtection":{"Slash":{"Head":0.25}}
    }"#).unwrap();
    assert_eq!(resolve_zone([&kd], BodyZone::Head).slash, 0.25);
    assert_eq!(resolve_zone([&kd], BodyZone::Head).burn, 0.5);
}
