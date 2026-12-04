//! Сборка Vicho на одном MapId.
//! Источник: Content.Server/_CE/ZLevels/Core/CEZLevelsSystem.cs и
//! Resources/Prototypes/_KD/Maps/Vicho.yml @ bb84097c31a1bab3c6d1712fb9aab865ca1e56c4.
//! Нет пока: погоды, визуальных теней крыш и атмосферы по этажам.

use astrocore_data::DataNode;
use astrocore_map::{MapId, MapLoadOptions, MapLoadReport, MapLoadWorldExt};
use bevy_ecs::entity::Entity;
use bevy_ecs::world::World;

use crate::stations::{GameMap, add_grid_to_station};

use super::levels_plan;

pub(crate) struct FloorInput {
    z: i16,
    path: String,
    document: DataNode,
}

pub(crate) struct StationInputs {
    pub(crate) station: String,
    pub(crate) floors: Vec<FloorInput>,
}

pub(crate) fn read_all(world: &World, map: &GameMap) -> Result<Option<StationInputs>, String> {
    let Some(plan) = levels_plan::for_map(map)? else {
        return Ok(None);
    };
    let floors = plan.files.into_iter().map(|(z, path)| {
        let document = levels_plan::read(world, &path)?;
        Ok(FloorInput { z, path, document })
    }).collect::<Result<Vec<_>, String>>()?;
    Ok(Some(StationInputs { station: plan.station, floors }))
}

pub(crate) fn require_complete(report: &MapLoadReport) -> Result<(), String> {
    if report.unknown_tiles.is_empty()
        && report.unknown_prototypes.is_empty()
        && report.errors.is_empty()
    {
        return Ok(());
    }
    Err(format!(
        "{} неизвестных тайлов, {} неизвестных прототипов, {} ошибок загрузки",
        report.unknown_tiles.len(),
        report.unknown_prototypes.len(),
        report.errors.len()
    ))
}

pub(crate) fn import_floors(
    world: &mut World,
    map: MapId,
    floors: &[FloorInput],
) -> Result<Vec<Entity>, String> {
    let mut grids = Vec::new();
    for floor in floors {
        let label = |error: String| format!("Vicho: этаж {} ({}): {error}", floor.z, floor.path);
        let report = world
            .load_floor(
                &floor.document,
                map,
                MapLoadOptions {
                    z: floor.z,
                    initialize: false,
                    map_id: None,
                },
            )
            .map_err(|err| label(err.to_string()))?;
        require_complete(&report).map_err(label)?;
        if report.grids.is_empty() {
            return Err(format!("Vicho: на этаже {} нет гридов", floor.z));
        }
        grids.extend(report.grids);
    }
    Ok(grids)
}

pub(crate) fn install_daylight(
    world: &mut World,
    map: Entity,
    game_map: &GameMap,
    input: &StationInputs,
) {
    let Some(station) = game_map.stations.get(&input.station) else { return; };
    super::weather::attach(world, map, &station.components);
    let Some(environment) = station.components.iter().find(|node| {
        node.get("type").and_then(DataNode::as_str) == Some("CEStationZLevels")
    })
        .and_then(|levels| levels.get("zLevelsComponentOverrides"))
        .and_then(DataNode::as_seq)
    else {
        return;
    };
    let floors = std::iter::once(0).chain(input.floors.iter().map(|floor| floor.z));
    crate::ce::day_cycle::attach(world, map, floors, environment);
    crate::ce::roof::attach(world, map, environment);
}

pub(crate) fn join_station(
    world: &mut World,
    base: Entity,
    extra: &[Entity],
) -> Result<(), String> {
    let station = world
        .get::<crate::stations::StationMember>(base)
        .ok_or("Vicho: основной грид не привязан к станции")?
        .station;
    for &grid in extra {
        add_grid_to_station(world, station, grid, None);
    }
    for grid in std::iter::once(base).chain(extra.iter().copied()) {
        super::player_placed_tiles::protect(world, grid);
    }
    crate::ce::z_levels::network::bind_station(world, base, extra);
    Ok(())
}

#[cfg(test)]
#[path = "levels_tests.rs"]
mod tests;
