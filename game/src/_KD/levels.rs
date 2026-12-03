//! Сборка первой пары Vicho на одном MapId.
//! Источник: Content.Server/_CE/ZLevels/Core/CEZLevelsSystem.cs и
//! Resources/Prototypes/_KD/Maps/Vicho.yml @ bb84097c31a1bab3c6d1712fb9aab865ca1e56c4.
//! Нет пока: загрузка остальных этажей и перенос настроек карты по этажам.

use astrocore_data::DataNode;
use astrocore_map::{MapId, MapLoadOptions, MapLoadReport, MapLoadWorldExt};
use bevy_ecs::entity::Entity;
use bevy_ecs::world::World;

use crate::stations::{GameMap, add_grid_to_station, resource_path};

pub(crate) struct FirstPair {
    pub station: String,
    pub below: String,
}

fn paths(component: &DataNode, field: &str) -> Result<Vec<String>, String> {
    let Some(field) = component.get(field) else {
        return Ok(Vec::new());
    };
    field
        .as_seq()
        .ok_or("список файлов этажей не является последовательностью")?
        .iter()
        .map(|path| {
            path.as_str()
                .filter(|path| !path.is_empty())
                .map(resource_path)
                .ok_or_else(|| "некорректный путь файла этажа".into())
        })
        .collect()
}

fn ordered(below: Vec<String>, above: Vec<String>) -> Result<Vec<(i16, String)>, String> {
    let below_count = i16::try_from(below.len()).map_err(|_| "слишком много нижних этажей")?;
    let above_count = i16::try_from(above.len()).map_err(|_| "слишком много верхних этажей")?;
    Ok((-below_count..0)
        .zip(below)
        .chain((1..=above_count).zip(above))
        .collect())
}

pub(crate) fn first_pair(map: &GameMap) -> Result<Option<FirstPair>, String> {
    if map.id != "Vicho" {
        return Ok(None);
    }
    let mut matches = map.stations.iter().flat_map(|(station, config)| {
        config
            .components
            .iter()
            .filter(|node| node.get("type").and_then(DataNode::as_str) == Some("CEStationZLevels"))
            .map(move |node| (station, node))
    });
    let (station, node) = matches.next().ok_or("Vicho: нет CEStationZLevels")?;
    if matches.next().is_some() {
        return Err("Vicho: найдено несколько CEStationZLevels".into());
    }
    let (_, below) = ordered(paths(node, "mapsBelow")?, paths(node, "mapsAbove")?)?
        .into_iter()
        .find(|(z, _)| *z == -1)
        .ok_or("Vicho: у основного этажа нет нижнего соседа")?;
    Ok(Some(FirstPair {
        station: station.clone(),
        below,
    }))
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

pub(crate) fn read_floor(world: &World, pair: &FirstPair) -> Result<DataNode, String> {
    let text = crate::map_commands::read_map_file(world, &pair.below)?;
    astrocore_data::parse_yaml(&text).map_err(|err| format!("{}: {err}", pair.below))
}

pub(crate) fn import_floor(
    world: &mut World,
    map: MapId,
    floor: &DataNode,
    initialize: bool,
) -> Result<Vec<Entity>, String> {
    let report = world
        .load_floor(
            floor,
            map,
            MapLoadOptions {
                z: -1,
                initialize,
                map_id: None,
            },
        )
        .map_err(|err| err.to_string())?;
    require_complete(&report)?;
    Ok(report.grids)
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
    crate::ce::z_levels::network::bind_station(world, base, extra);
    Ok(())
}

#[cfg(test)]
#[path = "levels_tests.rs"]
mod tests;
