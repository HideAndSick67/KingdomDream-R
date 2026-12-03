//! Серверная адаптация KDZLevelProjectedLightingSystem.cs, KingdomDream
//! @ bb84097c31a1bab3c6d1712fb9aab865ca1e56c4. Клиент получает только пятна
//! света в проёмах, а не скрытые источники и их идентификаторы.
//! Как в КД, ориентированный источник проецируется точечным светом.

use std::collections::HashMap;

use astrocore_ecs::{GameTime, GameWorldExt, Update};
use astrocore_light::{PointLight, ProjectedLight, ProjectedLights};
use astrocore_map::{ContainerManager, InContainer, LevelApertures, Transform, TransformWorldExt};
use bevy_ecs::{entity::Entity, world::World};

use crate::Side;

use super::projector;

pub(in crate::kd) fn install(world: &mut World, side: Side) {
    if side.is_server() {
        world.add_game_systems(Update, update);
    }
}

fn in_opaque_container(world: &World, mut entity: Entity) -> bool {
    for _ in 0..32 {
        let Some(inside) = world.get::<InContainer>(entity) else {
            return false;
        };
        if world.get::<ContainerManager>(inside.owner)
            .and_then(|manager| manager.containers.get(&*inside.id))
            .is_none_or(|container| container.occludes_light)
        {
            return true;
        }
        entity = inside.owner;
    }
    true
}

fn update(world: &mut World) {
    if !world.get_resource::<GameTime>().is_some_and(|time| time.tick.0.is_multiple_of(5)) {
        return;
    }
    let mut maps_query = world.query::<(Entity, &LevelApertures)>();
    let maps: Vec<_> = maps_query.iter(world).map(|(entity, _)| entity).collect();
    if maps.is_empty() {
        return;
    }
    let mut light_query = world.query::<(Entity, &PointLight, &Transform)>();
    let mut samples: HashMap<Entity, Vec<ProjectedLight>> = HashMap::new();
    for (entity, light, transform) in light_query.iter(world) {
        if !light.enabled || !light.energy.is_finite() || light.energy < 0.05
            || !light.radius.is_finite() || light.radius <= 0.0 || light.light_mask.is_some()
        {
            continue;
        }
        let Some(map) = transform.map().filter(|map| maps.contains(map)) else {
            continue;
        };
        if in_opaque_container(world, entity) {
            continue;
        }
        let (Some(mut position), Some(pose)) = (world.map_coordinates(entity), world.world_transform(entity))
        else {
            continue;
        };
        position.position = pose.to_world(light.offset);
        projector::collect(world, map, position, transform.grid(), light, samples.entry(map).or_default());
    }
    for map in maps {
        let mut lights = samples.remove(&map).unwrap_or_default();
        lights.sort_by(|a, b| a.z.cmp(&b.z).then_with(|| b.energy.total_cmp(&a.energy)));
        let mut last = None;
        let mut count = 0;
        lights.retain(|sample| {
            if last != Some(sample.z) {
                last = Some(sample.z);
                count = 0;
            }
            count += 1;
            count <= 128
        });
        let data = ProjectedLights { lights };
        if world.get::<ProjectedLights>(map) != Some(&data) {
            world.entity_mut(map).insert(data);
        }
    }
}
