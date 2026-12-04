//! Температура изменяемой смеси клеток при осадках, без замены газов.
//! Источник: Content.Server/_KD/Weather/KDWeatherTemperatureSystem.cs (SetTemperature),
//! KingdomDream @ bb84097c31a1bab3c6d1712fb9aab865ca1e56c4.
//! Нет пока: отдельного ручного слоя крыши из карт, действует общая проверка укрытия погоды.

use std::collections::BTreeMap;

use astrocore_ecs::Paused;
use astrocore_map::{Map, MapGrid, TileRef, Transform, TransformWorldExt};
use bevy_ecs::{entity::Entity, world::World};

use super::{EXPOSED, SHELTERED, cover, map_air};
use crate::atmos::GridAtmosphere;
use crate::atmos::gas::{GasMixture, TCMB, TMAX};

fn target(baseline: f32, delta: f32, exposed: bool) -> f32 {
    let factor = if exposed { EXPOSED } else { SHELTERED };
    (baseline + delta * factor).clamp(TCMB, TMAX)
}

fn apply_temperature(air: &mut GasMixture, temperature: f32) {
    // set_temperature пропускает неизменяемые смеси и не трогает моли.
    air.set_temperature(temperature);
}

pub(super) fn apply(world: &mut World, map: Entity, delta: f32) {
    let Some(data) = world.get::<Map>(map) else { return; };
    let grids: Vec<_> = std::iter::once(map)
        .chain(data.grids().iter().copied().filter(|grid| *grid != map))
        .collect();
    let mut baselines = BTreeMap::new();
    let mut changes = Vec::new();
    for grid in grids {
        if world.get::<Paused>(grid).is_some()
            || world.get::<Transform>(grid).and_then(Transform::map) != Some(map)
        {
            continue;
        }
        let (Some(tiles), Some(pose), Some(atmos)) = (
            world.get::<MapGrid>(grid),
            world.world_transform(grid),
            world.get::<GridAtmosphere>(grid),
        ) else {
            continue;
        };
        changes.clear();
        for (index, cell) in atmos.live_tiles() {
            let Some(air) = cell.air.as_ref().filter(|air| !air.immutable) else { continue; };
            let Some(level) = pose.level.checked_add(cell.coord.z) else { continue; };
            let Some(base) = *baselines.entry(level)
                .or_insert_with(|| map_air::baseline(world, map, level))
            else {
                continue;
            };
            let tile = tiles.tile(cell.coord);
            if tile.type_id == 0 {
                continue;
            }
            let exposed = delta != 0.0 && !cover::covered(
                world, map, level, TileRef { grid, coord: cell.coord, tile },
            );
            let temperature = target(base, delta, exposed);
            if temperature != air.temperature() {
                changes.push((index, temperature));
            }
        }
        if let Some(mut atmos) = world.get_mut::<GridAtmosphere>(grid) {
            for &(index, temperature) in &changes {
                if let Some(air) = atmos.tile_mut(index).air.as_mut() {
                    apply_temperature(air, temperature);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests;
