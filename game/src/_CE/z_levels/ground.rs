//! Профиль лестницы и проверка опоры из CESharedZLevelsSystem.Movement.cs,
//! KingdomDream @ bb84097c31a1bab3c6d1712fb9aab865ca1e56c4.
//! Нет пока: кеширования опоры по событиям и показа соседнего этажа.

use astrocore_map::{Map, MapCoordinates, MapGrid, MapWorldExt, TileCoord, TransformWorldExt};
use astrocore_math::{Direction, Vec2};
use bevy_ecs::world::World;

use super::{components::CeZLevelHighGround, network};

#[derive(Clone, Copy)]
pub(super) struct Ground {
    pub height: f32,
    pub sticky: bool,
}

fn curve_position(direction: Direction, corner: bool, local: Vec2) -> f32 {
    let Vec2 { x, y } = local;
    match (direction, corner) {
        (Direction::East, true) => (x + 1.0 - y) / 2.0,
        (Direction::West, true) => (1.0 - x + y) / 2.0,
        (Direction::North, true) => (x + y) / 2.0,
        (Direction::South, true) => (2.0 - x - y) / 2.0,
        (Direction::East, false) => x,
        (Direction::West, false) => 1.0 - x,
        (Direction::North, false) => y,
        (Direction::South, false) => 1.0 - y,
        _ => 0.5,
    }
}

fn sample(curve: &[f32], progress: f32) -> Option<f32> {
    let last = curve.len().checked_sub(1)?;
    let position = progress.clamp(0.0, 1.0) * last as f32;
    let left = (position.floor() as usize).min(last);
    let right = (left + 1).min(last);
    Some(curve[left] + (curve[right] - curve[left]) * (position - left as f32))
}

fn high_ground(world: &World, position: MapCoordinates, from_above: bool, velocity: f32) -> Option<Ground> {
    let map = world.get::<Map>(world.map_entity(position.map)?)?;
    for &entity in map.grids() {
        let (Some(grid), Some(pose)) = (
            world.get::<MapGrid>(entity),
            world.world_transform(entity),
        ) else {
            continue;
        };
        let local = pose.to_local(position.position);
        let Some(level) = position.z.checked_sub(pose.level) else {
            continue;
        };
        let cell = TileCoord::containing(local, level);
        for &support in grid.anchored_at(cell) {
            let Some(profile) = world.get::<CeZLevelHighGround>(support) else {
                continue;
            };
            if profile.support_only_from_above && !from_above {
                continue;
            }
            let Some(transform) = world.world_transform(support) else {
                continue;
            };
            let progress = curve_position(
                transform.rotation.cardinal_direction(),
                profile.corner,
                position.position - position.position.floor(),
            );
            let Some(height) = sample(&profile.height_curve, progress) else {
                continue;
            };
            return Some(Ground {
                height,
                sticky: profile.stick && velocity > -2.0 && velocity < 0.0,
            });
        }
    }
    None
}

pub(super) fn below(world: &World, origin: MapCoordinates, velocity: f32) -> Option<Ground> {
    for (relative, position) in [(0.0, Some(origin)), (-1.0, network::offset(world, origin, -1))] {
        let Some(position) = position else {
            continue;
        };
        if let Some(mut ground) = high_ground(world, position, relative < 0.0, velocity) {
            ground.height += relative;
            return Some(ground);
        }
        if world.tile_at(position).is_some() {
            return Some(Ground { height: relative, sticky: false });
        }
    }
    None
}

#[cfg(test)]
#[path = "ground_tests.rs"]
mod tests;
