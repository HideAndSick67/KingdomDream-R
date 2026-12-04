//! Ручной выбор осадков для всей карты Astrocore, независимо от числа этажей.
//! Источник: WeatherTwo из Content.Server/Weather/WeatherSystem.cs,
//! KingdomDream @ bb84097c31a1bab3c6d1712fb9aab865ca1e56c4.
//! Нет пока: отдельного адреса бывшей сетевой сущности Z и визуального перекрытия двух погод.

use astrocore_console::{ConsoleCommand, ConsoleShell, ConsoleWorldExt};
use astrocore_ecs::{GameTime, Paused};
use astrocore_map::{MapId, MapWorldExt, Maps};
use astrocore_prototypes::Prototypes;
use bevy_ecs::world::World;

use super::super::{fade_out, set_weather};

const HELP: &str = "weather <номер карты> <прототип|null> [секунд]";

pub(super) fn install(world: &mut World) {
    world.register_command(ConsoleCommand {
        name: "weather",
        description: "Задаёт погоду на всех этажах карты с указанным номером.",
        help: HELP,
        execute,
        complete: Some(complete),
    });
}

fn complete(world: &World, _: &ConsoleShell, args: &[String]) -> Vec<String> {
    match args.len() {
        1 => {
            let mut ids: Vec<_> = world.get_resource::<Maps>().into_iter()
                .flat_map(Maps::iter).map(|(id, _)| id.0).collect();
            ids.sort_unstable();
            ids.into_iter().map(|id| id.to_string()).collect()
        }
        2 => {
            let mut options = vec!["null".to_owned()];
            if let Some(prototypes) = world.get_resource::<Prototypes>() {
                options.extend(prototypes.ids("weather")
                    .filter(|id| !prototypes.is_abstract("weather", id))
                    .map(str::to_owned));
            }
            options.sort_unstable();
            options
        }
        _ => Vec::new(),
    }
}

fn execute(world: &mut World, shell: &mut ConsoleShell, args: &[String]) {
    if !(2..=3).contains(&args.len()) {
        shell.write_error(HELP);
        return;
    }
    let Ok(id) = args[0].parse::<u32>() else {
        shell.write_error("Ожидается номер карты.");
        return;
    };
    let Some(map) = world.map_entity(MapId(id)) else {
        shell.write_error(format!("Карта {id} не найдена."));
        return;
    };
    if world.get::<Paused>(map).is_some() {
        shell.write_error("Сначала снимите карту с паузы.");
        return;
    }
    let now = world.resource::<GameTime>().cur_time().as_secs_f64();
    let ends_at = if let Some(value) = args.get(2) {
        let Ok(seconds) = value.parse::<u32>() else {
            shell.write_error("Длительность должна быть целым числом секунд.");
            return;
        };
        Some(now + f64::from(seconds))
    } else {
        None
    };
    let prototype = &args[1];
    if prototype == "null" {
        fade_out(world, map, now);
        shell.write_line(format!("Осадки на карте {id} затухают."));
        return;
    }
    if !world.get_resource::<Prototypes>().is_some_and(|prototypes| {
        prototypes.resolved_node("weather", prototype).is_some()
            && !prototypes.is_abstract("weather", prototype)
    }) {
        shell.write_error(format!("Неизвестный прототип погоды: {prototype}."));
        return;
    }
    set_weather(world, map, prototype.clone(), now, ends_at);
    shell.write_line(format!("Карта {id}: {prototype}."));
}
