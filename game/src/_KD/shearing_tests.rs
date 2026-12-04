//! Контракт отрастания шерсти из KDShearingSystem @ bb84097c31a1bab3c6d1712fb9aab865ca1e56c4.

use bevy_ecs::world::World;

use super::{KdShearing, Regrow, advance_regrowth};
use crate::mobs::{MobState, MobStateComponent};

#[test]
fn shorn_animal_regrows_when_time_runs_out() {
    let mut world = World::new();
    let animal = world.spawn((
        KdShearing { is_sheared: true, ..Default::default() },
        Regrow(3.0),
    )).id();
    advance_regrowth(&mut world, 2.0);
    assert!(world.get::<KdShearing>(animal).unwrap().is_sheared);
    advance_regrowth(&mut world, 1.0);
    assert!(!world.get::<KdShearing>(animal).unwrap().is_sheared);
    assert!(world.get::<Regrow>(animal).is_none());
}

#[test]
fn shorn_corpse_never_regrows() {
    let mut world = World::new();
    let mut mob = MobStateComponent::default();
    mob.current_state = MobState::Dead;
    let animal = world.spawn((
        KdShearing { is_sheared: true, ..Default::default() },
        Regrow(3.0),
        mob,
    )).id();
    advance_regrowth(&mut world, 1.0);
    assert!(world.get::<KdShearing>(animal).is_none());
    assert!(world.get::<Regrow>(animal).is_none());
}
