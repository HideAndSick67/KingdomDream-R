//! Защита исходного пола от снятия инструментом в КД.
//! Источник: `Content.Shared/_KD/Tiles/KDPlayerPlacedTilesComponent.cs`,
//! `Content.Server/_KD/Tiles/KDPlayerPlacedTilesSystem.cs`,
//! `Content.Shared/Tiles/FloorTileSystem.cs` и
//! `Content.Shared/Tools/Systems/SharedToolSystem.Tile.cs` @ bb84097c31a1bab3c6d1712fb9aab865ca1e56c4.
//! Как в исходнике, запоминается клетка, а не отдельный слой плитки.
//! Нет пока: клиентское предсказание, перенос отметок при разделении грида.

use std::collections::BTreeSet;

use astrocore_ecs::RegistryWorldExt;
use astrocore_map::TileCoord;
use bevy_ecs::{component::Component, entity::Entity, world::World};
use serde::{Deserialize, Serialize};

#[derive(Component, Debug, Default, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct PlayerPlacedTiles {
    #[serde(default)]
    player_placed_tiles: BTreeSet<String>,
}

fn key(cell: TileCoord) -> String {
    if cell.z == 0 {
        format!("{},{}", cell.x, cell.y)
    } else {
        format!("{},{},{}", cell.x, cell.y, cell.z)
    }
}

pub(crate) fn protect(world: &mut World, grid: Entity) {
    if world.get::<PlayerPlacedTiles>(grid).is_none() {
        world.entity_mut(grid).insert(PlayerPlacedTiles::default());
    }
}

pub(crate) fn record(world: &mut World, grid: Entity, cell: TileCoord) {
    if let Some(mut tiles) = world.get_mut::<PlayerPlacedTiles>(grid) {
        tiles.player_placed_tiles.insert(key(cell));
    }
}

pub(crate) fn can_remove(world: &World, grid: Entity, cell: TileCoord) -> bool {
    world.get::<PlayerPlacedTiles>(grid).is_none_or(|tiles| {
        tiles.player_placed_tiles.contains(&key(cell))
    })
}

pub(super) fn install(world: &mut World) {
    world.register_data_component_as::<PlayerPlacedTiles>("KDPlayerPlacedTiles");
}

#[cfg(test)]
#[path = "player_placed_tiles_tests.rs"]
mod tests;
