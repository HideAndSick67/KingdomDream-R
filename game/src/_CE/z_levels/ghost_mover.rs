//! Действия призрака по CEZLevelGhostMoverComponent.cs,
//! CESharedZLevelGhostMoverSystem.cs и CEZLevelGhostMoverSystem.cs,
//! KingdomDream @ bb84097c31a1bab3c6d1712fb9aab865ca1e56c4.
//! Нет пока: посторонних сетей этажей и клиентского предсказания перехода.

use astrocore_ecs::{EventWorldExt, MapInit, RegistryWorldExt};
use astrocore_map::{MoveEvent, TransformWorldExt};
use astrocore_net::{Actor, PlayerAttached};
use bevy_ecs::{component::Component, entity::Entity, world::World};
use serde::{Deserialize, Serialize};

use crate::Side;
use crate::actions::{ActionEvent, ActionsWorldExt};
use crate::ghost::Ghost;

use super::network;

#[derive(Component, Clone, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
struct GhostMover {
    up_action_proto: String,
    down_action_proto: String,
    #[serde(skip)]
    actions: [Option<Entity>; 2],
}

impl Default for GhostMover {
    fn default() -> Self {
        Self {
            up_action_proto: "CEActionZLevelUp".into(),
            down_action_proto: "CEActionZLevelDown".into(),
            actions: [None; 2],
        }
    }
}

fn refresh(world: &mut World, ghost: Entity) {
    let on_network = world
        .map_coordinates(ghost)
        .is_some_and(|at| network::contains(world, at));
    if !on_network {
        if let Some(actions) = world.get::<GhostMover>(ghost).map(|state| state.actions) {
            for action in actions.into_iter().flatten() {
                world.remove_action(ghost, action);
            }
            if let Some(mut state) = world.get_mut::<GhostMover>(ghost) {
                state.actions = [None; 2];
            }
        }
        return;
    }
    if world.get::<GhostMover>(ghost).is_none() {
        world.entity_mut(ghost).insert(GhostMover::default());
    }
    let Some(state) = world.get::<GhostMover>(ghost).cloned() else {
        return;
    };
    let mut actions = state.actions;
    for (slot, prototype) in actions.iter_mut().zip([state.up_action_proto, state.down_action_proto]) {
        if slot.is_none() {
            *slot = world.add_action(ghost, &prototype, None);
        }
    }
    if let Some(mut state) = world.get_mut::<GhostMover>(ghost) {
        state.actions = actions;
    }
}

fn move_ghost(world: &mut World, ghost: Entity, event: &mut ActionEvent) {
    if event.handled || event.performer != ghost || world.get::<Ghost>(ghost).is_none()
        || world.get::<Actor>(ghost).is_none()
    {
        return;
    }
    let Some(actions) = world.get::<GhostMover>(ghost).map(|state| state.actions) else {
        return;
    };
    let delta = match event.kind.as_str() {
        "CEZLevelActionUp" if actions[0] == Some(event.action) => 1,
        "CEZLevelActionDown" if actions[1] == Some(event.action) => -1,
        _ => return,
    };
    event.handled = network::move_by(world, ghost, delta);
}

pub(super) fn install(world: &mut World, side: Side) {
    world.register_data_component_as::<GhostMover>("CEZLevelGhostMover");
    if !side.is_server() {
        return;
    }
    world.subscribe::<Ghost, MapInit>(|world, ghost, _| refresh(world, ghost));
    world.subscribe::<Ghost, PlayerAttached>(|world, ghost, _| refresh(world, ghost));
    world.subscribe::<Ghost, MoveEvent>(|world, ghost, _| {
        if world.get::<GhostMover>(ghost).is_some_and(|state| state.actions.iter().all(Option::is_some))
            && world.map_coordinates(ghost).is_some_and(|at| network::contains(world, at))
        {
            return;
        }
        refresh(world, ghost);
    });
    world.subscribe::<GhostMover, ActionEvent>(move_ghost);
}
