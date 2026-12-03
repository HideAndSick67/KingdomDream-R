//! Добавление соседней карты из Content.Server/_CE/ZLevels/Mapping/Commands/
//! CEAddMapAboveZNetworkCommand.cs и CEAddMapBelowZNetworkCommand.cs,
//! KingdomDream @ bb84097c31a1bab3c6d1712fb9aab865ca1e56c4.
//! Слой добавляется к текущей карте маппера; нет пока удаления и вставки между этажами.

use std::collections::BTreeSet;

use astrocore_console::{ConsoleCommand, ConsoleShell, ConsoleWorldExt};
use astrocore_data::parse_yaml;
use astrocore_ecs::LifecycleWorldExt;
use astrocore_map::{
    Map, MapCoordinates, MapGrid, MapLoadOptions, MapLoadWorldExt, MapSaveWorldExt, MapWorldExt,
    TransformWorldExt,
};
use astrocore_net::Session;
use bevy_ecs::{entity::Entity, world::World};

use crate::{
    ce::z_levels::network,
    kd::levels::require_complete,
    map_commands::{AdminGhost, read_map_file},
    stations::{self, StationMember},
};

use super::MappingDecks;

fn next_level(levels: &BTreeSet<i16>, above: bool) -> Option<i16> {
    if above {
        levels.last()?.checked_add(1)
    } else {
        levels.first()?.checked_sub(1)
    }
}

fn add_floor(world: &mut World, here: MapCoordinates, path: &str, above: bool) -> Result<i16, String> {
    if !path.ends_with(".yml") && !path.ends_with(".yaml") {
        return Err("нужен YAML-файл карты".into());
    }
    let root = world.map_entity(here.map).ok_or("карты нет")?;
    let map = world.get::<Map>(root).ok_or("карты нет")?;
    if map.initialized || !map.paused {
        return Err("нужна неинициализированная карта маппинга на паузе".into());
    }
    let mut levels = world
        .get::<MappingDecks>(root)
        .ok_or("карта не открыта как сеть этажей для маппинга")?
        .0
        .clone();
    if !levels.contains(&here.z) {
        return Err("маппер должен находиться на одном из этажей сети".into());
    }
    let z = next_level(&levels, above).ok_or("достигнут предел номера этажей")?;
    let roots = world.floor_roots(root);
    if !roots.iter().map(|(z, _)| *z).eq(levels.iter().copied()) {
        return Err("у сети нет однозначного файлового корня на каждом этаже".into());
    }
    let mut stations = map.grids().iter().filter_map(|&grid| {
        world.get::<StationMember>(grid).map(|member| member.station)
    });
    let station = stations.next();
    if stations.any(|other| Some(other) != station) {
        return Err("в сети несколько станций, этаж не добавлен".into());
    }

    let yaml = read_map_file(world, path)?;
    let document = parse_yaml(&yaml).map_err(|err| format!("{path}: {err}"))?;
    let report = world
        .load_floor(
            &document,
            here.map,
            MapLoadOptions { initialize: false, map_id: None, z },
        )
        .map_err(|err| format!("этаж {z}: {err}"))?;
    levels.insert(z);
    let imported = require_complete(&report).and_then(|()| {
        if report.grids.is_empty()
            || !report.grids.iter().all(|&grid| {
                world.map_coordinates(grid).is_some_and(|at| at.map == here.map && at.z == z)
                    && world.get::<MapGrid>(grid).is_some_and(|data| {
                        data.chunks().all(|(chunk, data)| chunk.z == 0 || data.filled() == 0)
                    })
            })
        {
            return Err("файл должен содержать гриды ровно одного этажа".into());
        }
        if !world.floor_roots(root).iter().map(|(z, _)| *z).eq(levels.iter().copied()) {
            return Err("новый файл не создал отдельный корень этажа".into());
        }
        Ok(())
    });
    if let Err(error) = imported {
        let created: BTreeSet<Entity> = report.uids.values().copied()
            .chain(report.maps.iter().map(|&(entity, _)| entity))
            .collect();
        for entity in created {
            if world.get_entity(entity).is_ok() {
                world.delete_entity(entity);
            }
        }
        return Err(format!("этаж {z}: {error}"));
    }
    if let Some(station) = station {
        for grid in report.grids {
            stations::add_grid_to_station(world, station, grid, None);
        }
    }
    network::bind_mapping(world, root, levels.clone());
    world.entity_mut(root).insert(MappingDecks(levels));
    Ok(z)
}

fn execute(world: &mut World, shell: &mut ConsoleShell, args: &[String], above: bool) {
    let [path] = args else {
        return shell.write_error("znetwork-add-above / znetwork-add-below <путь к YAML>");
    };
    let Some(here) = shell.player
        .and_then(|session| world.get::<Session>(session)?.attached)
        .filter(|&player| world.get::<AdminGhost>(player).is_some())
        .and_then(|player| world.map_coordinates(player))
    else {
        return shell.write_error("команду запускает маппер в режиме админ-призрака");
    };
    match add_floor(world, here, path, above) {
        Ok(z) => shell.write_line(format!("Добавлен этаж {z}. Переключение: znetwork-level {z}")),
        Err(error) => shell.write_error(error),
    }
}

pub(super) fn install(world: &mut World) {
    world.register_command(ConsoleCommand {
        name: "znetwork-add-above",
        description: "Добавить YAML как этаж над текущей сетью маппинга.",
        help: "znetwork-add-above <путь>",
        execute: |world, shell, args| execute(world, shell, args, true),
        complete: None,
    });
    world.register_command(ConsoleCommand {
        name: "znetwork-add-below",
        description: "Добавить YAML как этаж под текущей сетью маппинга.",
        help: "znetwork-add-below <путь>",
        execute: |world, shell, args| execute(world, shell, args, false),
        complete: None,
    });
}

#[cfg(test)]
#[path = "z_mapping_add_tests.rs"]
mod tests;
