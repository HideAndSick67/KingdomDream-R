//! Определение крыши для серверного солнца.
//! Источники: Content.Server/_CE/ZLevels/Roof/CERoofSystem.cs,
//! Content.Shared/_CE/ZLevels/Roof/CESharedRoofSystem.cs, Content.Shared/Light/Components/IsRoofComponent.cs
//! @ bb84097c31a1bab3c6d1712fb9aab865ca1e56c4.
//! Нет пока: клиентской тени, незафиксированных IsRoof и переноса ручных масок крыш.

use astrocore_data::DataNode;
use astrocore_ecs::RegistryWorldExt;
use astrocore_map::{
    ContainerWorldExt, LevelApertures, Map, MapGrid, MapWorldExt, Tile, TileCoord, TileRef, TransformWorldExt,
};
use astrocore_math::Color;
use astrocore_net::NetRegistryWorldExt;
use bevy_ecs::{component::Component, entity::Entity, world::World};
use serde::{Deserialize, Serialize};

#[derive(Component)]
struct AutomaticRoofs;

#[derive(Component, Clone, Serialize, Deserialize)]
#[serde(default)]
pub(crate) struct IsRoof {
    enabled: bool,
    #[serde(rename = "color")]
    _color: Option<Color>,
}

impl Default for IsRoof {
    fn default() -> Self {
        Self { enabled: true, _color: None }
    }
}

pub(crate) fn attach(world: &mut World, map: Entity, overrides: &[DataNode]) {
    if overrides.iter().any(|node| {
        node.get("type").and_then(DataNode::as_str) == Some("CEZLevelMapRoof")
    }) {
        world.entity_mut(map).insert(AutomaticRoofs);
    }
}

fn blocks_sun(tile: Tile, levels: &LevelApertures) -> bool {
    !tile.is_empty() && !levels.transparent_tiles.contains(&tile.type_id)
}

pub(crate) fn has_local_roof(world: &World, tile: TileRef) -> bool {
    world.get::<MapGrid>(tile.grid).is_some_and(|grid| {
        grid.anchored_at(tile.coord).iter().any(|owner| {
            world.get::<IsRoof>(*owner).is_some_and(|roof| roof.enabled)
        })
    })
}

pub(super) fn under_sunlight(world: &World, entity: Entity) -> bool {
    if world.is_in_container_or_nested(entity) {
        return false;
    }
    let Some(at) = world.map_coordinates(entity) else { return false; };
    let Some(map) = world.map_entity(at.map) else { return false; };
    if !super::day_cycle::is_day(world, map) {
        return false;
    }
    let Some(tile) = world.tile_of(entity) else { return false; };
    if has_local_roof(world, tile) {
        return false;
    }
    if world.get::<AutomaticRoofs>(map).is_none() {
        return true;
    }
    let (Some(levels), Some(map)) = (world.get::<LevelApertures>(map), world.get::<Map>(map))
    else { return true; };
    // Вместо отдельной маски читаем тайлы напрямую: рубка или постройка пола видна сразу.
    !map.grids().iter().any(|&grid| {
        let (Some(tiles), Some(pose)) = (world.get::<MapGrid>(grid), world.world_transform(grid))
        else { return false; };
        let local = pose.to_local(at.position);
        levels.levels.iter().copied().filter(|&z| z > at.z)
            .filter_map(|z| z.checked_sub(pose.level))
            .any(|z| blocks_sun(tiles.tile(TileCoord::containing(local, z)), levels))
    })
}

pub(super) fn install(world: &mut World) {
    world.register_data_component::<IsRoof>();
    world.register_net_serde::<IsRoof>();
}

#[cfg(test)]
#[path = "roof_tests.rs"]
mod tests;
