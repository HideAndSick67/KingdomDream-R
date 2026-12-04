//! Штатная плата и детали готовой машины: ConstructionSystem.Machine.cs,
//! Components/MachineComponent.cs, KingdomDream @ bb84097c31a1bab3c6d1712fb9aab865ca1e56c4.
//! Инициализация включена для графа CEMachine. Собранная вручную машина получает
//! детали со старой рамы и не создаёт повторный комплект.

use astrocore_data::DataNode;
use astrocore_ecs::{EventWorldExt, LifecycleWorldExt, MapInit, RegistryWorldExt};
use astrocore_map::{ContainerKind, ContainerWorldExt, EntityCoordinates, SpawnWorldExt, TransformWorldExt};
use bevy_ecs::{component::Component, entity::Entity, resource::Resource, world::World};
use serde::{Deserialize, Serialize};

use crate::Side;
use crate::stack::{prototype_max_count, stack_spawn_prototype};

use super::{Construction, machine_board::MachineBoard, spawn_prototype};

const BOARD: &str = "machine_board";
const PARTS: &str = "machine_parts";

#[derive(Component, Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
struct Machine {
    #[serde(default)]
    board: Option<String>,
}

#[derive(Resource, Default)]
struct FrameSpawn(Option<String>);

#[derive(Debug, Clone, Copy)]
pub(super) struct MachineDeconstructed;

pub(super) fn is_deconstructed(action: &DataNode) -> bool {
    action.get("event").and_then(DataNode::type_tag) == Some("MachineDeconstructedEvent")
}

pub(super) fn raise_deconstructed(world: &mut World, entity: Entity, action: &DataNode) {
    if !is_deconstructed(action) {
        return;
    }
    let mut event = MachineDeconstructed;
    if super::flag(action, "broadcast", false) {
        world.raise_and_broadcast(entity, &mut event);
    } else {
        world.raise(entity, &mut event);
    }
}

pub(super) fn spawn_from_frame(
    world: &mut World,
    prototype: &str,
    at: EntityCoordinates,
) -> Option<Entity> {
    let previous = world.resource_mut::<FrameSpawn>().0.replace(prototype.to_owned());
    let result = world.spawn_attached(prototype, at).ok();
    world.resource_mut::<FrameSpawn>().0 = previous;
    result
}

fn stock(world: &mut World, entity: Entity) {
    if !world.get::<Construction>(entity).is_some_and(|c| c.graph == "CEMachine") {
        return;
    }
    if world.resource::<FrameSpawn>().0.as_deref().is_some_and(|id| {
        world.get::<astrocore_ecs::MetaData>(entity)
            .is_some_and(|data| data.prototype.as_deref() == Some(id))
    }) {
        return;
    }
    let Some(id) = world.get::<Machine>(entity).and_then(|m| m.board.clone()) else {
        return;
    };
    world.ensure_container(entity, BOARD, ContainerKind::List);
    world.ensure_container(entity, PARTS, ContainerKind::List);
    if world.container(entity, BOARD).is_some_and(|slot| !slot.is_empty()) {
        return;
    }
    let Some(at) = world.coordinates(entity) else {
        return;
    };
    let Ok(board) = world.spawn_attached(&id, at) else {
        return;
    };
    let Some(requirements) = world.get::<MachineBoard>(board).cloned() else {
        world.queue_delete(board);
        return;
    };
    if world.force_insert_into_container(board, entity, BOARD).is_err() {
        world.queue_delete(board);
        return;
    }

    for (kind, mut amount) in requirements.stack_requirements {
        let Some(prototype) = stack_spawn_prototype(world, &kind) else {
            continue;
        };
        let limit = prototype_max_count(world, &prototype).max(1);
        while amount > 0 {
            let count = amount.min(limit);
            for part in spawn_prototype(world, &prototype, count, at) {
                let _ = world.force_insert_into_container(part, entity, PARTS);
            }
            amount -= count;
        }
    }
    for requirement in requirements.component_requirements.values().chain(requirements.tag_requirements.values()) {
        for _ in 0..requirement.amount {
            if let Ok(part) = world.spawn_attached(&requirement.default_prototype, at) {
                let _ = world.force_insert_into_container(part, entity, PARTS);
            }
        }
    }
}

pub(super) fn install(world: &mut World, side: Side) {
    world.register_data_component::<Machine>();
    world.init_resource::<FrameSpawn>();
    if side.is_server() {
        world.subscribe::<Machine, MapInit>(|world, entity, _| stock(world, entity));
    }
}
