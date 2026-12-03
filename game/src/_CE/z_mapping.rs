//! Маппинг Vicho: CEGameMapMappingZNetworkCommand.cs и CEZLevelMappingSystem.cs,
//! KingdomDream @ bb84097c31a1bab3c6d1712fb9aab865ca1e56c4.
//! Все палубы загружаются на один MapId. Нет пока: декалей в нескольких локальных слоях одного грида, вставки или удаления отдельных этажей.

use std::collections::BTreeSet;

#[path = "z_mapping_add.rs"]
mod add;
#[path = "z_mapping_export.rs"]
mod export;
#[path = "z_mapping_import.rs"]
mod import;

use astrocore_console::{ConsoleCommand, ConsoleShell, ConsoleWorldExt};
use astrocore_map::{
    EntityCoordinates, Map, MapCoordinates, MapGrid, MapId, MapSaveWorldExt, MapWorldExt, TransformWorldExt,
};
use astrocore_math::Vec2;
use astrocore_net::{NetRegistryWorldExt, Session};
use astrocore_prototypes::Prototypes;
use bevy_ecs::{component::Component, entity::Entity, world::World};
use serde::{Deserialize, Serialize};

use crate::{game_ticker, map_commands::{AdminGhost, aghost_toggle}, stations};

#[derive(Component, Clone, Deserialize, Serialize)]
struct MappingDecks(BTreeSet<i16>);

fn levels(world: &World, root: Entity) -> BTreeSet<i16> {
    let mut levels = BTreeSet::from([0]);
    let Some(map) = world.get::<Map>(root) else {
        return levels;
    };
    for &grid in map.grids() {
        let (Some(data), Some(pose)) = (world.get::<MapGrid>(grid), world.world_transform(grid))
        else {
            continue;
        };
        levels.extend(data.chunks().filter_map(|(chunk, data)| {
            if data.filled() == 0 { None } else { pose.level.checked_add(chunk.z) }
        }));
    }
    levels
}

/// На обычной карте размещение остаётся на базовом этаже.
pub(crate) fn working_level(world: &World, session: Entity, map: MapId) -> Option<i16> {
    let root = world.map_entity(map)?;
    let Some(decks) = world.get::<MappingDecks>(root) else {
        return Some(0);
    };
    let player = world.get::<Session>(session)?.attached?;
    world.get::<AdminGhost>(player)?;
    let at = world.map_coordinates(player)?;
    (at.map == map && decks.0.contains(&at.z)).then_some(at.z)
}

pub(crate) fn is_network_mapping(world: &World, map: MapId) -> bool {
    world.map_entity(map).is_some_and(|root| world.get::<MappingDecks>(root).is_some())
}

fn move_to(world: &mut World, player: Entity, map: MapId, xy: Vec2, z: i16) -> Result<(), String> {
    let root = world.map_entity(map).ok_or("карты нет")?;
    let coordinates = world.find_grid_at(MapCoordinates::on_level(map, xy, z))
        .and_then(|grid| {
            let pose = world.world_transform(grid)?;
            let local_z = z.checked_sub(pose.level)?;
            Some(EntityCoordinates::on_level(grid, pose.to_local(xy), local_z))
        })
        .unwrap_or_else(|| EntityCoordinates::on_level(root, xy, z));
    world.set_coordinates(player, coordinates, None).map_err(|err| err.to_string())
}

fn load(world: &mut World, shell: &mut ConsoleShell, args: &[String]) {
    let (Some(session), [id]) = (shell.player, args) else {
        shell.write_error("znetwork-gamemap-mapping <прототип>, команда игрока");
        return;
    };
    if id != "Vicho" {
        shell.write_error("сейчас многоэтажный импорт настроен только для Vicho");
        return;
    }
    let Some(prototype) = world.get_resource::<Prototypes>()
        .and_then(|data| stations::game_map(data, id))
    else {
        shell.write_error("прототип карты не найден; проверьте подключение ресурсов КД");
        return;
    };
    let Some((map, _)) = game_ticker::load_game_map(world, &prototype, false) else {
        shell.write_error("карта не загружена; подробности записаны в журнале сервера");
        return;
    };
    let Some(root) = world.map_entity(map) else {
        return;
    };
    let decks = levels(world, root);
    world.set_map_paused(root, true);
    world.entity_mut(root).insert(MappingDecks(decks));
    let attached = world.get::<Session>(session).and_then(|state| state.attached);
    let player = match attached.filter(|&body| world.get::<AdminGhost>(body).is_some()) {
        Some(observer) => observer,
        None => match aghost_toggle(world, session) {
            Ok(observer) => observer,
            Err(error) => return shell.write_error(error),
        },
    };
    if let Err(error) = move_to(world, player, map, Vec2::ZERO, 0) {
        shell.write_error(error);
        return;
    }
    shell.write_line(format!("Маппинг {id}: карта {}, этаж обзора 0", map.0));
}

fn layer(world: &mut World, shell: &mut ConsoleShell, args: &[String]) {
    let player = shell.player
        .and_then(|session| world.get::<Session>(session))
        .and_then(|session| session.attached)
        .filter(|&player| world.get::<AdminGhost>(player).is_some());
    let Some((player, here)) = player.and_then(|player| Some((player, world.map_coordinates(player)?)))
    else {
        return shell.write_error("нужен маппер в режиме админ-призрака");
    };
    let Some(root) = world.map_entity(here.map) else {
        return shell.write_error("карты нет");
    };
    let Some(decks) = world.get::<MappingDecks>(root) else {
        return shell.write_error("карта не открыта через znetwork-gamemap-mapping");
    };
    if args.is_empty() {
        let list = decks.0.iter().map(i16::to_string).collect::<Vec<_>>().join(", ");
        shell.write_line(format!("Этаж обзора: {}; доступны: {list}", here.z));
        return;
    }
    let [arg] = args else {
        return shell.write_error("znetwork-level [этаж]");
    };
    let Ok(z) = arg.parse::<i16>() else {
        return shell.write_error("ожидается целый номер этажа, в том числе отрицательный");
    };
    if !decks.0.contains(&z) {
        return shell.write_error(format!("этаж {z} не загружен"));
    }
    if let Err(error) = move_to(world, player, here.map, here.position, z) {
        return shell.write_error(error);
    }
    shell.write_line(format!("Этаж обзора: {z}"));
}

/// Не позволяет записать новые объекты другого этажа под общий Map root.
pub(crate) fn floor_anchor(world: &World, map: MapId, level: i16) -> Option<Entity> {
    let map = world.map_entity(map)?;
    let mut at_level = world.floor_roots(map).into_iter().filter(|(z, _)| *z == level);
    let (_, root) = at_level.next()?;
    at_level.next().is_none().then_some(root)
}

pub(crate) fn saved_levels(world: &World, root: Entity) -> Option<&BTreeSet<i16>> {
    Some(&world.get::<MappingDecks>(root)?.0)
}

pub(crate) fn register(world: &mut World) {
    world.register_net_serde::<MappingDecks>();
}

pub(crate) fn install(world: &mut World) {
    export::install(world);
    import::install(world);
    add::install(world);
    world.register_command(ConsoleCommand {
        name: "znetwork-gamemap-mapping",
        description: "Открыть многоэтажную игровую карту для маппинга.",
        help: "znetwork-gamemap-mapping Vicho",
        execute: load,
        complete: None,
    });
    world.register_command(ConsoleCommand {
        name: "znetwork-level",
        description: "Показать или переключить рабочий этаж.",
        help: "znetwork-level [этаж]",
        execute: layer,
        complete: None,
    });
}
