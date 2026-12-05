//! Фоновый свет этажей по конфигурации станции.
//! Источник: Content.Shared/_CE/DayCycle/CEDayCycleSystem.cs и
//! Content.Shared/Light/EntitySystems/SharedLightCycleSystem.cs
//! @ bb84097c31a1bab3c6d1712fb9aab865ca1e56c4.
//! Нет пока: тени крыш, события начала дня и ночи, температура и погода.

use astrocore_data::{DataNode, from_node};
use astrocore_ecs::{GameRng, GameTime, GameWorldExt, Update};
use astrocore_light::MapAmbientColors;
use astrocore_map::Map;
use astrocore_math::Color;
use bevy_ecs::{component::Component, entity::Entity, world::World};

use crate::Side;

mod curve;
use curve::Cycle;

#[derive(Component)]
struct RunningCycle {
    settings: Cycle,
    base: Color,
    elapsed: f64,
}

pub(crate) fn attach(
    world: &mut World,
    map: Entity,
    floors: impl Iterator<Item = i16>,
    overrides: &[DataNode],
) {
    let find = |kind: &str| overrides.iter().find(|node| {
        node.get("type").and_then(DataNode::as_str) == Some(kind)
    });
    let Some(raw) = find("LightCycle") else { return; };
    let mut settings = match from_node::<Cycle>(raw) {
        Ok(settings) if settings.duration.is_finite() && settings.duration > 0.0 => settings,
        _ => {
            eprintln!("LightCycle: некорректные параметры цикла света");
            return;
        }
    };
    let Some(base) = find("MapLight")
        .and_then(|node| node.get("ambientLightColor"))
        .and_then(DataNode::as_str)
        .and_then(Color::parse)
        .or(settings.original_color)
    else { return; };
    if settings.initial_offset && let Some(mut rng) = world.get_resource_mut::<GameRng>() {
        settings.offset = rng.range_f32(0.0, settings.duration);
    }
    let first = settings.color_at(base, 0.0);
    world.entity_mut(map).insert((
        RunningCycle { settings, base, elapsed: 0.0 },
        MapAmbientColors { floors: floors.map(|z| (z, first)).collect() },
    ));
}

/// Порог IsDayNow в исходном CEDayCycleSystem; крыши проверяются отдельно.
pub(super) fn is_day(world: &World, map: Entity) -> bool {
    world.get::<RunningCycle>(map).is_some_and(|cycle| cycle.settings.intensity(cycle.elapsed) >= 0.4)
}

pub(crate) fn is_night_with_cycle(world: &World, map: Entity) -> bool {
    world.get::<RunningCycle>(map).is_some() && !is_day(world, map)
}

fn tick(world: &mut World) {
    let Some(dt) = world.get_resource::<GameTime>().map(GameTime::frame_time)
        .filter(|dt| dt.is_finite() && *dt > 0.0) else { return; };
    let mut query = world.query::<(&Map, &mut RunningCycle, &mut MapAmbientColors)>();
    for (map, mut cycle, mut colors) in query.iter_mut(world) {
        if map.paused || !map.initialized {
            continue;
        }
        cycle.elapsed += f64::from(dt);
        let color = cycle.settings.color_at(cycle.base, cycle.elapsed);
        // Не отмечаем сетевой компонент изменённым между ступенями цвета.
        if colors.floors.values().any(|previous| *previous != color) {
            for previous in colors.floors.values_mut() {
                *previous = color;
            }
        }
    }
}

pub(crate) fn install(world: &mut World, side: Side) {
    if side.is_server() {
        world.add_game_systems(Update, tick);
    }
}
