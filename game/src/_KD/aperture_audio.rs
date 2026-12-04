//! Звук через проёмы: KDZLevelsAudioSystem.cs и CESharedZLevelsSystem.View.cs,
//! KingdomDream @ bb84097c31a1bab3c6d1712fb9aab865ca1e56c4.
//! Позиционные звуки используют исходный файл, параметры и лимит дальности.

use astrocore_audio::SoundProjections;
use astrocore_console::{CVarDef, CVarFlags, ConfigWorldExt};
use astrocore_ecs::EventWorldExt;
use astrocore_map::{ApertureView, MapCoordinates, MapWorldExt};
use astrocore_math::Vec2;
use bevy_ecs::{entity::Entity, world::World};

use crate::Side;

const RADIUS: f32 = 1.5;
const FLAGS: CVarFlags = CVarFlags::SERVER.union(CVarFlags::REPLICATED);
const ENABLED: CVarDef<bool> =
    CVarDef::new("kd.zlevels.cross_z_audio", true, FLAGS, "Звук между этажами КД.");
const MAX_DEPTH: CVarDef<i32> =
    CVarDef::new("kd.zlevels.max_render_depth", 4, FLAGS, "Глубина обзора и звука КД.");

pub(super) fn install(world: &mut World, side: Side) {
    world.register_cvar(&ENABLED);
    world.register_cvar(&MAX_DEPTH);
    if side.is_server() {
        world.subscribe_broadcast::<SoundProjections>(project);
    }
}

fn project(world: &mut World, sound: &mut SoundProjections) {
    let origin = sound.origin;
    sound.routes.extend(routes(world, origin));
}

pub(super) fn routes(world: &World, origin: MapCoordinates) -> Vec<MapCoordinates> {
    let mut routes = Vec::new();
    if !world.cvar(&ENABLED) || !origin.position.is_finite() {
        return routes;
    }
    let Some(map) = world.map_entity(origin.map) else {
        return routes;
    };
    let depth = world.cvar(&MAX_DEPTH).clamp(0, 3);
    for step in [-1, 1] {
        let mut level = origin.z;
        let mut from = origin.position;
        for _ in 0..depth {
            let Some(target) = level.checked_add(step) else {
                break;
            };
            let Some(opening) = nearest(world, map, level.max(target), from) else {
                break;
            };
            routes.push(MapCoordinates::on_level(origin.map, opening, target));
            level = target;
            from = opening;
        }
    }
    routes
}

pub(super) fn nearest(world: &World, map: Entity, upper: i16, from: Vec2) -> Option<Vec2> {
    let aperture = ApertureView::new(world, map, upper)?;
    let min = (from - Vec2::splat(RADIUS)).floor().as_ivec2();
    let max = (from + Vec2::splat(RADIUS)).floor().as_ivec2();
    let mut best = None;
    let mut limit = RADIUS * RADIUS;
    for x in min.x..=max.x {
        for y in min.y..=max.y {
            let middle = Vec2::new(x as f32 + 0.5, y as f32 + 0.5);
            let distance = from.distance_squared(middle);
            if distance <= limit && aperture.contains_tile(world, middle) {
                best = Some(middle);
                limit = distance;
            }
        }
    }
    best
}
