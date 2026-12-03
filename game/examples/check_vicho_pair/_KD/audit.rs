//! Серверная проверка оригинальных Vicho 0 и −1 без клиента.
//! Источник карт: Resources/Maps/_KD/Vicho @ bb84097c31a1bab3c6d1712fb9aab865ca1e56c4.
//! Нет пока: проверки игровых действий, изображения и звука.

use std::path::Path;

use astrocore_data::{DataNode, from_node, parse_yaml};
use astrocore_ecs::GameWorldExt;
use astrocore_game::{Side, content, game_ticker, install_content, stations};
use astrocore_map::{MapGrid, MapLoadOptions, MapLoadReport, MapLoadWorldExt, MapWorldExt};
use astrocore_map::{Transform, TransformWorldExt};
use astrocore_movement::MovementServerPlugin;
use astrocore_net::NetServerPlugin;
use astrocore_physics::PhysicsPlugin;
use astrocore_prototypes::Prototypes;
use bevy_ecs::world::World;

fn read(world: &World, path: &str) -> Result<DataNode, String> {
    use astrocore_resources::Resources;
    let path = stations::resource_path(path);
    let source = world
        .resource::<Resources>()
        .read_to_string(&path)
        .map_err(|e| format!("{path}: {e}"))?;
    parse_yaml(&source).map_err(|e| format!("{path}: {e}"))
}

fn summarize(world: &World, doc: &DataNode, report: &MapLoadReport, z: i16) -> bool {
    let declared = doc
        .get("meta")
        .and_then(|m| m.get("entityCount"))
        .and_then(|v| from_node::<usize>(v).ok());
    let mut anchored = 0;
    let mut mapped = 0;
    let mut wrong = 0;
    for &entity in report.uids.values() {
        if world
            .get::<Transform>(entity)
            .is_some_and(Transform::anchored)
        {
            anchored += 1;
        }
        if let Some(at) = world.map_coordinates(entity) {
            mapped += 1;
            if at.z != z {
                wrong += 1;
            }
        }
    }
    let tiles: usize = report
        .grids
        .iter()
        .filter_map(|&id| world.get::<MapGrid>(id))
        .map(|grid| grid.tile_count() as usize)
        .sum();
    let skipped: usize = report.unknown_prototypes.values().sum();
    println!(
        "z={z}: entities={} declared={declared:?} mapped={mapped} wrong_z={wrong} anchored={anchored} tiles={tiles} grids={} unknown_tiles={} unknown_prototypes={} skipped={skipped} migrated_away={} errors={}",
        report.entities,
        report.grids.len(),
        report.unknown_tiles.len(),
        report.unknown_prototypes.len(),
        report.migrated_away,
        report.errors.len()
    );
    for s in &report.unknown_tiles {
        println!("  unknown tile {s}");
    }
    for (s, n) in &report.unknown_prototypes {
        println!("  unknown prototype {s} × {n}");
    }
    for error in report.errors.iter().take(12) {
        println!("  {error}");
    }
    wrong == 0
        && declared == Some(report.entities)
        && report.grids.len() == 1
        && tiles > 0
        && report.unknown_tiles.is_empty()
        && skipped == 0
        && report.migrated_away == 0
        && report.errors.is_empty()
}

fn new_world() -> World {
    let mut world = World::new();
    world.add_plugin(NetServerPlugin);
    world.add_plugin(PhysicsPlugin::SERVER);
    world.add_plugin(MovementServerPlugin);
    world.add_plugin(astrocore_audio::AudioPlugin);
    world.add_plugin(astrocore_light::LightPlugin);
    install_content(&mut world, Side::Server);
    world
}

pub(super) fn run() -> Result<(), String> {
    let mut args = std::env::args_os().skip(1);
    let root = args
        .next()
        .ok_or("укажите локальный каталог Resources КД")?;
    if !Path::new(&root)
        .join("Prototypes/_KD/Maps/Vicho.yml")
        .is_file()
    {
        return Err("нет исходного прототипа Vicho".into());
    }
    content::register_names();
    let (defaults, baseline) = content::mount_resources()?;
    let mut resources = astrocore_resources::Resources::default();
    resources.mount(root);
    for root in defaults.roots() {
        resources.mount(root);
    }
    let mut world = new_world();
    let content_report = content::load_content(&mut world, &resources, &baseline);
    println!(
        "content: files={} errors={}",
        content_report.files,
        content_report.errors.len()
    );
    for e in content_report.errors.iter().take(12) {
        println!("  {}:{}: {}", e.source, e.line, e.message);
    }
    let game_map = stations::game_map(world.resource::<Prototypes>(), "Vicho")
        .ok_or("нет загруженного прототипа Vicho")?;
    let lower = game_map
        .stations
        .values()
        .flat_map(|s| s.components.iter())
        .find(|c| c.type_name() == Some("CEStationZLevels"))
        .and_then(|c| c.get("mapsBelow"))
        .and_then(DataNode::as_seq)
        .and_then(|xs| xs.last())
        .and_then(DataNode::as_str)
        .ok_or("нет карты нижнего этажа")?;
    let first = read(&world, &game_map.map_path)?;
    let second = read(&world, lower)?;
    let upper_report = world.load_map(&first, false).map_err(|e| e.to_string())?;
    let &(_, map_id) = upper_report.maps.first().ok_or("нет MapId")?;
    let upper_ok = summarize(&world, &first, &upper_report, 0);
    let lower_report = world
        .load_floor(
            &second,
            map_id,
            MapLoadOptions {
                z: -1,
                ..Default::default()
            },
        )
        .map_err(|e| e.to_string())?;
    let lower_ok = summarize(&world, &second, &lower_report, -1);
    let z_isolated = lower_report.maps.is_empty()
        && lower_report.grids.iter().all(|&e| {
            world
                .map_coordinates(e)
                .is_some_and(|c| c.map == map_id && c.z == -1)
        });
    println!("shared MapId, separate z: {z_isolated}");
    drop(world);
    let mut world = new_world();
    content::load_content(&mut world, &resources, &baseline);
    let loaded = game_ticker::load_game_map(&mut world, &game_map, false);
    let one_station = loaded.as_ref().is_some_and(|(id, grids)| {
        let Some((&a, &b)) = grids.first().zip(grids.get(1)) else {
            return false;
        };
        let first_station = world.get::<stations::StationMember>(a).map(|s| s.station);
        let second_station = world.get::<stations::StationMember>(b).map(|s| s.station);
        grids.len() == 2
            && first_station.is_some()
            && first_station == second_station
            && world
                .map_coordinates(a)
                .is_some_and(|c| c.map == *id && c.z == 0)
            && world
                .map_coordinates(b)
                .is_some_and(|c| c.map == *id && c.z == -1)
    });
    println!("production loader gives one station at z=0 and z=-1: {one_station}");
    if !upper_ok || !lower_ok || !z_isolated || !one_station || !content_report.errors.is_empty() {
        return Err("перенос пары не прошёл серверную проверку".into());
    }
    let (map, _) = loaded.ok_or("нет MapId игрового загрузчика")?;
    let map = world.map_entity(map).ok_or("не найдена карта")?;
    world.initialize_map(map);
    world.run_tick();
    println!("server MapInit and first tick: OK");
    Ok(())
}
