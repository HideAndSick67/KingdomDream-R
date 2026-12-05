//! Состояние цели, при котором завершает работу исходный MeleeOperator.

use super::*;
use crate::mobs::MobStateComponent;

#[test]
fn default_melee_finishes_when_target_is_no_longer_alive() {
    let mut world = World::new();
    let target = world.spawn(MobStateComponent::default()).id();
    assert!(!passed_threshold(&world, target, MobState::Alive));
    world.get_mut::<MobStateComponent>(target).unwrap().current_state = MobState::Critical;
    assert!(passed_threshold(&world, target, MobState::Alive));
    assert!(!passed_threshold(&world, target, MobState::Critical));
}
