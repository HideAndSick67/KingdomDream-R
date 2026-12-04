//! Ограничение маски видимыми гридами и однократное разрешение соседнего этажа.
//! Источник: Content.Client/Weather/WeatherRenderMaskSystem.cs и SharedWeatherSystem.CanWeatherAffect,
//! KingdomDream @ bb84097c31a1bab3c6d1712fb9aab865ca1e56c4.
//! Нет пока: инвалидации маски по событиям и точных многоугольников для повёрнутых клеток.

use std::collections::BTreeSet;

use astrocore_map::{ChunkPos, LevelApertures, Map, MapGrid, TileCoord, TileRef, TransformWorldExt, WorldTransform};
use astrocore_math::Vec2;
use bevy_ecs::{entity::Entity, world::World};

use super::Bounds;
use super::super::super::cover;

struct Grid<'a> {
    entity: Entity,
    grid: &'a MapGrid,
    pose: WorldTransform,
    level: i16,
}

impl Grid<'_> {
    fn coord_at(&self, point: Vec2) -> TileCoord {
        TileCoord::containing(self.pose.to_local(point), self.level)
    }
}

/// Консервативная рамка в локальных чанках, с учётом всех четырёх углов при повороте.
fn chunk_window(pose: WorldTransform, bounds: Bounds, z: i16, margin: f32) -> (ChunkPos, ChunkPos) {
    let min = bounds.min.as_vec2() - Vec2::splat(margin);
    let max = bounds.max.as_vec2() + Vec2::splat(margin);
    let a = pose.to_local(min);
    let b = pose.to_local(Vec2::new(min.x, max.y));
    let c = pose.to_local(max);
    let d = pose.to_local(Vec2::new(max.x, min.y));
    let local_min = a.min(b).min(c).min(d);
    let local_max = a.max(b).max(c).max(d);
    (TileCoord::containing(local_min, z).chunk(), TileCoord::containing(local_max, z).chunk())
}

fn intersects(grid: &MapGrid, pose: WorldTransform, bounds: Bounds, z: i16, margin: f32) -> bool {
    let (min, max) = chunk_window(pose, bounds, z, margin);
    grid.chunks().any(|(at, _)| {
        at.z == z && min.x <= at.x && at.x <= max.x && min.y <= at.y && at.y <= max.y
    })
}

pub(super) struct Coverage<'a> {
    world: &'a World,
    visible: Vec<Grid<'a>>,
    upper: Vec<Grid<'a>>,
}

impl<'a> Coverage<'a> {
    pub(super) fn new(world: &'a World, map: Entity, level: i16, bounds: Bounds) -> Self {
        let mut visible = Vec::new();
        let mut upper = Vec::new();
        let above = level.checked_add(1).filter(|above| {
            world.get::<LevelApertures>(map).is_some_and(|links| links.levels.contains(above))
        });
        for &entity in world.get::<Map>(map).into_iter().flat_map(|map| map.grids()) {
            let (Some(grid), Some(pose)) = (world.get::<MapGrid>(entity), world.world_transform(entity))
            else { continue; };
            if let Some(z) = level.checked_sub(pose.level)
                && intersects(grid, pose, bounds, z, 0.0)
            {
                visible.push(Grid { entity, grid, pose, level: z });
            }
            if let Some(z) = above.and_then(|above| above.checked_sub(pose.level))
                && intersects(grid, pose, bounds, z, 1.0)
            {
                // Центр выбранной нижней клетки может немного смещаться при повороте грида.
                upper.push(Grid { entity, grid, pose, level: z });
            }
        }
        Self { world, visible, upper }
    }

    fn has_floor_above(&self, point: Vec2) -> bool {
        self.upper.iter().any(|grid| !grid.grid.tile(grid.coord_at(point)).is_empty())
    }

    pub(super) fn exposed(&self, point: Vec2, outdoor: &BTreeSet<u16>) -> bool {
        let mut on_grid = false;
        for ground in &self.visible {
            let coord = ground.coord_at(point);
            if ground.grid.chunk(coord.chunk()).is_none() {
                continue;
            }
            on_grid = true;
            let tile = ground.grid.tile(coord);
            if !outdoor.contains(&tile.type_id)
                || cover::locally_covered(self.world, ground.grid, TileRef { grid: ground.entity, coord, tile })
                || self.has_floor_above(ground.pose.to_world(coord.center()))
            {
                return false;
            }
        }
        on_grid || !self.has_floor_above(point)
    }
}

#[cfg(test)]
mod tests;
