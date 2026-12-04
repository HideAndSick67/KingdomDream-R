//! Плавный холод осадков для смеси карты, тайлов и сущностей под открытым небом.
//! Источник: Content.Server/_KD/Weather/KDWeatherTemperatureSystem.cs,
//! KingdomDream @ bb84097c31a1bab3c6d1712fb9aab865ca1e56c4.
//! Нет пока: отдельных температурных зон внутри одного этажа.

mod tiles;

use astrocore_data::DataNode;
use astrocore_ecs::{GameTime, Paused};
use astrocore_map::{MapGrid, TileCoord, TileRef, Transform, TransformWorldExt};
use astrocore_prototypes::Prototypes;
use bevy_ecs::{
    component::Component,
    entity::Entity,
    query::{Or, With, Without},
    resource::Resource,
    world::World,
};

use super::{NetworkWeather, cover};
use crate::atmos::map_air;
use crate::temperature::{Temperature, change_heat};

const INTERVAL: f32 = 0.25;
const TRANSITION: f32 = 3.0;
const SHELTERED: f32 = 0.5;
const EXPOSED: f32 = 1.5;
const CHILL_RATE: f32 = 0.04;

#[derive(Resource, Default)]
struct Accumulator(f32);

#[derive(Component)]
struct Cooling(f32);

fn smooth(current: f32, target: f32, elapsed: f32) -> f32 {
    let next = current + (target - current) * (1.0 - (-elapsed / TRANSITION).exp());
    if target == 0.0 && next.abs() < 0.01 { 0.0 } else { next }
}

pub(super) fn update(world: &mut World) {
    let time = world.resource::<GameTime>();
    let dt = time.frame_time();
    let now = time.cur_time().as_secs_f64();
    let elapsed = {
        let mut clock = world.get_resource_or_insert_with(Accumulator::default);
        clock.0 += dt;
        if clock.0 < INTERVAL {
            return;
        }
        std::mem::take(&mut clock.0)
    };
    let maps: Vec<_> = world
        .query_filtered::<Entity, (Or<(With<NetworkWeather>, With<Cooling>)>, Without<Paused>)>()
        .iter(world)
        .filter(|&map| map_air::has_authored_air(world, map))
        .collect();
    let mut cold_maps = std::collections::BTreeMap::new();
    for map in maps {
        let target: f32 = world.get::<NetworkWeather>(map).into_iter()
            .flat_map(|weather| weather.active(now))
            .filter_map(|phase| {
                world.get_resource::<Prototypes>()?.resolved_node("weather", &phase.prototype)
                    ?.get("temperatureDelta")
                    .and_then(DataNode::as_str)?.parse::<f32>().ok()
            })
            .filter(|value| value.is_finite())
            .sum();
        let target = if target.is_finite() { target } else { 0.0 };
        let current = world.get::<Cooling>(map).map_or(0.0, |state| state.0);
        let delta = smooth(current, target, elapsed);
        if delta != current {
            if delta == 0.0 {
                world.entity_mut(map).remove::<Cooling>();
            } else {
                world.entity_mut(map).insert(Cooling(delta));
            }
            map_air::set_weather_offset(world, map, delta * SHELTERED);
        }
        // Последний проход при delta=0 возвращает тайлы к исходной температуре карты.
        if delta != 0.0 || current != 0.0 {
            tiles::apply(world, map, delta);
        }
        if delta < 0.0 {
            cold_maps.insert(map, delta);
        }
    }
    if cold_maps.is_empty() {
        return;
    }
    let cooling: Vec<_> = world.query_filtered::<(Entity, &Temperature, &Transform), Without<Paused>>()
        .iter(world).filter_map(|(entity, temp, transform)| {
            let map = transform.map()?;
            let delta = *cold_maps.get(&map)?;
            let grid = transform.grid()?;
            let pose = world.world_transform(grid)?;
            let position = world.world_transform(entity)?;
            let z = position.level.checked_sub(pose.level)?;
            let coord = TileCoord::containing(pose.to_local(position.position), z);
            let tile = world.get::<MapGrid>(grid)?.tile(coord);
            // Оригинал проверяет CanWeatherAffect для тайла на собственном гриде тела.
            if tile.type_id == 0 || cover::covered(world, map, position.level, TileRef { grid, coord, tile }) {
                return None;
            }
            let target = map_air::baseline(world, map, position.level)? + delta * EXPOSED;
            let difference = temp.temperature - target;
            (difference > 0.0 && temp.heat_capacity.is_finite() && temp.heat_capacity > 0.0)
                .then_some((entity, difference * CHILL_RATE * elapsed * temp.heat_capacity))
        }).collect();
    for (entity, heat) in cooling {
        change_heat(world, entity, -heat, false);
    }
}

#[cfg(test)]
mod tests;
