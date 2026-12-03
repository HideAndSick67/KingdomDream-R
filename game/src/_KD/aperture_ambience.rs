//! Постоянные звуки через те же акустические проёмы, что и разовые.
//! Источник маршрута: KDZLevelsAudioSystem.cs, KingdomDream
//! @ bb84097c31a1bab3c6d1712fb9aab865ca1e56c4.
//! Адаптация: AmbientSound Astrocore запускается на клиенте, поэтому
//! сервер обновляет только набор виртуальных выходов и параметры звука.

use std::collections::HashMap;
use std::hash::{DefaultHasher, Hash, Hasher};

use astrocore_audio::{AmbientSound, ProjectedAmbient, ProjectedAmbients};
use astrocore_ecs::{GameTime, GameWorldExt, Update};
use astrocore_map::{ContainerWorldExt, LevelApertures, Transform, TransformWorldExt};
use bevy_ecs::{entity::Entity, world::World};

use crate::Side;
use super::aperture_audio;

const MAX_PER_FLOOR: usize = 128;

pub(super) fn install(world: &mut World, side: Side) {
    if side.is_server() {
        world.add_game_systems(Update, update);
    }
}

fn key(entity: Entity, z: i16) -> u64 {
    let mut hash = DefaultHasher::new();
    (entity, z).hash(&mut hash);
    hash.finish()
}

fn update(world: &mut World) {
    if !world.get_resource::<GameTime>().is_some_and(|time| time.tick.0.is_multiple_of(6)) {
        return;
    }
    let mut map_query = world.query::<(Entity, &LevelApertures)>();
    let maps: Vec<_> = map_query.iter(world).map(|(entity, _)| entity).collect();
    if maps.is_empty() {
        return;
    }

    let mut candidates: HashMap<Entity, Vec<ProjectedAmbient>> = HashMap::new();
    let mut query = world.query::<(Entity, &AmbientSound, &Transform)>();
    for (entity, ambient, transform) in query.iter(world) {
        if !ambient.enabled || !ambient.range.is_finite() || ambient.range <= 0.0
            || world.containing_container(entity).is_some()
        {
            continue;
        }
        let (Some(map), Some(origin)) = (transform.map(), world.map_coordinates(entity)) else {
            continue;
        };
        if world.get::<LevelApertures>(map).is_none() {
            continue;
        }
        let list = candidates.entry(map).or_default();
        for at in aperture_audio::routes(world, origin) {
            list.push(ProjectedAmbient {
                key: key(entity, at.z),
                position: at.position,
                z: at.z,
                ambient: ambient.clone(),
            });
        }
    }

    for map in maps {
        let mut sources = candidates.remove(&map).unwrap_or_default();
        sources.sort_by(|a, b| a.z.cmp(&b.z)
            .then_with(|| b.ambient.range.total_cmp(&a.ambient.range)).then_with(|| a.key.cmp(&b.key)));
        let mut floor = None;
        let mut remaining = 0;
        sources.retain(|sample| {
            if floor != Some(sample.z) {
                floor = Some(sample.z);
                remaining = MAX_PER_FLOOR;
            }
            if remaining == 0 {
                return false;
            }
            remaining -= 1;
            true
        });
        let data = ProjectedAmbients { sources };
        if world.get::<ProjectedAmbients>(map) != Some(&data) {
            world.entity_mut(map).insert(data);
        }
    }
}
