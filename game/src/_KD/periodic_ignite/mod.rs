//! Content.Server/_KD/EntityEffects/PeriodicIgnite/KDPeriodicIgnite{Component,System}.cs,
//! KingdomDream @ bb84097c31a1bab3c6d1712fb9aab865ca1e56c4.
//! Серверный импульс огня для прототипов с KDPeriodicIgnite.
//! Нет пока: новых прототипов-носителей; модуль не меняет существующие источники огня.

use std::{collections::BTreeMap, time::Duration};

use astrocore_ecs::{GameTime, GameWorldExt, Paused, RegistryWorldExt, Update};
use astrocore_map::{ContainerWorldExt, MapCoordinates, TransformWorldExt};
use bevy_ecs::{component::Component, entity::Entity, query::{With, Without}, world::World};
use serde::{Deserialize, Serialize};

use crate::{
    Side,
    flammable::{Flammable, adjust_fire_stacks, ignite},
};

#[derive(Clone, Copy, Debug, Component, Deserialize, Serialize)]
#[serde(default, rename_all = "camelCase")]
struct KDPeriodicIgnite {
    radius: f32,
    interval: f64,
    fire_stacks_to_add: f32,
    #[serde(skip)]
    next_ignition: Duration,
}

impl Default for KDPeriodicIgnite {
    fn default() -> Self {
        Self {
            radius: 0.3,
            interval: 3.0,
            fire_stacks_to_add: 1.0,
            next_ignition: Duration::ZERO,
        }
    }
}

impl KDPeriodicIgnite {
    fn next_tick(self, now: Duration) -> Option<Duration> {
        if now < self.next_ignition || !self.radius.is_finite() || self.radius < 0.0
            || !self.fire_stacks_to_add.is_finite()
        {
            return None;
        }
        // Как в референсе: не воспроизводить пропущенные импульсы подряд.
        let period = Duration::try_from_secs_f64(self.interval).ok()?;
        Some(now.saturating_add(period))
    }
}

fn in_range(source: MapCoordinates, target: MapCoordinates, radius: f32) -> bool {
    source.map == target.map && source.z == target.z
        && (target.position - source.position).length_squared() <= radius * radius
}

fn tick(world: &mut World) {
    let now = world.resource::<GameTime>().cur_time();
    let mut query = world.query_filtered::<(Entity, &KDPeriodicIgnite), Without<Paused>>();
    let due: Vec<_> = query.iter(world).filter_map(|(entity, pulse)| {
        let next = pulse.next_tick(now)?;
        let at = world.map_coordinates(entity).filter(|at| at.position.is_finite());
        Some((entity, *pulse, next, at))
    }).collect();
    if due.is_empty() {
        return;
    }

    let mut by_level: BTreeMap<_, Vec<(Entity, MapCoordinates)>> = BTreeMap::new();
    if due.iter().any(|(_, _, _, at)| at.is_some()) {
        let mut query = world.query_filtered::<Entity, (With<Flammable>, Without<Paused>)>();
        for target in query.iter(world) {
            if !world.is_in_container_or_nested(target)
                && let Some(at) = world.map_coordinates(target).filter(|at| at.position.is_finite())
            {
                by_level.entry((at.map.0, at.z)).or_default().push((target, at));
            }
        }
        for targets in by_level.values_mut() {
            targets.sort_unstable_by(|a, b| a.1.position.x.total_cmp(&b.1.position.x));
        }
    }

    for (entity, pulse, next, at) in due {
        let Some(mut live) = world.get_mut::<KDPeriodicIgnite>(entity) else { continue };
        live.next_ignition = next;
        let Some(at) = at else { continue };
        let Some(targets) = by_level.get(&(at.map.0, at.z)) else { continue };
        let start = targets.partition_point(|(_, pos)| pos.position.x < at.position.x - pulse.radius);
        let end = targets.partition_point(|(_, pos)| pos.position.x <= at.position.x + pulse.radius);
        for &(target, pos) in &targets[start..end] {
            if !in_range(at, pos, pulse.radius) {
                continue;
            }
            // Сначала попытка поджечь, затем прибавление стаков без принудительного поджигания.
            // Таким образом первый импульс может подготовить сухую цель к следующему.
            if world.get::<Flammable>(target).is_some_and(|fire| !fire.on_fire) {
                ignite(world, target);
            }
            adjust_fire_stacks(world, target, pulse.fire_stacks_to_add, false);
        }
    }
}

pub(super) fn install(world: &mut World, side: Side) {
    world.register_data_component::<KDPeriodicIgnite>();
    if side.is_server() {
        world.add_game_systems(Update, tick);
    }
}

#[cfg(test)]
mod tests;
