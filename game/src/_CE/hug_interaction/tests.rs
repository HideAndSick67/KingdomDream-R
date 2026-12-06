//! Условия оригинального объятия: нет действия по себе, в критическом состоянии или поверх другого клика.

use super::*;

#[test]
fn click_hugs_only_a_different_living_target_if_not_already_handled() {
    let mut world = World::new();
    let user = world.spawn_empty().id();
    let target = world.spawn_empty().id();
    let mut event = InteractHand { user, target, handled: false };

    assert!(can_hug(&event, Some(MobState::Alive)));
    assert!(!can_hug(&event, Some(MobState::Critical)));
    assert!(!can_hug(&event, Some(MobState::Dead)));
    event.handled = true;
    assert!(!can_hug(&event, Some(MobState::Alive)));
    event.handled = false;
    event.target = user;
    assert!(!can_hug(&event, Some(MobState::Alive)));
}
