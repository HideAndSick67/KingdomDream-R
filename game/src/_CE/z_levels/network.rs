//! TryMapOffset и TryMove из CESharedZLevelsSystem.cs и .Movement.cs,
//! KingdomDream @ bb84097c31a1bab3c6d1712fb9aab865ca1e56c4.
//! Отдельным картам оригинала соответствуют загруженные z общего MapId.
//! Нет пока: переход между соседними независимыми сетями; трактовка проёмов находится в билде.

use std::collections::BTreeSet;

use astrocore_ecs::EventWorldExt;
use astrocore_map::{MapCoordinates, MapWorldExt, TransformWorldExt};
use bevy_ecs::{component::Component, entity::Entity, world::World};

#[derive(Component)]
struct LevelNetwork(BTreeSet<i16>);

/// После загрузки источников состоит только из действительно добавленных этажей.
pub(crate) fn bind_station(world: &mut World, base: Entity, extra: &[Entity]) {
    let Some(base_position) = world.map_coordinates(base) else {
        return;
    };
    let Some(map) = world.map_entity(base_position.map) else {
        return;
    };
    let mut levels = BTreeSet::from([base_position.z]);
    for &grid in extra {
        if let Some(position) = world.map_coordinates(grid)
            && position.map == base_position.map
        {
            levels.insert(position.z);
        }
    }
    bind_mapping(world, map, levels);
}

/// Тот же набор связей для карты, открытой без запуска станции.
pub(crate) fn bind_mapping(world: &mut World, map: Entity, levels: BTreeSet<i16>) {
    let apertures = super::view_rules::apertures(world, levels.clone());
    world.entity_mut(map).insert((LevelNetwork(levels), apertures));
    crate::node_container::mark_dirty(world);
}

pub(super) fn contains(world: &World, position: MapCoordinates) -> bool {
    world
        .map_entity(position.map)
        .and_then(|map| world.get::<LevelNetwork>(map))
        .is_some_and(|network| network.0.contains(&position.z))
}

pub(crate) fn offset(
    world: &World,
    from: MapCoordinates,
    delta: i16,
) -> Option<MapCoordinates> {
    let to = MapCoordinates::on_level(from.map, from.position, from.z.checked_add(delta)?);
    (contains(world, from) && contains(world, to)).then_some(to)
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct BeforeLevelMove {
    pub delta: i16,
    pub destination: MapCoordinates,
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct LevelMoved {
    pub delta: i16,
    pub destination: MapCoordinates,
}

pub(super) fn move_by(world: &mut World, entity: Entity, delta: i16) -> bool {
    let Some(from) = world.map_coordinates(entity) else {
        return false;
    };
    let Some(destination) = offset(world, from, delta) else {
        return false;
    };
    let Some(coordinates) = world.snap_to_grid_or_map(destination) else {
        return false;
    };
    let rotation = world
        .world_transform(entity)
        .zip(world.world_transform(coordinates.parent))
        .map(|(entity, parent)| entity.rotation - parent.rotation);

    world.raise(entity, &mut BeforeLevelMove { delta, destination });
    if world.set_coordinates(entity, coordinates, rotation).is_err() {
        return false;
    }
    world.raise(entity, &mut LevelMoved { delta, destination });
    true
}
