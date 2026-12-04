//! Одна погодная последовательность для всех этажей карты Astrocore.
//! Источники: Content.Server/Weather/RandomWeatherSystem.cs,
//! Content.Shared/Weather/{SharedWeatherSystem,WeatherComponent}.cs и
//! Content.Shared/_KD/ZLevels/Weather/KDZLevelWeatherSystem.cs, KingdomDream
//! @ bb84097c31a1bab3c6d1712fb9aab865ca1e56c4.
//! Нет пока: каскада глубже одного видимого проёма.

mod audio;
mod commands;
mod cover;
mod flood;
mod mask_revision;
mod rain;
mod snow;
mod temperature;
mod timeline;
#[cfg(feature = "client")]
mod view;
#[cfg(feature = "client")]
pub use view::WeatherViewPlugin;

use astrocore_data::{DataNode, from_node};
use astrocore_ecs::{EntityUnpaused, EventWorldExt, GameTime, GameWorldExt, Paused, Update};
use astrocore_net::NetRegistryWorldExt;
use astrocore_prototypes::Prototypes;
use bevy_ecs::{component::Component, entity::Entity, query::Without, world::World};
use serde::Deserialize;

use crate::Side;
use crate::random::random;

const FADE: f64 = 15.0;
const FALLBACK_INTERVAL: f64 = 180.0;

#[derive(Component, Debug, Clone)]
struct Schedule {
    prototype: String,
    next: Option<f64>,
    enabled: bool,
}

pub(crate) use timeline::NetworkWeather;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct RandomWeather {
    min_interval_seconds: Option<f64>,
    max_interval_seconds: Option<f64>,
    #[serde(default)]
    weather: Vec<Entry>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Entry {
    weather: String,
    chance: f32,
    min_duration_seconds: Option<f64>,
    max_duration_seconds: Option<f64>,
}

pub(super) fn attach(world: &mut World, map: Entity, options: &[DataNode]) {
    let Some((prototype, enabled)) = options.iter()
        .find(|node| node.get("type").and_then(DataNode::as_str) == Some("RandomWeather"))
        .and_then(|node| {
            let id = node.get("prototype").and_then(DataNode::as_str)?;
            let enabled = node.get("enabled").and_then(DataNode::as_str) != Some("false");
            Some((id, enabled))
        })
    else {
        return;
    };
    world.entity_mut(map).insert(Schedule {
        prototype: prototype.to_owned(),
        next: None,
        enabled,
    });
}

fn positive(value: Option<f64>, default: f64) -> f64 {
    value.filter(|v| v.is_finite() && *v > 0.0).unwrap_or(default)
}

fn sample(world: &mut World, a: f64, b: f64) -> f64 {
    if a == b {
        return a;
    }
    let (min, max) = (a.min(b), a.max(b));
    min + (max - min) * random(world).next_f64()
}

fn next_interval(world: &mut World, config: Option<&RandomWeather>) -> f64 {
    config.map_or(FALLBACK_INTERVAL, |c| sample(
        world,
        positive(c.min_interval_seconds, FALLBACK_INTERVAL),
        positive(c.max_interval_seconds, FALLBACK_INTERVAL),
    ))
}

fn select(world: &mut World, config: &RandomWeather) -> Option<(String, f64)> {
    let weights: Vec<_> = config.weather.iter().map(|entry| {
        let known = world.get_resource::<Prototypes>().is_some_and(|p| {
            p.resolved_node("weather", &entry.weather).is_some()
        });
        if known && entry.chance.is_finite() { entry.chance.max(0.0) } else { 0.0 }
    }).collect();
    let index = random(world).pick_weighted(&weights)?;
    let entry = &config.weather[index];
    let min = positive(entry.min_duration_seconds, FADE * 2.0);
    let max = positive(entry.max_duration_seconds, min);
    let duration = sample(world, min.max(FADE * 2.0), max.max(FADE * 2.0));
    Some((entry.weather.clone(), duration))
}

fn config(world: &World, id: &str) -> Option<RandomWeather> {
    let node = world.get_resource::<Prototypes>()?.resolved_node("randomWeather", id)?;
    from_node(node).ok()
}

/// Не обрывает клиентские эффекты: сокращает срок только до конца обычного затухания.
fn fade_out(world: &mut World, map: Entity, now: f64) {
    if let Some(mut weather) = world.get_mut::<NetworkWeather>(map) {
        for phase in &mut weather.phases {
            phase.shorten(now);
        }
    }
}

fn start_random(world: &mut World, map: Entity, id: &str, now: f64, roll: bool) -> bool {
    let config = config(world, id);
    let chosen = if roll {
        config.as_ref().and_then(|c| select(world, c))
    } else {
        None
    };
    let mut next = now + next_interval(world, config.as_ref());
    let started = chosen.is_some();
    if let Some((prototype, duration)) = chosen {
        set_weather(world, map, prototype, now, Some(now + duration));
        next += duration;
    }
    if let Some(mut timer) = world.get_mut::<Schedule>(map) {
        timer.next = Some(next);
    }
    started
}

fn set_weather(world: &mut World, map: Entity, prototype: String, now: f64, ends_at: Option<f64>) {
    let existed = world.get::<NetworkWeather>(map)
        .is_some_and(|weather| weather.active(now).any(|phase| phase.prototype == prototype));
    if !existed {
        rain::forget(world, map, &prototype);
    }
    if world.get::<NetworkWeather>(map).is_none() {
        world.entity_mut(map).insert(NetworkWeather::default());
    }
    if let Some(mut weather) = world.get_mut::<NetworkWeather>(map) {
        weather.change(prototype, now, ends_at);
    }
}

fn update(world: &mut World) {
    let now = world.resource::<GameTime>().cur_time().as_secs_f64();
    let expired: Vec<_> = world.query_filtered::<(Entity, &NetworkWeather), Without<Paused>>()
        .iter(world).filter_map(|(map, weather)| {
            let names: Vec<_> = weather.phases.iter().filter(|phase| !phase.active_at(now))
                .map(|phase| phase.prototype.clone()).collect();
            (!names.is_empty()).then_some((map, names))
        }).collect();
    for (map, names) in expired {
        let empty = if let Some(mut weather) = world.get_mut::<NetworkWeather>(map) {
            weather.phases.retain(|phase| phase.active_at(now));
            weather.phases.is_empty()
        } else {
            false
        };
        for name in &names {
            rain::forget(world, map, name);
        }
        if empty {
            world.entity_mut(map).remove::<NetworkWeather>();
        }
    }
    let due: Vec<_> = world.query_filtered::<(Entity, &Schedule), Without<Paused>>()
        .iter(world)
        .filter(|(_, timer)| timer.enabled && timer.next.is_none_or(|at| at <= now))
        .map(|(map, timer)| (map, timer.prototype.clone(), timer.next.is_none()))
        .collect();
    for (map, prototype, first) in due {
        start_random(world, map, &prototype, now, !first);
    }
    rain::update(world, now);
    temperature::update(world);
}

pub(super) fn install(world: &mut World, side: Side) {
    world.register_net_serde::<NetworkWeather>();
    cover::install(world);
    if side.is_server() {
        commands::install(world);
        world.subscribe::<Schedule, EntityUnpaused>(|world, map, event| {
            let seconds = event.paused_for.as_secs_f64();
            if let Some(mut timer) = world.get_mut::<Schedule>(map) {
                timer.next = timer.next.map(|time| time + seconds);
            }
        });
        world.subscribe::<NetworkWeather, EntityUnpaused>(|world, map, event| {
            if let Some(mut weather) = world.get_mut::<NetworkWeather>(map) {
                let seconds = event.paused_for.as_secs_f64();
                for phase in &mut weather.phases {
                    phase.starts_at += seconds;
                    phase.ends_at = phase.ends_at.map(|end| end + seconds);
                }
            }
        });
        world.add_game_systems(Update, update);
    } else {
        mask_revision::install(world);
        world.add_game_systems(Update, audio::update);
    }
}

pub(crate) fn rain_evaporation_factor(
    world: &World,
    puddle: Entity,
    volume: crate::fixed_point::FixedPoint2,
) -> crate::fixed_point::FixedPoint2 {
    flood::evaporation_factor(world, puddle, volume)
}

#[cfg(test)]
mod tests;
