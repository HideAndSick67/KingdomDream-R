//! Одна погодная последовательность для всех этажей карты Astrocore.
//! Источники: Content.Server/Weather/RandomWeatherSystem.cs,
//! Content.Shared/Weather/{SharedWeatherSystem,WeatherComponent}.cs и
//! Content.Shared/_KD/ZLevels/Weather/KDZLevelWeatherSystem.cs, KingdomDream
//! @ bb84097c31a1bab3c6d1712fb9aab865ca1e56c4.
//! Нет пока: визуального слоя внутри нижнего проёма и перекрывающихся осадков.

mod audio;
mod commands;
mod cover;
mod flood;
mod mask_revision;
mod rain;
mod snow;
mod temperature;
#[cfg(feature = "client")]
mod view;
#[cfg(feature = "client")]
pub use view::WeatherViewPlugin;

use astrocore_data::{DataNode, from_node};
use astrocore_ecs::{EntityUnpaused, EventWorldExt, GameTime, GameWorldExt, Paused, Update};
use astrocore_net::NetRegistryWorldExt;
use astrocore_prototypes::Prototypes;
use bevy_ecs::{component::Component, entity::Entity, query::Without, world::World};
use serde::{Deserialize, Serialize};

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

#[derive(Component, Debug, Clone, Deserialize, Serialize)]
pub(crate) struct NetworkWeather {
    pub prototype: String,
    pub starts_at: f64,
    pub ends_at: Option<f64>,
}

impl NetworkWeather {
    pub fn active_at(&self, now: f64) -> bool {
        self.ends_at.is_none_or(|end| now < end)
    }

    pub fn strength(&self, now: f64) -> f32 {
        let left = self.ends_at.map_or(f64::INFINITY, |end| end - now);
        if left < FADE {
            (left / FADE).clamp(0.0, 1.0) as f32
        } else {
            ((now - self.starts_at) / FADE).clamp(0.0, 1.0) as f32
        }
    }
}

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
        let deadline = now + FADE;
        if weather.ends_at.is_none_or(|end| end > deadline) {
            weather.ends_at = Some(deadline);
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
    if let Some(mut active) = world.get_mut::<NetworkWeather>(map)
        && active.prototype == prototype && active.active_at(now)
    {
        active.ends_at = ends_at;
    } else {
        rain::forget(world, map);
        world.entity_mut(map).insert(NetworkWeather { prototype, starts_at: now, ends_at });
    }
}

fn update(world: &mut World) {
    let now = world.resource::<GameTime>().cur_time().as_secs_f64();
    let expired: Vec<_> = world.query_filtered::<(Entity, &NetworkWeather), Without<Paused>>()
        .iter(world).filter_map(|(map, weather)| (!weather.active_at(now)).then_some(map)).collect();
    for map in expired {
        world.entity_mut(map).remove::<NetworkWeather>();
        rain::forget(world, map);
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
                weather.starts_at += seconds;
                weather.ends_at = weather.ends_at.map(|end| end + seconds);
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
