//! Обычный сбор плодов инструментом без уничтожения растения.
//! Источник: Content.Shared/_CE/Farming/CESharedFarmingSystem.Gather.cs и
//! Components/CEPlantGatherOnInteractComponent.cs @ bb84097c31a1bab3c6d1712fb9aab865ca1e56c4.
//! Нет пока: предсказание на клиенте, сбор при разрушении и рубка растения.

use std::f32::consts::TAU;

use astrocore_audio::{AudioWorldExt, SoundSpecifier};
use astrocore_ecs::{EventWorldExt, GameRng, RegistryWorldExt};
use astrocore_map::{EntityCoordinates, SpawnWorldExt, TransformWorldExt};
use astrocore_math::{Angle, Vec2};
use bevy_ecs::{component::Component, entity::Entity, world::World};
use indexmap::IndexSet;
use serde::{Deserialize, Serialize};

use crate::{
    Side,
    do_after::{DoAfterArgs, DoAfterDone, DoAfterWorldExt},
    fixed_point::FixedPoint2,
    interaction::InteractUsing,
    whitelist::EntityWhitelist,
};

use super::{growth::Plant, produce::Producing};
use super::super::skill_points::experience;

#[derive(Component, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct GatherOnInteract {
    tool_whitelist: EntityWhitelist,
    #[serde(default)]
    gather_keys: IndexSet<String>,
    #[serde(default = "default_delay")]
    gather_delay: f64,
    #[serde(default = "default_sound")]
    gather_sound: SoundSpecifier,
    #[serde(default = "default_experience")]
    experience_for_gathering_prototype: String,
    #[serde(default = "default_amount")]
    experience_for_gathering_amount: f32,
}

pub(super) const fn default_delay() -> f64 { 1.0 }
pub(super) fn default_sound() -> SoundSpecifier { SoundSpecifier::collection("CEGrassGathering") }
pub(super) fn default_experience() -> String { "Athletic".into() }
pub(super) const fn default_amount() -> f32 { 0.02 }

#[derive(Clone)]
struct Gather {
    keys: IndexSet<String>,
}

// RoundToEqualLevels(growth, 1, maxProduce + 1) из Content.Shared/Rounding/ContentHelpers.cs.
// MidpointRounding.ToZero усекает дробную часть, а полная зрелость даёт ровно maxProduce.
pub(super) fn produce_count(growth: f32, maximum: i32) -> i32 {
    if !growth.is_finite() || growth <= 0.0 || maximum <= 0 {
        return 0;
    }
    if growth >= 1.0 {
        return maximum;
    }
    (f64::from(growth) * (f64::from(maximum) + 1.0)) as i32
}

fn interact(world: &mut World, entity: Entity, event: &mut InteractUsing) {
    if event.handled || world.get::<Plant>(entity).is_none() {
        return;
    }
    let Some(config) = world.get::<GatherOnInteract>(entity) else { return; };
    let Some(producing) = world.get::<Producing>(entity) else { return; };
    if !config.tool_whitelist.is_valid(world, event.used)
        || !config.gather_keys.iter().any(|key| producing.gather_keys.get(key)
            .is_some_and(|entry| produce_count(entry.growth, entry.max_produce) > 0))
    {
        return;
    }

    let mut request = DoAfterArgs::new(
        event.user, config.gather_delay, Some(entity), Some(event.used), Some(entity),
    );
    request.break_on_damage = true;
    request.break_on_move = true;
    request.break_on_hand_change = true;
    request.block_duplicate = false;
    request.cancel_duplicate = false;
    let action = Gather { keys: config.gather_keys.clone() };
    let sound = config.gather_sound.clone();
    if let Some(at) = world.map_coordinates(entity) {
        world.play_at(&sound, at, None);
    }
    event.handled = world.try_start_do_after(request, action).ok();
}

fn done(world: &mut World, entity: Entity, event: &mut DoAfterDone<Gather>) {
    if event.cancelled || event.handled || world.get::<Plant>(entity).is_none() {
        return;
    }
    let Some(at) = world.coordinates(entity) else { return; };
    let Some(config) = world.get::<GatherOnInteract>(entity) else { return; };
    let xp_kind = config.experience_for_gathering_prototype.clone();
    let xp_amount = FixedPoint2::from_f32(config.experience_for_gathering_amount);
    let Some(producing) = world.get::<Producing>(entity) else { return; };
    let offset = producing.gather_offset.max(0.0);
    let picked: Vec<_> = event.event.keys.iter().filter_map(|key| {
        let entry = producing.gather_keys.get(key)?;
        let count = produce_count(entry.growth, entry.max_produce);
        (count > 0).then(|| (key, entry.result.clone(), count))
    }).collect();
    event.handled = true;

    // Снимаем урожай до спавна: синхронные обработчики спавна не соберут его повторно.
    if !picked.is_empty() && let Some(mut producing) = world.get_mut::<Producing>(entity) {
        for (key, _, _) in &picked {
            if let Some(entry) = producing.gather_keys.get_mut(*key) {
                entry.growth = 0.0;
            }
        }
    }
    for (_, prototype, count) in picked {
        for _ in 0..count {
            if spawn_drop(world, &prototype, at, offset, true) {
                experience::try_add(world, event.user, &xp_kind, xp_amount);
            }
        }
    }
}

// RobustToolbox RandomExtensions.NextVector2 @ b6ddb30dd86d34f6772b7b063eca0438a82ce47b.
pub(super) fn spawn_drop(
    world: &mut World, prototype: &str, mut at: EntityCoordinates,
    radius: f32, random_radius_limit: bool,
) -> bool {
    let (delta, rotation) = world.get_resource_mut::<GameRng>().map_or(
        (Vec2::ZERO, Angle::ZERO),
        |mut rng| {
            let limit = if random_radius_limit { rng.range_f32(0.0, radius) } else { radius };
            let direction = Angle::radians(rng.range_f32(0.0, TAU));
            let length = rng.range_f32(0.0, limit);
            let rotation = Angle::radians(rng.range_f32(0.0, TAU));
            (direction.rotate(Vec2::new(length, 0.0)), rotation)
        },
    );
    at.position += delta;
    let Ok(item) = world.spawn_attached(prototype, at) else { return false; };
    let _ = world.set_local_rotation(item, rotation);
    true
}

pub(super) fn install(world: &mut World, side: Side) {
    world.register_data_component_as::<GatherOnInteract>("CEPlantGatherOnInteract");
    if side.is_server() {
        world.subscribe::<GatherOnInteract, InteractUsing>(interact);
        world.subscribe::<GatherOnInteract, DoAfterDone<Gather>>(done);
    }
}

#[cfg(test)]
#[path = "gather_tests.rs"]
mod tests;
