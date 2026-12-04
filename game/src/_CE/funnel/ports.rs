//! Направление приёмника и проверка соседей из Content.Server/_CE/Funnel/CEFunnelSystem.cs,
//! KingdomDream @ bb84097c31a1bab3c6d1712fb9aab865ca1e56c4.
//! Нет пока: вертикальных портов; исходная воронка ищет хранилище только на своём этаже.

use astrocore_ecs::Paused;
use astrocore_map::{MapGrid, TileCoord, Transform, TransformWorldExt};
use astrocore_math::{Angle, Direction, IVec2};
use bevy_ecs::{entity::Entity, world::World};

use crate::power::is_powered;
use super::CEFunnelActivator;

pub(super) struct Port {
    grid: Entity,
    tile: TileCoord,
    inlet: TileCoord,
    facing: IVec2,
}

fn inlet(tile: TileCoord, rotation: Angle) -> Option<TileCoord> {
    let offset = (rotation + Direction::North.angle()).direction().int_vec();
    Some(TileCoord::new(tile.x.checked_add(offset.x)?, tile.y.checked_add(offset.y)?, tile.z))
}

pub(super) fn at(world: &World, unit: Entity) -> Option<Port> {
    let grid = world.get::<Transform>(unit)?.grid()?;
    let unit_pose = world.world_transform(unit)?;
    let grid_pose = world.world_transform(grid)?;
    let z = unit_pose.level.checked_sub(grid_pose.level)?;
    let tile = TileCoord::containing(grid_pose.to_local(unit_pose.position), z);
    let rotation = unit_pose.rotation - grid_pose.rotation;
    Some(Port { grid, tile, inlet: inlet(tile, rotation)?, facing: rotation.cardinal_direction().int_vec() })
}

impl Port {
    pub(super) fn destinations(&self, world: &World) -> Vec<Entity> {
        world.get::<MapGrid>(self.grid).map_or_else(Vec::new, |grid| grid.anchored_at(self.inlet).to_vec())
    }

    pub(super) fn has_activator(&self, world: &World) -> bool {
        let (Some(grid), Some(grid_pose)) = (world.get::<MapGrid>(self.grid), world.world_transform(self.grid))
        else { return false; };
        grid.anchored_at(self.tile).iter().any(|&entity| {
            world.get::<CEFunnelActivator>(entity).is_some() && world.get::<Paused>(entity).is_none()
                && is_powered(world, entity)
                && world.world_transform(entity).is_some_and(|pose| {
                    (pose.rotation - grid_pose.rotation).cardinal_direction().int_vec() != -self.facing
                })
        })
    }
}

#[cfg(test)]
mod tests;
