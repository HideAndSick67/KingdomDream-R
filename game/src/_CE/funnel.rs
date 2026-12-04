//! Автоматическая воронка и активатор конвейера. Источники:
//! Content.{Server,Shared}/_CE/Funnel, KingdomDream @ bb84097c31a1bab3c6d1712fb9aab865ca1e56c4.
//! Нет пока: отдельного импорта прототипов воронки, контроллера и конструкции.

mod ports;

use std::time::Duration;

use astrocore_audio::{AudioWorldExt, SoundSpecifier};
use astrocore_ecs::{EntityUnpaused, EventWorldExt, GameTime, GameWorldExt, Paused, RegistryWorldExt, Update};
use astrocore_map::{ContainerWorldExt, TransformWorldExt};
use astrocore_physics::StartCollide;
use bevy_ecs::{component::Component, entity::Entity, query::Without, resource::Resource, world::World};
use serde::{Deserialize, Serialize};

use crate::{Side, storage::{STORAGE_CONTAINER, StorageWorldExt}};

#[derive(Component, Clone, Debug, Deserialize, Serialize)]
#[serde(default, rename_all = "camelCase")]
struct CEFunnel {
    fixture_id: String,
    insert_sound: Option<SoundSpecifier>,
    eject_sound: Option<SoundSpecifier>,
    active_extraction: bool,
    extraction_frequency: f32,
    container_check_id: String,
    #[serde(skip)]
    next_extraction: Duration,
}

impl Default for CEFunnel {
    fn default() -> Self {
        Self {
            fixture_id: "collect".into(),
            insert_sound: None,
            eject_sound: None,
            active_extraction: false,
            extraction_frequency: 1.0,
            container_check_id: STORAGE_CONTAINER.into(),
            next_extraction: Duration::ZERO,
        }
    }
}

#[derive(Component, Default, Deserialize, Serialize)]
struct CEFunnelActivator {}

#[derive(Resource, Default)]
struct Contacts(Vec<(Entity, Entity)>);

fn on_contact(world: &mut World, funnel: Entity, event: &mut StartCollide) {
    if world.get::<CEFunnel>(funnel).is_some_and(|c| c.fixture_id == event.our_fixture) {
        // Не перестраиваем контейнеры и физическое дерево внутри прохода контактов.
        world.resource_mut::<Contacts>().0.push((funnel, event.other_entity));
    }
}

fn play(world: &mut World, funnel: Entity, sound: Option<&SoundSpecifier>) {
    if let (Some(sound), Some(at)) = (sound, world.map_coordinates(funnel)) {
        world.play_at(sound, at, None);
    }
}

fn insert_contact(world: &mut World, unit: Entity, item: Entity) {
    let (Some(funnel), Some(port)) = (world.get::<CEFunnel>(unit).cloned(), ports::at(world, unit))
    else { return; };
    let (Some(source), Some(target)) = (world.map_coordinates(unit), world.map_coordinates(item))
    else { return; };
    if source.map != target.map || source.z != target.z || world.is_in_container_or_nested(item)
        || world.get::<Paused>(unit).is_some()
    {
        return;
    }
    for destination in port.destinations(world) {
        if world.container(destination, &funnel.container_check_id).is_none() {
            continue;
        }
        let accepted = if funnel.container_check_id == STORAGE_CONTAINER {
            world.storage_insert(destination, item, None, true)
        } else {
            world.insert_into_container(item, destination, &funnel.container_check_id).is_ok()
        };
        if accepted {
            play(world, unit, funnel.insert_sound.as_ref());
            return;
        }
    }
}

fn extract(world: &mut World, unit: Entity, funnel: &CEFunnel, port: &ports::Port) {
    let Some(exit) = world.coordinates(unit) else { return; };
    for owner in port.destinations(world) {
        let Some(item) = world.container(owner, &funnel.container_check_id)
            .and_then(|container| container.entities().first()).copied()
        else { continue; };
        if world.remove_from_container(item, Some(exit)).is_ok() {
            play(world, unit, funnel.eject_sound.as_ref());
            return;
        }
    }
}

fn update(world: &mut World) {
    let now = world.resource::<GameTime>().cur_time();
    let work: Vec<_> = world.query_filtered::<(Entity, &CEFunnel), Without<Paused>>()
        .iter(world).filter_map(|(unit, state)| {
            let port = ports::at(world, unit);
            let active = port.as_ref().is_some_and(|port| port.has_activator(world));
            let due = active && now >= state.next_extraction;
            (state.active_extraction != active || due).then_some((unit, active, port, due))
        }).collect();
    for (unit, active, port, due) in work {
        let Some(mut state) = world.get_mut::<CEFunnel>(unit) else { continue; };
        state.active_extraction = active;
        let Some(port) = port.filter(|_| due) else { continue; };
        let interval = Duration::try_from_secs_f32(state.extraction_frequency)
            .unwrap_or(Duration::from_secs(1)).max(Duration::from_millis(1));
        state.next_extraction = now.saturating_add(interval);
        let config = state.clone();
        extract(world, unit, &config, &port);
    }
    for (unit, item) in std::mem::take(&mut world.resource_mut::<Contacts>().0) {
        insert_contact(world, unit, item);
    }
}

pub(crate) fn install(world: &mut World, side: Side) {
    world.register_data_component::<CEFunnel>();
    world.register_data_component::<CEFunnelActivator>();
    if side.is_server() {
        world.init_resource::<Contacts>();
        world.subscribe::<CEFunnel, StartCollide>(on_contact);
        world.subscribe::<CEFunnel, EntityUnpaused>(|world, unit, event| {
            if let Some(mut funnel) = world.get_mut::<CEFunnel>(unit) {
                funnel.next_extraction = funnel.next_extraction.saturating_add(event.paused_for);
            }
        });
        world.add_game_systems(Update, update);
    }
}
