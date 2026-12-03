//! Инициализация из CELockKeySystem.cs и CELockTypePrototype.cs,
//! KingdomDream @ bb84097c31a1bab3c6d1712fb9aab865ca1e56c4.
//! Нет пока: выбора профиля абстрактным ключом по группе комнат.

use std::collections::BTreeMap;

use astrocore_ecs::{EventWorldExt, MapInit};
use astrocore_prototypes::Prototypes;
use bevy_ecs::{entity::Entity, resource::Resource, world::World};

use crate::{examine::loc, game_ticker::RoundRestartCleanup, labels, random};

use super::{Key, RandomLock, ShapedLock};

#[derive(Default, Resource)]
struct RoundShapes(BTreeMap<String, Vec<i32>>);

fn roll(world: &mut World, len: usize) -> Vec<i32> {
    let mut rng = random::random(world);
    (0..len).map(|_| rng.range(-2, 2)).collect()
}

fn generated(world: &mut World, entity: Entity, id: &str) -> Option<Vec<i32>> {
    let (len, label) = {
        let prototypes = world.get_resource::<Prototypes>()?;
        let entry = prototypes.resolved_node("lockType", id)?;
        let len = entry.get("complexity").and_then(|v| v.as_i64()).unwrap_or(3);
        let label = entry.get("name").and_then(|v| v.as_str()).map(str::to_owned);
        (usize::try_from(len).ok()?.min(256), label)
    };
    if len == 0 {
        return None;
    }
    let saved = world.resource::<RoundShapes>().0.get(id).cloned();
    let shape = saved.unwrap_or_else(|| {
        let mut shape = roll(world, len);
        for _ in 0..100 {
            if !world.resource::<RoundShapes>().0.values().any(|v| v == &shape) {
                break;
            }
            shape = roll(world, len);
        }
        world.resource_mut::<RoundShapes>().0.insert(id.to_owned(), shape.clone());
        shape
    });
    if let Some(label) = label {
        let text = loc(world, &label, &[]);
        labels::label(world, entity, Some(&text));
    }
    Some(shape)
}

pub(super) fn install(world: &mut World) {
    world.init_resource::<RoundShapes>();
    world.subscribe_broadcast::<RoundRestartCleanup>(|world, _| {
        world.resource_mut::<RoundShapes>().0.clear();
    });
    world.subscribe::<Key, MapInit>(|world, entity, _| {
        let category = world.get::<Key>(entity).and_then(|c| c.auto_generate_shape.clone());
        if let Some(shape) = category.and_then(|id| generated(world, entity, &id))
            && let Some(mut key) = world.get_mut::<Key>(entity)
        {
            key.shape = shape;
        }
    });
    world.subscribe::<ShapedLock, MapInit>(|world, entity, _| {
        let category = world.get::<ShapedLock>(entity).and_then(|c| c.auto_generate_shape.clone());
        let preset = category.and_then(|id| generated(world, entity, &id));
        let random_len = world.get::<RandomLock>(entity)
            .and_then(|c| usize::try_from(c.length).ok())
            .map(|len| len.min(256));
        let shape = random_len
            .filter(|&len| len != 0)
            .map(|len| roll(world, len))
            .or(preset);
        if let Some(shape) = shape
            && let Some(mut lock) = world.get_mut::<ShapedLock>(entity)
        {
            lock.shape = shape;
        }
    });
}
