//! Урон от столкновения из KingdomDream @ bb84097c31a1bab3c6d1712fb9aab865ca1e56c4.
//! Content.Shared/Damage/{Components/DamageOnHighSpeedImpactComponent,
//! Systems/DamageOnHighSpeedImpactSystem}.cs. Нет пока: краткой красной подсветки.
use std::time::Duration;

use astrocore_audio::{AudioParams, AudioWorldExt, SoundSpecifier};
use astrocore_ecs::{EventWorldExt, GameTime, RegistryWorldExt};
use astrocore_map::MapGrid;
use astrocore_physics::{Fixtures, GRID_FIXTURE, Physics, StartCollide};
use bevy_ecs::{component::Component, entity::Entity, world::World};
use serde::{Deserialize, Serialize};

use crate::{
    Side, damage::{DamageSpecifier, Damageable, DamageableWorldExt},
    random::random, stun::try_update_stun_duration,
};

fn minimum_speed() -> f32 { 20.0 }
fn speed_damage_factor() -> f32 { 0.5 }
fn stun_chance() -> f32 { 0.25 }
fn stun_seconds() -> f32 { 1.0 }
fn damage_cooldown() -> f32 { 2.0 }

#[derive(Component, Clone, Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
struct Impact {
    #[serde(default = "minimum_speed")]
    minimum_speed: f32,
    #[serde(default = "speed_damage_factor")]
    speed_damage_factor: f32,
    sound_hit: SoundSpecifier,
    #[serde(default = "stun_chance")]
    stun_chance: f32,
    #[serde(default = "stun_seconds")]
    stun_seconds: f32,
    #[serde(default = "damage_cooldown")]
    damage_cooldown: f32,
    damage: DamageSpecifier,
    #[serde(skip)]
    last_hit: Option<f64>,
}

fn hard(world: &World, entity: Entity, fixture: &str) -> bool {
    if fixture == GRID_FIXTURE && world.get::<MapGrid>(entity).is_some()
        && world.get::<Physics>(entity).is_some()
    {
        return true;
    }
    world.get::<Fixtures>(entity).and_then(|f| f.fixtures.get(fixture))
        .is_some_and(|f| f.hard)
}

fn impact_scale(speed: f32, minimum: f32, factor: f32, elapsed: Option<f64>, cooldown: f32) -> Option<f32> {
    if minimum <= 0.0 || !minimum.is_finite() || !speed.is_finite() || !factor.is_finite()
        || speed < minimum || elapsed.is_some_and(|e| e < f64::from(cooldown))
    {
        return None;
    }
    Some(factor * speed / minimum)
}

fn on_contact(world: &mut World, entity: Entity, event: &mut StartCollide) {
    if world.get::<Damageable>(entity).is_none()
        || !hard(world, entity, &event.our_fixture)
        || !hard(world, event.other_entity, &event.other_fixture)
    {
        return;
    }
    // Физика поднимает StartCollide до записи результата решения контакта в Physics.
    let Some(speed) = world.get::<Physics>(entity).map(|physics| physics.linear_velocity.length()) else {
        return;
    };
    let now = world.get_resource::<GameTime>().map_or(0.0, |time| time.cur_time().as_secs_f64());
    let Some(mut state) = world.get_mut::<Impact>(entity) else { return; };
    let Some(scale) = impact_scale(speed, state.minimum_speed, state.speed_damage_factor,
        state.last_hit.map(|time| now - time), state.damage_cooldown) else { return; };
    state.last_hit = Some(now);
    let (chance, seconds, damage, sound) = (
        state.stun_chance, state.stun_seconds, state.damage.scale(scale), state.sound_hit.clone(),
    );

    // Оригинальная система проверяет шанс независимо от размера нанесённого урона.
    if random(world).prob(chance)
        && let Ok(duration) = Duration::try_from_secs_f32(seconds)
    {
        try_update_stun_duration(world, entity, Some(duration), false);
    }
    world.change_damage(entity, &damage, false, true, None);
    let sound = sound.with_params(AudioParams { variation: Some(0.125), volume: -0.125, ..AudioParams::default() });
    world.play_entity(&sound, entity, None);
}

pub(super) fn install(world: &mut World, side: Side) {
    world.register_data_component_as::<Impact>("KDDamageOnHighSpeedImpact");
    if side.is_server() {
        world.subscribe::<Impact, StartCollide>(on_contact);
    }
}

#[cfg(test)]
mod tests;
