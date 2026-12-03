//! Загрузка отдельных YAML по CELoadZNetworkCommand.cs,
//! KingdomDream @ bb84097c31a1bab3c6d1712fb9aab865ca1e56c4.
//! Нет пока: отдельных настроек окружения этажей и межфайловых ссылок на сущности.

use std::{collections::{BTreeMap, BTreeSet}, fs, path::Path};

use astrocore_console::{ConsoleCommand, ConsoleShell, ConsoleWorldExt};
use astrocore_data::{DataNode, parse_yaml};
use astrocore_ecs::LifecycleWorldExt;
use astrocore_map::{MapId, MapLoadOptions, MapLoadReport, MapLoadWorldExt, MapWorldExt};
use astrocore_math::Vec2;
use astrocore_net::Session;
use bevy_ecs::{entity::Entity, world::World};

use crate::{ce::z_levels::network, kd::levels::require_complete, map_commands::{AdminGhost, aghost_toggle, user_file}};

use super::{MappingDecks, export::valid_name, move_to};

fn documents(folder: &Path, name: &str) -> Result<BTreeMap<i16, DataNode>, String> {
    let entries = fs::read_dir(folder).map_err(|err| format!("{}: {err}", folder.display()))?;
    let mut floors = BTreeMap::new();
    for entry in entries {
        let entry = entry.map_err(|err| err.to_string())?;
        let file_name = entry.file_name();
        let Some(filename) = file_name.to_str() else { continue; };
        let Some(depth) = filename.strip_prefix(name).and_then(|rest| rest.strip_suffix(".yml"))
        else { continue; };
        let z = depth.parse::<i16>().map_err(|_| format!("неверный этаж в {filename}"))?;
        if filename != format!("{name}{z}.yml") {
            return Err(format!("неоднозначное имя файла этажа {filename}"));
        }
        if !entry.file_type().map_err(|err| err.to_string())?.is_file() {
            return Err(format!("{filename}: нужен обычный файл, не ссылка"));
        }
        let yaml = fs::read_to_string(entry.path()).map_err(|err| format!("{filename}: {err}"))?;
        let document = parse_yaml(&yaml).map_err(|err| format!("{filename}: {err}"))?;
        if document.get("maps").and_then(DataNode::as_seq).is_none_or(|maps| maps.len() != 1) {
            return Err(format!("{filename}: один корень карты на файл"));
        }
        floors.insert(z, document);
    }
    if !floors.contains_key(&0) {
        return Err(format!("нет базового этажа {name}0.yml"));
    }
    Ok(floors)
}

fn track(report: &MapLoadReport, created: &mut Vec<Entity>) {
    created.extend(report.maps.iter().map(|(root, _)| *root));
    created.extend(report.uids.values().copied());
}

fn import(world: &mut World, mut floors: BTreeMap<i16, DataNode>) -> Result<MapId, String> {
    let levels: BTreeSet<_> = floors.keys().copied().collect();
    let base = floors.remove(&0).ok_or("нет базового этажа")?;
    let mut created = Vec::new();
    let result = (|| {
        let first = world.load_map_with(&base, MapLoadOptions {
            initialize: false, map_id: None, z: 0,
        }).map_err(|err| format!("этаж 0: {err}"))?;
        track(&first, &mut created);
        require_complete(&first).map_err(|err| format!("этаж 0: {err}"))?;
        let [(root, id)] = first.maps.as_slice() else {
            return Err("первый файл должен создать ровно одну карту".into());
        };
        for (z, floor) in floors {
            let report = world.load_floor(&floor, *id, MapLoadOptions {
                initialize: false, map_id: None, z,
            }).map_err(|err| format!("этаж {z}: {err}"))?;
            track(&report, &mut created);
            require_complete(&report).map_err(|err| format!("этаж {z}: {err}"))?;
        }
        let actual = astrocore_map::MapSaveWorldExt::floor_roots(world, *root);
        if !actual.iter().map(|(z, _)| *z).eq(levels.iter().copied()) {
            return Err("файловые корни загруженных этажей не совпали с набором".into());
        }
        network::bind_mapping(world, *root, levels.clone());
        world.set_map_paused(*root, true);
        world.entity_mut(*root).insert(MappingDecks(levels));
        Ok(*id)
    })();
    if result.is_err() {
        // В списке только сущности, созданные этим импортом, включая декали вне карты.
        for entity in created {
            if world.get_entity(entity).is_ok() {
                world.delete_entity(entity);
            }
        }
    }
    result
}

fn execute(world: &mut World, shell: &mut ConsoleShell, args: &[String]) {
    let (Some(session), [name]) = (shell.player, args) else {
        return shell.write_error("znetwork-load <имя>, команда игрока");
    };
    if !valid_name(name) {
        return shell.write_error("имя: латиница, цифры и подчёркивания; начало с буквы");
    }
    let path = match user_file(world, &format!("ZNetworkSaves/{name}")) {
        Ok(path) => path,
        Err(err) => return shell.write_error(err),
    };
    let floors = match documents(&path, name) {
        Ok(documents) => documents,
        Err(err) => return shell.write_error(err),
    };
    let count = floors.len();
    let map = match import(world, floors) {
        Ok(map) => map,
        Err(err) => return shell.write_error(err),
    };
    shell.write_line(format!("Открыто этажей: {count}; карта {} (на паузе)", map.0));
    let observer = world.get::<Session>(session).and_then(|s| s.attached)
        .filter(|&player| world.get::<AdminGhost>(player).is_some());
    let player = match observer.map_or_else(|| aghost_toggle(world, session), Ok) {
        Ok(player) => player,
        Err(err) => return shell.write_error(err),
    };
    if let Err(err) = move_to(world, player, map, Vec2::ZERO, 0) {
        shell.write_error(err);
    }
}

pub(super) fn install(world: &mut World) {
    world.register_command(ConsoleCommand {
        name: "znetwork-load",
        description: "Открыть сохранённый набор этажей для маппинга.",
        help: "znetwork-load <имя>",
        execute,
        complete: None,
    });
}
