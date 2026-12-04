//! Автоподкладка пола под стены и двери при маппинге.
//! Источник: `Content.Server/_CE/AutoTilePlacement/{CEAutoTilePlacementComponent,CEAutoTilePlacementSystem}.cs`
//! KingdomDream @ bb84097c31a1bab3c6d1712fb9aab865ca1e56c4.
//! Пол ставится до первого спавна, а не через пересоздание сущности.
//! Нет пока: выбор грида в пустой клетке на этаже с несколькими гридами.

use astrocore_ecs::RegistryWorldExt;
use astrocore_map::{
    EntityCoordinates, Map, MapCoordinates, MapGrid, MapWorldExt, Tile, TileCoord,
    TileDefinitions, TransformWorldExt,
};
use astrocore_prototypes::Prototypes;
use bevy_ecs::{component::Component, world::World};
use serde::{Deserialize, Serialize};

use super::z_mapping;

const NAME: &str = "CEAutoTilePlacement";
const DEFAULT_TILE: &str = "CEStone";

#[derive(Component, Debug, Clone, Serialize, Deserialize)]
struct AutoTilePlacement {
    #[serde(default = "default_tile")]
    tile: String,
}

fn default_tile() -> String {
    DEFAULT_TILE.to_owned()
}

pub(crate) fn install(world: &mut World) {
    world.register_data_component_as::<AutoTilePlacement>(NAME);
}

/// Только авторизованный запрос маппера. Обычная загрузка карт пол не меняет.
pub(crate) fn prepare(
    world: &mut World,
    prototype: &str,
    at: MapCoordinates,
) -> Option<(EntityCoordinates, TileCoord)> {
    if !z_mapping::is_network_mapping(world, at.map) || world.find_grid_at(at).is_some() {
        return None;
    }

    let component = world.get_resource::<Prototypes>()?.entity(prototype)?.component(NAME)?;
    let id = component.node.get("tile").and_then(|n| n.as_str()).unwrap_or(DEFAULT_TILE);
    let def = crate::floor_tile::tile_def(world, id)?;
    let type_id = world.get_resource::<TileDefinitions>()?.by_id(id)?.type_id;
    if type_id == 0 {
        return None;
    }
    let root = world.map_entity(at.map)?;
    let mut candidates = world.get::<Map>(root)?.grids().iter().copied().filter_map(|grid| {
        let pose = world.world_transform(grid)?;
        (pose.level == at.z).then_some((grid, pose))
    });
    let (grid, pose) = candidates.next()?;
    if candidates.next().is_some() {
        return None;
    }
    let local = pose.to_local(at.position);
    let cell = TileCoord::containing(local, 0);
    if !world.get::<MapGrid>(grid)?.tile(cell).is_empty() {
        return None;
    }
    let variant = crate::floor_tile::pick_variant(world, &def);
    world.set_tile(grid, cell, Tile { type_id, variant, ..Tile::default() });
    Some((EntityCoordinates::new(grid, local), cell))
}
