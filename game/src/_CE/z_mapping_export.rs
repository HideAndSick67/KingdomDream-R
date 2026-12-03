//! Сохранение отдельных палуб по CESaveZNetworkCommand.cs,
//! KingdomDream @ bb84097c31a1bab3c6d1712fb9aab865ca1e56c4.
//! Нет пока: импорта сохранённой папки и межфайловых ссылок на сущности.

use std::{fs, io::Write, path::Path};

use astrocore_console::{ConsoleCommand, ConsoleShell, ConsoleWorldExt};
use astrocore_data::to_yaml_string;
use astrocore_map::{Map, MapSaveOptions, MapSaveWorldExt, MapWorldExt, TransformWorldExt};
use astrocore_net::Session;
use bevy_ecs::{entity::Entity, world::World};

use crate::map_commands::{AdminGhost, user_file};

use super::saved_levels;

fn serialise(world: &mut World, root: Entity) -> Result<Vec<(i16, String)>, String> {
    let Some(map) = world.get::<Map>(root) else { return Err("нет карты".into()); };
    if map.initialized || !map.paused {
        return Err("нужна неинициализированная карта маппинга на паузе".into());
    }
    let Some(levels) = saved_levels(world, root) else {
        return Err("карта не открыта как сеть этажей для маппинга".into());
    };
    let floors = world.floor_roots(root);
    if !floors.iter().map(|(z, _)| *z).eq(levels.iter().copied()) {
        return Err("у сети нет однозначного файлового корня на каждом этаже".into());
    }

    // Подготавливаем снапшоты гридов до сериализации их файловых этажей.
    crate::decals::write_for_floor_save(world, root, &floors);
    crate::atmos::write_for_save(world, root);
    floors.into_iter().map(|(z, floor)| {
        let mut saved = world.save_floor(floor, MapSaveOptions::default())
            .map_err(|err| format!("этаж {z}: {err}"))?;
        crate::device_network::write_references(world, &mut saved);
        crate::device_linking::write_references(world, &mut saved);
        crate::network_configurator::write_references(world, &mut saved);
        crate::docking::map_file::write_references(world, &mut saved);
        Ok((z, to_yaml_string(&saved.document)))
    }).collect()
}

fn write_new(folder: &Path, name: &str, files: &[(i16, String)]) -> std::io::Result<()> {
    if let Some(parent) = folder.parent() {
        fs::create_dir_all(parent)?;
    }
    fs::create_dir(folder)?;
    let mut created = Vec::new();
    let result = (|| {
        for (z, yaml) in files {
            let path = folder.join(format!("{name}{z}.yml"));
            let mut file = fs::OpenOptions::new().write(true).create_new(true).open(&path)?;
            created.push(path);
            file.write_all(yaml.as_bytes())?;
            file.sync_all()?;
        }
        Ok(())
    })();
    if result.is_err() {
        for path in created {
            let _ = fs::remove_file(path);
        }
        let _ = fs::remove_dir(folder);
    }
    result
}

pub(super) fn valid_name(name: &str) -> bool {
    !name.is_empty() && name.len() <= 40
        && name.as_bytes().first().is_some_and(u8::is_ascii_alphabetic)
        && name.bytes().all(|byte| byte.is_ascii_alphanumeric() || byte == b'_')
}

fn export(world: &mut World, shell: &mut ConsoleShell, args: &[String]) {
    let [name] = args else { return shell.write_error("znetwork-save <имя>"); };
    if !valid_name(name) {
        return shell.write_error("имя: латиница, цифры и подчёркивания; начало с буквы");
    }
    let Some(root) = shell.player
        .and_then(|session| world.get::<Session>(session)?.attached)
        .filter(|&player| world.get::<AdminGhost>(player).is_some())
        .and_then(|player| world.map_coordinates(player))
        .and_then(|at| world.map_entity(at.map))
    else {
        return shell.write_error("сохранение запускает маппер с карты");
    };
    let relative = format!("ZNetworkSaves/{name}");
    let folder = match user_file(world, &relative) {
        Ok(path) => path,
        Err(err) => return shell.write_error(err),
    };
    if folder.exists() {
        return shell.write_error("сохранение с таким именем уже есть: выберите новое имя");
    }
    let files = match serialise(world, root) {
        Ok(files) => files,
        Err(err) => return shell.write_error(err),
    };
    match write_new(&folder, name, &files) {
        Ok(()) => shell.write_line(format!("В {relative} сохранено этажей: {}", files.len())),
        Err(err) => shell.write_error(format!("не удалось создать {relative}: {err}")),
    }
}

pub(super) fn install(world: &mut World) {
    world.register_command(ConsoleCommand {
        name: "znetwork-save",
        description: "Сохранить этажи текущей карты в отдельные YAML без перезаписи.",
        help: "znetwork-save <имя>",
        execute: export,
        complete: None,
    });
}
