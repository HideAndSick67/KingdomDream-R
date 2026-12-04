//! Серверная проверка покрытия осадков на плитке.
//! Источник: SharedWeatherSystem.CanWeatherAffect и CEWeatherSystem.TryGetSurfaceTile,
//! KingdomDream @ bb84097c31a1bab3c6d1712fb9aab865ca1e56c4.
//! Нет пока: ручной маски Roof на гриде.

use std::collections::BTreeSet;

use astrocore_ecs::RegistryWorldExt;
use astrocore_map::{LevelApertures, Map, MapGrid, MapWorldExt, TileCoord, TileDefinitions, TileRef, TransformWorldExt};
use astrocore_net::NetRegistryWorldExt;
use astrocore_prototypes::Prototypes;
use bevy_ecs::{component::Component, entity::Entity, query::With, world::World};
use serde::{Deserialize, Serialize};

#[derive(Component, Default, Deserialize, Serialize)]
pub(super) struct BlockWeather {}

#[derive(Component, Default, Deserialize, Serialize)]
struct WaterBody {}

pub(super) fn install(world: &mut World) {
    world.register_data_component::<BlockWeather>();
    world.register_net_serde::<BlockWeather>();
    world.register_data_component::<WaterBody>();
}

pub(super) fn outdoor_tile_kinds(
    world: &World,
    whitelist: &[String],
    blacklist: &[String],
) -> BTreeSet<u16> {
    let Some((tiles, proto)) = world.get_resource::<TileDefinitions>()
        .zip(world.get_resource::<Prototypes>())
    else {
        return BTreeSet::new();
    };
    tiles.iter().filter(|definition| {
        let allowed = if whitelist.is_empty() {
            !blacklist.contains(&definition.id)
        } else {
            whitelist.contains(&definition.id)
        };
        definition.type_id != 0 && allowed && proto.resolved_node("tile", &definition.id)
            .and_then(|node| node.get("weather"))
            .and_then(astrocore_data::DataNode::as_str)
            .is_some_and(|value| value.eq_ignore_ascii_case("true"))
    }).map(|definition| definition.type_id).collect()
}

pub(super) fn water_cells(world: &mut World) -> BTreeSet<(Entity, TileCoord)> {
    let bodies: Vec<_> = world.query_filtered::<Entity, With<WaterBody>>().iter(world).collect();
    bodies.into_iter().filter_map(|entity| world.tile_of(entity).map(|tile| (tile.grid, tile.coord))).collect()
}

pub(super) fn locally_covered(world: &World, grid: &MapGrid, tile: TileRef) -> bool {
    crate::ce::roof::has_local_roof(world, tile)
        || grid.anchored_at(tile.coord).iter().any(|&e| world.get::<BlockWeather>(e).is_some())
}

pub(super) fn covered(world: &World, map: Entity, level: i16, tile: TileRef) -> bool {
    let Some(grid) = world.get::<MapGrid>(tile.grid) else { return true; };
    if locally_covered(world, grid, tile) {
        return true;
    }

    let Some(above) = level.checked_add(1) else { return false; };
    if !world.get::<LevelApertures>(map).is_some_and(|levels| levels.levels.contains(&above)) {
        return false;
    }
    let (Some(map_data), Some(pose)) = (world.get::<Map>(map), world.world_transform(tile.grid))
    else {
        return true;
    };
    let position = pose.to_world(tile.coord.center());
    map_data.grids().iter().any(|&candidate| {
        let (Some(upper), Some(upper_pose)) =
            (world.get::<MapGrid>(candidate), world.world_transform(candidate))
        else {
            return false;
        };
        let Some(z) = above.checked_sub(upper_pose.level) else { return false; };
        !upper.tile(TileCoord::containing(upper_pose.to_local(position), z)).is_empty()
    })
}
