//! Порядок файлов CEStationZLevels из Vicho.yml и CEZLevelsSystem.cs,
//! KingdomDream @ bb84097c31a1bab3c6d1712fb9aab865ca1e56c4.
//! Нет пока: интерпретации общих настроек окружения отдельно для каждой палубы.

use astrocore_data::DataNode;
use bevy_ecs::world::World;

use crate::stations::{GameMap, resource_path};

pub(super) struct StationFloors {
    pub(super) station: String,
    pub(super) files: Vec<(i16, String)>,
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

pub(super) fn ordered(below: Vec<String>, above: Vec<String>) -> Result<Vec<(i16, String)>, String> {
    let below_count = i16::try_from(below.len()).map_err(|_| "слишком много нижних этажей")?;
    let above_count = i16::try_from(above.len()).map_err(|_| "слишком много верхних этажей")?;
    Ok((-below_count..0)
        .zip(below)
        .chain((1..=above_count).zip(above))
        .collect())
}

pub(super) fn for_map(map: &GameMap) -> Result<Option<StationFloors>, String> {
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
    let below = paths(node, "mapsBelow")?;
    if below.is_empty() {
        return Err("Vicho: у основного этажа нет нижнего соседа".into());
    }
    let files = ordered(below, paths(node, "mapsAbove")?)?;
    Ok(Some(StationFloors { station: station.clone(), files }))
}

pub(super) fn read(world: &World, path: &str) -> Result<DataNode, String> {
    let text = crate::map_commands::read_map_file(world, path)?;
    astrocore_data::parse_yaml(&text).map_err(|err| format!("{path}: {err}"))
}
