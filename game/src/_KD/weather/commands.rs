//! Управление расписанием погоды с правом FUN, одна команда на все этажи Astrocore-карты.
//! Источник: Content.Server/Weather/{RandomWeatherCommand,RandomWeatherSystem}.cs,
//! KingdomDream @ bb84097c31a1bab3c6d1712fb9aab865ca1e56c4.
//! Нет пока: управления осадками отдельного этажа.

mod manual;

use astrocore_console::{ConsoleCommand, ConsoleShell, ConsoleWorldExt};
use astrocore_ecs::{GameTime, Paused};
use astrocore_map::{MapId, Maps, MapWorldExt};
use bevy_ecs::world::World;

use super::{NetworkWeather, Schedule, config, fade_out, next_interval, start_random};

const NAME: &str = "random-weather";
const HELP: &str = "random-weather <номер карты> <on|off|stop|now|status>";

pub(super) fn install(world: &mut World) {
    manual::install(world);
    world.register_command(ConsoleCommand {
        name: NAME,
        description: "Управляет случайной погодой на всех этажах карты.",
        help: HELP,
        execute,
        complete: Some(complete),
    });
}

fn complete(world: &World, _: &ConsoleShell, args: &[String]) -> Vec<String> {
    match args.len() {
        1 => {
            let mut maps: Vec<_> = world.get_resource::<Maps>()
                .into_iter().flat_map(Maps::iter)
                .filter(|&(_, map)| world.get::<Schedule>(map).is_some())
                .map(|(id, _)| id.0).collect();
            maps.sort_unstable();
            maps.into_iter().map(|id| id.to_string()).collect()
        }
        2 => ["on", "off", "stop", "now", "status"].into_iter().map(str::to_owned).collect(),
        _ => Vec::new(),
    }
}

fn execute(world: &mut World, shell: &mut ConsoleShell, args: &[String]) {
    let [id, action] = args else {
        shell.write_error(HELP);
        return;
    };
    let Ok(id) = id.parse::<u32>() else {
        shell.write_error("Ожидается номер карты.");
        return;
    };
    let Some((map, schedule)) = world.map_entity(MapId(id))
        .and_then(|map| world.get::<Schedule>(map).map(|schedule| (map, schedule.clone())))
    else {
        shell.write_error("Карта не найдена или для неё не задана случайная погода.");
        return;
    };
    let now = world.resource::<GameTime>().cur_time().as_secs_f64();
    let paused = world.get::<Paused>(map).is_some();
    let action = action.to_ascii_lowercase();
    if action == "status" {
        let active = world.get::<NetworkWeather>(map).into_iter()
            .flat_map(|weather| weather.active(now))
            .map(|phase| phase.prototype.as_str()).collect::<Vec<_>>().join(", ");
        let active = if active.is_empty() { "нет" } else { active.as_str() };
        let next = if !schedule.enabled {
            "отключено".to_owned()
        } else if paused {
            "карта на паузе".to_owned()
        } else if let Some(t) = schedule.next {
            format!("через {:.0} с", (t - now).max(0.0))
        } else {
            "ещё не назначено".to_owned()
        };
        shell.write_line(format!(
            "Карта {id}: настройки {}, осадки {active}, следующая смена {next}.",
            schedule.prototype,
        ));
        return;
    }
    if paused {
        shell.write_error("Сначала снимите карту с паузы.");
        return;
    }
    match action.as_str() {
        "on" | "enable" => {
            let mut timer = world.get_mut::<Schedule>(map).expect("расписание карты существует");
            timer.enabled = true;
            timer.next = Some(now);
            shell.write_line("Случайная погода включена.");
        }
        "off" | "disable" => {
            let mut timer = world.get_mut::<Schedule>(map).expect("расписание карты существует");
            timer.enabled = false;
            timer.next = None;
            fade_out(world, map, now);
            shell.write_line("Случайная погода выключена; осадки затухают.");
        }
        "stop" => {
            let next = if schedule.enabled {
                let config = config(world, &schedule.prototype);
                Some(now + next_interval(world, config.as_ref()))
            } else {
                None
            };
            world.get_mut::<Schedule>(map).expect("расписание карты существует").next = next;
            fade_out(world, map, now);
            shell.write_line("Текущие осадки затухают; состояние расписания не изменилось.");
        }
        "now" => {
            if start_random(world, map, &schedule.prototype, now, true) {
                shell.write_line("Случайная погода выбрана и запускается.");
            } else {
                shell.write_error("Нет доступных вариантов случайной погоды.");
            }
        }
        _ => shell.write_error(HELP),
    }
}
