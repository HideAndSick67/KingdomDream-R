//! Замена и восстановление пола по KDFloorDoorSystem.cs и KDStoredTile.cs,
//! KingdomDream @ bb84097c31a1bab3c6d1712fb9aab865ca1e56c4.
//! Нет пока: правила видимости, слышимости и падения через проём.

use astrocore_ecs::MetaData;
use astrocore_map::{
    EntityCoordinates, MapGrid, MapWorldExt, Tile, TileCoord, TileDefinitions, Transform,
    TransformWorldExt,
};
use bevy_ecs::{entity::Entity, world::World};

use super::{
    component::{KdFloorDoor, StoredTile},
    policy::FloorChange,
};

pub(super) fn grid_position(world: &World, entity: Entity) -> Option<EntityCoordinates> {
    let grid = world.get::<Transform>(entity)?.grid()?;
    if world.parent(entity) == Some(grid) {
        return world.coordinates(entity);
    }
    let pose = world.world_transform(entity)?;
    let grid_pose = world.world_transform(grid)?;
    Some(EntityCoordinates::on_level(
        grid,
        grid_pose.to_local(pose.position),
        pose.level.checked_sub(grid_pose.level)?,
    ))
}

pub(super) fn grid_is_live(world: &World, grid: Entity) -> bool {
    world.get::<MapGrid>(grid).is_some()
        && !world.get::<MetaData>(grid).is_some_and(MetaData::terminating)
        && world
            .get::<Transform>(grid)
            .and_then(Transform::map)
            .and_then(|map| world.get::<MetaData>(map))
            .is_none_or(|meta| !meta.terminating())
}

fn tile_area(center: TileCoord, [width, height]: [i32; 2]) -> impl Iterator<Item = TileCoord> {
    (0..width).flat_map(move |x| {
        (0..height).map(move |y| {
            TileCoord::new(
                center.x.saturating_add(x - width / 2),
                center.y.saturating_add(y - height / 2),
                center.z,
            )
        })
    })
}

fn cell_key(cell: TileCoord) -> String {
    format!("{},{}", cell.x, cell.y)
}

fn parse_cell(key: &str, level: i16) -> Option<TileCoord> {
    let (x, y) = key.split_once(',')?;
    Some(TileCoord::new(x.trim().parse().ok()?, y.trim().parse().ok()?, level))
}

pub(super) fn apply(
    world: &mut World,
    entity: Entity,
    position: EntityCoordinates,
    change: FloorChange,
) {
    if change == FloorChange::None || !grid_is_live(world, position.parent) {
        return;
    }
    let Some(definitions) = world.get_resource::<TileDefinitions>() else {
        return;
    };
    let (Some(grid), Some(component)) = (
        world.get::<MapGrid>(position.parent),
        world.get::<KdFloorDoor>(entity),
    ) else {
        return;
    };
    let center = TileCoord::containing(position.position, position.z);
    let mut stored = component.stored_tiles.clone();
    let mut edits = Vec::new();
    match change {
        FloorChange::None => return,
        FloorChange::CoverWithWalkableTile => {
            let Some(hidden) = definitions
                .tile(&component.hidden_tile_prototype)
                .filter(|tile| !tile.is_empty())
            else {
                return;
            };
            for cell in tile_area(center, component.tile_size) {
                let tile = grid.tile(cell);
                if tile.type_id == hidden.type_id {
                    continue;
                }
                let key = cell_key(cell);
                if !tile.is_empty() && !stored.contains_key(&key)
                    && let Some(entry) = StoredTile::from_tile(tile, definitions)
                {
                    stored.insert(key.clone(), entry);
                }
                if stored.contains_key(&key) {
                    edits.push((cell, hidden));
                }
            }
        }
        FloorChange::OpenHole | FloorChange::Remove { .. } => {
            let retain = change == FloorChange::OpenHole;
            let remember = retain || change == (FloorChange::Remove { remember: true });
            if !retain {
                stored.clear();
            }
            for cell in tile_area(center, component.tile_size) {
                let tile = grid.tile(cell);
                if tile.is_empty() {
                    continue;
                }
                if remember {
                    let key = cell_key(cell);
                    if let std::collections::btree_map::Entry::Vacant(entry) = stored.entry(key) {
                        let Some(tile) = StoredTile::from_tile(tile, definitions) else {
                            continue;
                        };
                        entry.insert(tile);
                    }
                }
                edits.push((cell, Tile::EMPTY));
            }
        }
        FloorChange::Restore => {
            edits.extend(stored.iter().filter_map(|(key, original)| {
                Some((parse_cell(key, center.z)?, original.resolve(definitions)?))
            }));
            stored.clear();
        }
    }
    let has_stored = !stored.is_empty();
    if let Some(mut component) = world.get_mut::<KdFloorDoor>(entity) {
        component.stored_tiles = stored;
    }
    let was_anchored = world.get::<Transform>(entity).is_some_and(Transform::anchored);
    world.set_tiles(position.parent, edits);
    if change == FloorChange::OpenHole && world.parent(entity) != Some(position.parent) {
        if world.set_coordinates(entity, position, None).is_ok() && was_anchored {
            world.anchor(entity);
        }
    } else if change == FloorChange::CoverWithWalkableTile
        && has_stored
        && !was_anchored
        && world.parent(entity) == Some(position.parent)
    {
        world.anchor(entity);
    }
}
