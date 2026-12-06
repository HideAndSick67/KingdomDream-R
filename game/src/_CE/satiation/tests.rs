//! Пороговый поиск первого уровня и ограничение значения.

use super::*;

#[test]
fn uses_the_highest_reached_threshold_and_respects_null() {
    let kind = SatiationType {
        min: 0.0, max: 100.0, decay_rate: 0.0347,
        thresholds: vec![(95.0, Some("Critical".into())), (50.0, Some("Well".into())), (0.0, None)],
    };
    assert_eq!(kind.effect(49.99), None);
    assert_eq!(kind.effect(50.0), Some("Well"));
    assert_eq!(kind.effect(100.0), Some("Critical"));
}

#[test]
fn adjusts_only_satiation_types_the_entity_already_has() {
    let mut world = World::new();
    let subject = world.spawn(Satiations { satiations: [("Hunger".into(), 50.0)].into(), ..Satiations::default() }).id();
    let kind = SatiationType { min: 0.0, max: 100.0, decay_rate: 0.0347, thresholds: Vec::new() };
    set(&mut world, subject, "Hunger", &kind, 150.0, false);
    set(&mut world, subject, "Thirst", &kind, 50.0, false);
    let state = world.get::<Satiations>(subject).unwrap();
    assert_eq!(state.satiations.get("Hunger"), Some(&100.0));
    assert!(!state.satiations.contains_key("Thirst"));
}
