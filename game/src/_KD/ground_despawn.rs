//! Исчезновение предметов на земле: Content.{Server,Shared}/_KD/EntityEffects/
//! KDTimedDespawnOnGround{System,Component}.cs, KingdomDream @ bb84097c31a1bab3c6d1712fb9aab865ca1e56c4.
//! Нет пока: выдачи клиенту служебного таймера. Время из старого раунда карта не переносит.

use std::time::Duration;

use astrocore_ecs::{
    ComponentInit, EntityUnpaused, EventWorldExt, GameTime, GameWorldExt, LifecycleWorldExt,
    MetaData, RegistryWorldExt, Update,
};
use astrocore_map::{ContainerWorldExt, EntGotInsertedIntoContainer, EntGotRemovedFromContainer};
use bevy_ecs::{component::Component, entity::Entity, resource::Resource, world::World};
use serde::{Deserialize, Serialize};

use crate::{
    Side, entity_storage::{ENTITY_STORAGE_CONTAINER, EntityStorage}, mobs::{MobState, MobStateWorldExt},
};

#[derive(Component, Clone, Debug, Deserialize, Serialize)]
#[serde(default, rename_all = "camelCase")]
struct TimedDespawnOnGround {
    despawn_time: f64,
    #[serde(skip)]
    grounded_since: Option<Duration>,
}

impl Default for TimedDespawnOnGround {
    fn default() -> Self {
        Self { despawn_time: 300.0, grounded_since: None }
    }
}

#[derive(Default, Resource)]
struct NextScan(Duration);

fn now(world: &World) -> Duration {
    world.get_resource::<GameTime>().map(GameTime::cur_time).unwrap_or_default()
}

fn set_grounded(world: &mut World, item: Entity, time: Option<Duration>) {
    if let Some(mut data) = world.get_mut::<TimedDespawnOnGround>(item) {
        data.grounded_since = time;
    }
}

pub(super) fn install(world: &mut World, side: Side) {
    world.register_data_component_as::<TimedDespawnOnGround>("KDTimedDespawnOnGround");
    if !side.is_server() {
        return;
    }
    world.init_resource::<NextScan>();
    world.subscribe::<TimedDespawnOnGround, ComponentInit>(|world, item, _| {
        let time = world.containing_container(item).is_none().then(|| now(world));
        set_grounded(world, item, time);
    });
    world.subscribe::<TimedDespawnOnGround, EntGotInsertedIntoContainer>(|world, item, _| {
        set_grounded(world, item, None);
    });
    world.subscribe::<TimedDespawnOnGround, EntGotRemovedFromContainer>(|world, item, _| {
        let time = now(world);
        set_grounded(world, item, Some(time));
    });
    world.subscribe::<TimedDespawnOnGround, EntityUnpaused>(|world, item, event| {
        if let Some(mut data) = world.get_mut::<TimedDespawnOnGround>(item) {
            data.grounded_since = data.grounded_since.map(|time| time.saturating_add(event.paused_for));
        }
    });
    world.add_game_systems(Update, tick);
}

fn tick(world: &mut World) {
    let time = now(world);
    {
        let mut next = world.resource_mut::<NextScan>();
        if time < next.0 {
            return;
        }
        next.0 = time.saturating_add(Duration::from_secs(1));
    }
    let candidates: Vec<_> = world
        .query::<(Entity, &MetaData, &TimedDespawnOnGround)>()
        .iter(world)
        .filter(|(_, meta, _)| !meta.paused())
        .map(|(item, _, data)| (item, data.grounded_since, data.despawn_time))
        .collect();
    for (item, since, delay) in candidates {
        if world.containing_container(item).is_some() {
            if since.is_some() {
                set_grounded(world, item, None);
            }
            continue;
        }
        let living = world.mob_state(item).is_some_and(|state| state != MobState::Dead);
        let occupied_storage = world.get::<EntityStorage>(item).is_some()
            && world.container(item, ENTITY_STORAGE_CONTAINER).is_some_and(|storage| {
                !storage.entities().is_empty()
            });
        if living || occupied_storage || since.is_none() {
            set_grounded(world, item, Some(time));
            continue;
        }
        if delay.is_finite() && since.is_some_and(|start| time.saturating_sub(start).as_secs_f64() >= delay) {
            world.queue_delete(item);
        }
    }
}
