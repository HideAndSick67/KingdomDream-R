//! Сжатая маска осадков на основном визуальном этаже. По
//! Content.Client/Weather/WeatherRenderMaskSystem.cs, KingdomDream
//! @ bb84097c31a1bab3c6d1712fb9aab865ca1e56c4.
//! Нет пока: отдельного прохода для нижней палубы внутри маски проёма.

use std::collections::BTreeSet;

use astrocore_map::{Map, MapGrid, TileCoord, TileRef, TransformWorldExt, WorldTransform};
use bevy::asset::RenderAssetUsages;
use bevy::mesh::PrimitiveTopology;
use bevy::prelude::*;
use bevy_ecs::world::World;

use super::super::cover;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) struct Bounds {
    pub min: IVec2,
    pub max: IVec2,
}

impl Bounds {
    pub fn contains(self, other: Self) -> bool {
        self.min.cmple(other.min).all() && self.max.cmpge(other.max).all()
    }

    pub fn expanded(self) -> Self {
        Self { min: self.min - IVec2::splat(2), max: self.max + IVec2::splat(2) }
    }
}

struct Grid<'a> {
    entity: Entity,
    grid: &'a MapGrid,
    pose: WorldTransform,
    local_level: i16,
}

pub(super) fn mesh(world: &World, map: Entity, level: i16, bounds: Bounds, outdoor: &BTreeSet<u16>) -> Mesh {
    let grids: Vec<_> = world.get::<Map>(map).into_iter().flat_map(|map| map.grids())
        .filter_map(|&entity| {
            let grid = world.get::<MapGrid>(entity)?;
            let pose = world.world_transform(entity)?;
            let local_level = level.checked_sub(pose.level)?;
            Some(Grid { entity, grid, pose, local_level })
        }).collect();
    let exposed = |x, y| {
        let center = Vec2::new(x as f32 + 0.5, y as f32 + 0.5);
        grids.iter().all(|entry| {
            let coord = TileCoord::containing(entry.pose.to_local(center), entry.local_level);
            let tile = entry.grid.tile(coord);
            if entry.grid.chunk(coord.chunk()).is_some() && !outdoor.contains(&tile.type_id) {
                return false;
            }
            !cover::covered(world, map, level, TileRef { grid: entry.entity, coord, tile })
        })
    };
    let mut vertices = Vec::new();
    for y in bounds.min.y..bounds.max.y {
        let mut x = bounds.min.x;
        while x < bounds.max.x {
            if !exposed(x, y) {
                x += 1;
                continue;
            }
            let start = x;
            x += 1;
            while x < bounds.max.x && exposed(x, y) {
                x += 1;
            }
            let a = [start as f32, y as f32, 0.0];
            let b = [x as f32, y as f32, 0.0];
            let c = [x as f32, y as f32 + 1.0, 0.0];
            let d = [start as f32, y as f32 + 1.0, 0.0];
            vertices.extend_from_slice(&[a, b, c, a, c, d]);
        }
    }
    let len = vertices.len();
    Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::default())
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, vertices)
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, vec![[0.0, 0.0, 1.0]; len])
        .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, vec![[0.0, 0.0]; len])
}
