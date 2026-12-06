//! Настройки хирургической нити и исходное условие AlchemyVision.

use super::*;

#[test]
fn reads_original_charges_and_defaults_to_five() {
    assert_eq!(serde_json::from_str::<SurgicalThread>("{}").unwrap().uses_remaining, 5);
    assert_eq!(serde_json::from_str::<SurgicalThread>(r#"{"usesRemaining":2}"#).unwrap().uses_remaining, 2);
}

#[test]
fn learned_skill_is_required_not_just_free_to_learn() {
    let mut world = World::new();
    let user = world.spawn(CeSkillStorage {
        free_learned_skills: vec![ALCHEMY_VISION.to_owned()],
        ..CeSkillStorage::default()
    }).id();
    assert!(!has_alchemy_vision(&world, user));
    world.get_mut::<CeSkillStorage>(user).unwrap().learned_skills.push(ALCHEMY_VISION.to_owned());
    assert!(has_alchemy_vision(&world, user));
}
