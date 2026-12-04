//! Стационарный бур с питанием, уроном по лучу и бонусной добычей.
//! Источник: `Content.Shared/_CE/Drill/{CEDrillComponent,CESharedDrillSystem}.cs`
//! KingdomDream @ bb84097c31a1bab3c6d1712fb9aab865ca1e56c4.
//! Группы луча по умолчанию соответствуют исходнику; явная маска 0 отключает попадания.
//! Нет пока: клиентское предсказание и красная вспышка попадания.

use std::{collections::HashSet, time::Duration};

use astrocore_ecs::{EventWorldExt, GameTime, GameWorldExt, MetaData, Paused, RegistryWorldExt, Update};
use astrocore_map::TransformWorldExt;
use astrocore_math::Vec2;
use astrocore_physics::{CollisionGroups, Ray, RayWorldExt, group_bits};
use bevy_ecs::{component::Component, entity::Entity, world::World};
use serde::{Deserialize, Serialize};

use crate::{
    Side, ambient_sound::set_ambience,
    combat::{MeleeWeapon, play_hit_sound},
    damage::DamageableWorldExt, damage_other_on_hit::highest_damage_sound,
    jittering::{Jittering, add_jitter},
    power::{ApcPowerReceiver, PowerChanged, is_powered},
    random::random,
};

#[derive(Component, Debug, Clone, Copy, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
struct Drill {
    collision_mask: CollisionGroups,
    enabled: bool,
    jitter_amplitude: f32,
    jitter_freq: f32,
    extra_ore_every: i32,
    #[serde(skip)]
    next_damage_time: Duration,
}

impl Default for Drill {
    fn default() -> Self {
        Self {
            collision_mask: CollisionGroups(
                ["MobMask", "Impassable", "MachineMask", "Opaque"]
                    .into_iter()
                    .filter_map(group_bits)
                    .fold(0, |mask, group| mask | group),
            ),
            enabled: false,
            jitter_amplitude: 0.5,
            jitter_freq: 1000.0,
            extra_ore_every: 0,
            next_damage_time: Duration::ZERO,
        }
    }
}

/// Снимаем только дрожание, добавленное буром, не эффекты других систем.
#[derive(Component)]
struct DrillJitter(Duration);

pub(super) fn gets_extra_ore(world: &World, entity: Entity, extraction: i32) -> bool {
    world.get::<Drill>(entity).is_some_and(|drill| {
        drill.extra_ore_every > 0 && extraction % drill.extra_ore_every == 0
    })
}

fn on_power(world: &mut World, unit: Entity, event: &mut PowerChanged) {
    let now = world.resource::<GameTime>().cur_time();
    let delay = random(world).next_f32();
    if let Some(mut drill) = world.get_mut::<Drill>(unit) {
        drill.enabled = event.powered;
        drill.next_damage_time = now + Duration::from_secs_f32(delay);
    }
    set_ambience(world, unit, event.powered);
}

fn update(world: &mut World) {
    let now = world.resource::<GameTime>().cur_time();
    let mut query = world.query::<(Entity, &DrillJitter)>();
    let expired: Vec<_> = query.iter(world)
        .filter_map(|(entity, stop)| {
            (stop.0 <= now || !is_powered(world, entity)).then_some(entity)
        })
        .collect();
    for entity in expired {
        world.entity_mut(entity).remove::<(DrillJitter, Jittering)>();
    }

    let mut query = world.query::<(Entity, &Drill, &MeleeWeapon)>();
    let due: Vec<_> = query.iter(world)
        .filter(|(entity, drill, _)| {
            drill.enabled && drill.next_damage_time <= now
                && world.get::<Paused>(*entity).is_none()
                && !world.get::<MetaData>(*entity).is_some_and(MetaData::terminating)
                && (world.get::<ApcPowerReceiver>(*entity).is_none() || is_powered(world, *entity))
        })
        .map(|(entity, drill, melee)| (entity, *drill, melee.clone()))
        .collect();
    for (entity, drill, melee) in due {
        let Some(interval) = Duration::try_from_secs_f32(1.0 / melee.attack_rate)
            .ok().filter(|_| melee.attack_rate.is_finite() && melee.attack_rate > 0.0)
        else {
            continue;
        };
        let next = now.saturating_add(interval.max(Duration::from_millis(1)));
        let Some(mut state) = world.get_mut::<Drill>(entity) else { continue; };
        state.next_damage_time = next;
        if !melee.range.is_finite() || melee.range <= 0.0 {
            continue;
        }
        let (Some(origin), Some(transform)) =
            (world.map_coordinates(entity), world.world_transform(entity))
        else {
            continue;
        };
        let angle = transform.rotation.0;
        let ray = Ray {
            origin,
            direction: Vec2::new(angle.sin(), -angle.cos()),
            max_distance: melee.range,
            mask: drill.collision_mask,
        };
        let hits = world.intersect_ray(ray, &|candidate| candidate == entity, false);
        if hits.is_empty() {
            continue;
        }
        let kind = highest_damage_sound(world, &melee.damage);
        let mut seen = HashSet::new();
        for hit in hits {
            if !seen.insert(hit.entity) {
                continue;
            }
            world.change_damage(hit.entity, &melee.damage, false, true, Some(entity));
            play_hit_sound(world, hit.entity, kind.as_deref(), None, &melee);
        }
        if world.get::<DrillJitter>(entity).is_some() || world.get::<Jittering>(entity).is_none() {
            add_jitter(world, entity, drill.jitter_amplitude, drill.jitter_freq);
            world.entity_mut(entity).insert(DrillJitter(next));
        }
    }
}

pub(crate) fn install(world: &mut World, side: Side) {
    world.register_data_component_as::<Drill>("CEDrill");
    if side.is_server() {
        world.subscribe::<Drill, PowerChanged>(on_power);
        world.add_game_systems(Update, update);
    }
}
