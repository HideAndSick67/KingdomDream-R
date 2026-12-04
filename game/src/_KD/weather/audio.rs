//! Локальный звук осадков по Content.Client/Weather/WeatherSystem.cs,
//! KingdomDream @ bb84097c31a1bab3c6d1712fb9aab865ca1e56c4.
//! Поиск ближайшей открытой клетки на физическом этаже; кадр обзора этаж не меняет.
//! Нет пока: низкочастотного фильтра OpenAL; используется его режим без EFX.

use std::collections::{BTreeMap, BTreeSet, VecDeque};

use astrocore_audio::{AudioWorldExt, SoundSource, SoundSpecifier, SoundStream};
use astrocore_data::from_node;
use astrocore_ecs::GameTime;
use astrocore_map::{MapCoordinates, MapGrid, MapWorldExt, TileCoord, TileRef, TransformWorldExt};
use astrocore_math::Vec2;
use astrocore_net::{ClientNet, ClientStatus};
use astrocore_physics::{CollisionGroups, Ray, RayWorldExt};
use astrocore_prototypes::Prototypes;
use bevy_ecs::{entity::Entity, resource::Resource, world::World};

use crate::content::groups;
use crate::game_ticker::ClientLobby;

use super::{NetworkWeather, cover};

const RADIUS: i32 = 3;
const NO_OPENING: f32 = 3.0;
const REFRESH: f64 = 0.25;

#[derive(Resource, Default)]
struct Playing {
    map: Option<Entity>,
    streams: BTreeMap<String, Option<SoundStream>>,
    tile: Option<(Entity, TileCoord)>,
    refresh_at: f64,
    occlusion: f32,
    outdoor: Option<BTreeSet<u16>>,
}

fn nearest_opening(
    world: &World,
    map: Entity,
    at: MapCoordinates,
    start: TileRef,
    outdoor: &BTreeSet<u16>,
) -> Option<Vec2> {
    let grid = world.get::<MapGrid>(start.grid)?;
    let pose = world.world_transform(start.grid)?;
    let mut pending = VecDeque::from([start.coord]);
    let mut seen = BTreeSet::from([start.coord]);
    while let Some(coord) = pending.pop_front() {
        let tile = TileRef { grid: start.grid, coord, tile: grid.tile(coord) };
        if outdoor.contains(&tile.tile.type_id) && !cover::covered(world, map, at.z, tile) {
            return Some(pose.to_world(coord.center()));
        }
        for (dx, dy) in [(-1, 0), (0, -1), (0, 1), (1, 0)] {
            let (Some(x), Some(y)) = (coord.x.checked_add(dx), coord.y.checked_add(dy)) else {
                continue;
            };
            let a = x.saturating_sub(start.coord.x);
            let b = y.saturating_sub(start.coord.y);
            let next = TileCoord::new(x, y, coord.z);
            if a.abs() <= RADIUS && b.abs() <= RADIUS && a * a + b * b <= RADIUS * RADIUS
                && seen.insert(next)
            {
                pending.push_back(next);
            }
        }
    }
    None
}

fn occlusion(world: &World, from: MapCoordinates, to: Vec2, listener: Entity) -> f32 {
    let delta = to - from.position;
    let length = delta.length();
    if length <= 0.1 {
        return 0.0;
    }
    let ray = Ray {
        origin: from, direction: delta, max_distance: length, mask: CollisionGroups(groups::OPAQUE),
    };
    let hits = world.intersect_ray(ray, &|entity| entity == listener, false);
    if hits.is_empty() {
        return 0.0;
    }
    let reverse = Ray {
        origin: MapCoordinates::on_level(from.map, to, from.z), direction: -delta, ..ray
    };
    let exits = world.intersect_ray(reverse, &|entity| entity == listener, false);
    hits.iter().map(|hit| {
        exits.iter().find(|exit| exit.entity == hit.entity && exit.fixture == hit.fixture)
            .map_or((length - hit.distance).clamp(0.0, 1.0), |exit| {
                (length - exit.distance - hit.distance).max(0.0)
            })
    }).sum()
}

fn active(world: &World) -> Option<(Entity, Entity, MapCoordinates, NetworkWeather)> {
    if world.get_resource::<ClientLobby>().is_some_and(|lobby| lobby.in_lobby) {
        return None;
    }
    let net = world.get_resource::<ClientNet>()?;
    if !matches!(net.status, ClientStatus::Connected) {
        return None;
    }
    let listener = net.attached?;
    let at = world.map_coordinates(listener)?;
    let map = world.map_entity(at.map)?;
    let state = world.get::<NetworkWeather>(map)?.clone();
    Some((listener, map, at, state))
}

fn stop(world: &mut World, playing: &mut Playing) {
    for stream in std::mem::take(&mut playing.streams).into_values().flatten() {
        world.stop_stream(stream);
    }
    playing.map = None;
    playing.tile = None;
    playing.refresh_at = 0.0;
}

fn start_stream(world: &mut World, prototype: &str) -> Option<SoundStream> {
    let sound = world.get_resource::<Prototypes>()?
        .resolved_node("weather", prototype)?.get("sound")
        .and_then(|node| from_node::<SoundSpecifier>(node).ok())?;
    let params = astrocore_audio::AudioParams { looped: true, ..sound.params() };
    world.play_local_stream(&sound.with_params(params), SoundSource::Global)
}

pub(super) fn update(world: &mut World) {
    let now = world.resource::<GameTime>().cur_time().as_secs_f64();
    let state = active(world).filter(|(_, _, _, weather)| weather.active(now).next().is_some());
    let Some((listener, map, at, weather)) = state else {
        if let Some(mut playing) = world.remove_resource::<Playing>() {
            stop(world, &mut playing);
            world.insert_resource(playing);
        }
        return;
    };

    let mut playing = world.remove_resource::<Playing>().unwrap_or_default();
    if playing.map != Some(map) {
        stop(world, &mut playing);
        playing.map = Some(map);
    }
    let keep: BTreeSet<_> = weather.active(now).map(|phase| phase.prototype.as_str()).collect();
    playing.streams.retain(|prototype, stream| {
        if keep.contains(prototype.as_str()) {
            return true;
        }
        if let Some(stream) = *stream {
            world.stop_stream(stream);
        }
        false
    });
    for phase in weather.active(now) {
        playing.streams.entry(phase.prototype.clone())
            .or_insert_with(|| start_stream(world, &phase.prototype));
    }
    if playing.streams.values().any(Option::is_some) {
        let start = world.tile_of(listener);
        let key = start.map(|tile| (tile.grid, tile.coord));
        if now >= playing.refresh_at || key != playing.tile {
            playing.outdoor.get_or_insert_with(|| cover::outdoor_tile_kinds(world, &[], &[]));
            playing.occlusion = if let Some(start) = start {
                playing.outdoor.as_ref()
                    .and_then(|tiles| nearest_opening(world, map, at, start, tiles))
                    .map_or(NO_OPENING, |opening| occlusion(world, at, opening, listener))
            } else {
                0.0
            };
            playing.refresh_at = now + REFRESH;
            playing.tile = key;
        }
        // Robust BaseAudioSource.Occlusion, применяемый без поддержки EFX.
        let audible = (-0.3 * playing.occlusion).exp();
        for phase in weather.active(now) {
            if let Some(stream) = playing.streams.get(&phase.prototype).copied().flatten() {
                world.set_local_loop_gain(stream, audible * phase.strength(now));
            }
        }
    }
    world.insert_resource(playing);
}
