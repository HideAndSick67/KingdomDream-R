//! Воздушная опора _CE: невесомость и стабилизация высоты.
//! Источник: Content.Shared/_CE/FlightStatusEffect/CEGravityCaughtStatusEffectSystem.cs
//! @ bb84097c31a1bab3c6d1712fb9aab865ca1e56c4.
//! Нет пока: активации амулетом и эффектов скорости, звука и света.

use astrocore_ecs::{EventWorldExt, LifecycleWorldExt, RegistryWorldExt};
use bevy_ecs::{component::Component, entity::Entity, world::World};
use serde::{Deserialize, Serialize};

use crate::{Side, gravity::refresh_weightless, status_effect::{
    StatusEffect, StatusEffectApplied, StatusEffectRemoved, effects_with_comp,
}};

use super::components::CeZPhysics;

const TARGET_HEIGHT: f32 = 0.5;

#[derive(Component, Serialize, Deserialize)]
struct GravityCaught {}

#[derive(Component, Default)]
struct AirCaught;

pub(crate) fn is_active(world: &World, entity: Entity) -> bool {
    world.get::<AirCaught>(entity).is_some()
}

pub(super) fn correction(height: f32) -> f32 {
    (TARGET_HEIGHT - height) * 0.1
}

fn applied(world: &mut World, _: Entity, event: &mut StatusEffectApplied) {
    let Some(mut physics) = world.get_mut::<CeZPhysics>(event.target) else { return; };
    physics.local_position = TARGET_HEIGHT;
    physics.velocity = 0.0;
    world.ensure_comp::<AirCaught>(event.target);
    refresh_weightless(world, event.target);
}

fn removed(world: &mut World, effect: Entity, event: &mut StatusEffectRemoved) {
    let another = effects_with_comp::<GravityCaught>(world, event.target).into_iter()
        .any(|entity| entity != effect && world.get::<StatusEffect>(entity).is_some_and(|s| s.applied));
    if !another && world.remove_comp::<AirCaught>(event.target) {
        refresh_weightless(world, event.target);
    }
}

pub(super) fn install(world: &mut World, side: Side) {
    world.register_data_component_as::<GravityCaught>("CEGravityCaughtStatusEffect");
    if side.is_server() {
        world.subscribe::<GravityCaught, StatusEffectApplied>(applied);
        world.subscribe::<GravityCaught, StatusEffectRemoved>(removed);
    }
}

#[cfg(test)]
#[path = "air_caught_tests.rs"]
mod tests;
