//! Исходные правила выбора игровой зоны и детерминированные исходы поверх seeded RNG.

use super::*;

#[test]
fn neck_resolves_to_head_or_torso_and_resets_real_attacker_streak() {
    let mut rng = GameRng::seeded(9);
    let mut streak = 5;
    let mut roll = HitRoll { downed: true, neck_to_head: Some(true), ..HitRoll::default() };
    assert_eq!(choose_hit(BodyZone::Neck, &mut streak, roll, &mut rng), HitOutcome::Direct(BodyZone::Head));
    assert_eq!(streak, 0);
    roll.neck_to_head = Some(false);
    assert_eq!(choose_hit(BodyZone::Neck, &mut streak, roll, &mut rng), HitOutcome::Direct(BodyZone::Torso));
}

#[test]
fn forced_miss_and_forced_graze_match_the_source_fallback() {
    let mut rng = GameRng::seeded(9);
    let mut streak = 0;
    let mut roll = HitRoll { downed: true, force_miss: Some(true), ..HitRoll::default() };
    assert_eq!(choose_hit(BodyZone::Head, &mut streak, roll, &mut rng), HitOutcome::Miss);
    assert_eq!(streak, 1);
    roll.force_graze = Some(true);
    assert_eq!(choose_hit(BodyZone::Head, &mut streak, roll, &mut rng), HitOutcome::Graze(BodyZone::Torso));
    assert_eq!(streak, 0);
}

#[test]
fn originless_damage_does_not_clear_streak() {
    let mut rng = GameRng::seeded(1);
    let mut streak = 5;
    let roll = HitRoll { force_miss: Some(false), has_origin: false, ..HitRoll::default() };
    for _ in 0..32 {
        let zone = manual_zone(&mut rng);
        assert!(!matches!(zone, BodyZone::Neck | BodyZone::Groin));
        assert_eq!(choose_hit(zone, &mut streak, roll, &mut rng), HitOutcome::Direct(zone));
    }
    assert_eq!(streak, 5);
}
