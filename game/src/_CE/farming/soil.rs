//! Первое определение питания от грунта, общее для роста и осмотра.
//! Источник: Content.Server/_CE/Farming/CEFarmingSystem.Resourse.cs и
//! Content.Shared/_CE/Farming/Components/CEPlantComponent.cs
//! @ bb84097c31a1bab3c6d1712fb9aab865ca1e56c4.

use astrocore_map::{MapGrid, MapWorldExt, TileDefinitions, Transform};
use bevy_ecs::{component::Component, entity::Entity, world::World};

use super::growth::Plant;

// Как CachedResource в КД: не отправляется по сети, не сохраняется в прототипе.
#[derive(Component)]
pub(super) struct CachedResource(pub(super) f32);

pub(super) fn passive_resource(world: &mut World, entity: Entity) -> f32 {
    let Some(grid) = world.get::<Transform>(entity).and_then(Transform::grid) else { return 0.0; };
    if world.get::<MapGrid>(grid).is_none() {
        return 0.0;
    }
    if let Some(cached) = world.get::<CachedResource>(entity) {
        return cached.0;
    }
    let Some(tile) = world.tile_of(entity) else { return 0.0; };
    let resource = world.get_resource::<TileDefinitions>()
        .and_then(|tiles| tiles.get(tile.tile.type_id))
        .and_then(|definition| world.get::<Plant>(entity)?.soil_resource_gathering.get(&definition.id))
        .copied().unwrap_or(0.0);
    world.entity_mut(entity).insert(CachedResource(resource));
    resource
}
