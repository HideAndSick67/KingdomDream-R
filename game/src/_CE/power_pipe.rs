//! Content.Server/_CE/Power/{CEPowerSystem,CEPipeVisSystem}.cs и клиентский
//! CEPipeVisualizerSystem, KingdomDream @ bb84097c31a1bab3c6d1712fb9aab865ca1e56c4.
//! Нет пока: стояков, поломки с утечкой маны и прогнозирования клиентом.

use astrocore_audio::{AudioWorldExt, SoundSpecifier};
use astrocore_ecs::{EventWorldExt, GameWorldExt, MapInit, RegistryWorldExt, Update};
use astrocore_net::AppearanceWorldExt;
use bevy_ecs::{component::Component, entity::Entity, system::Local, world::World};
use serde::{Deserialize, Serialize};

use crate::{
    Side, cables::CONNECTED_MASK, interaction::ActivateInWorld,
    node_container::{NodeContainer, NodeGroups, NodeKind, anchored_cell, mark_dirty, node_info, reachable},
    use_delay::{DEFAULT_ID, is_delayed},
};

const VALVE_ENABLED: &str = "enum.CEToggleableCableVisuals.Enabled";

#[derive(Component, Debug, Default, Deserialize, Serialize)]
struct CEPipeVis {}

#[derive(Component, Debug, Deserialize, Serialize)]
#[serde(default)]
struct CEToggleableConnector {
    active: bool,
}

impl Default for CEToggleableConnector {
    fn default() -> Self {
        Self { active: true }
    }
}

pub(crate) fn valve_active(world: &World, entity: Entity) -> Option<bool> {
    world.get::<CEToggleableConnector>(entity).map(|valve| valve.active)
}

fn set_valve(world: &mut World, entity: Entity, active: bool) {
    if let Some(mut valve) = world.get_mut::<CEToggleableConnector>(entity) {
        valve.active = active;
    }
    world.set_appearance(entity, VALVE_ENABLED, active);
    mark_dirty(world);
}

fn activate(world: &mut World, entity: Entity, event: &mut ActivateInWorld) {
    if event.handled || is_delayed(world, entity, DEFAULT_ID) || world.get::<NodeContainer>(entity).is_none() {
        return;
    }
    if let Some(active) = valve_active(world, entity) {
        set_valve(world, entity, !active);
        world.play_entity(&SoundSpecifier::path("/Audio/Effects/toss.ogg"), entity, None);
        event.handled = true;
        // Сброс общей задержки выполняет ActivateInWorld.
    }
}

fn graphics_node(kind: NodeKind) -> bool {
    matches!(kind, NodeKind::Cable | NodeKind::CeConnectorEdge(_))
}

fn mask(world: &World, entity: Entity) -> i64 {
    let (Some((grid, cell)), Some(container), Some(groups)) = (
        anchored_cell(world, entity),
        world.get::<NodeContainer>(entity),
        world.get_resource::<NodeGroups>(),
    ) else { return 0; };
    let mut mask = 0;
    for (name, data) in &container.nodes {
        let Some(info) = node_info(data).filter(|info| graphics_node(info.kind)) else { continue; };
        let Some(group) = groups.group_of(entity, name) else { continue; };
        for (other, port) in reachable(world, entity, name, &info) {
            if groups.group_of(other, &port) != Some(group)
                || !world.get::<NodeContainer>(other)
                    .and_then(|c| c.nodes.get(&port)).and_then(node_info)
                    .is_some_and(|info| graphics_node(info.kind)) {
                continue;
            }
            let Some((other_grid, other_cell)) = anchored_cell(world, other) else { continue; };
            if other_grid != grid || other_cell.z != cell.z {
                continue;
            }
            mask |= match (other_cell.x - cell.x, other_cell.y - cell.y) {
                (0, 1) => 1, (0, -1) => 2, (1, 0) => 4, (-1, 0) => 8, _ => 0,
            };
        }
    }
    mask
}

fn visual_update(world: &mut World, mut seen: Local<Option<u64>>) {
    let Some(generation) = world.get_resource::<NodeGroups>().map(|g| g.generation) else { return; };
    if *seen == Some(generation) {
        return;
    }
    *seen = Some(generation);
    let pipes: Vec<_> = world.query::<(Entity, &CEPipeVis)>().iter(world).map(|(e, _)| e).collect();
    for pipe in pipes {
        let mask = mask(world, pipe);
        world.set_appearance(pipe, CONNECTED_MASK, mask);
    }
}

pub(crate) fn install(world: &mut World, side: Side) {
    world.register_data_component::<CEPipeVis>();
    world.register_data_component::<CEToggleableConnector>();
    if side.is_server() {
        world.subscribe::<CEToggleableConnector, ActivateInWorld>(activate);
        world.subscribe::<CEToggleableConnector, MapInit>(|world, valve, _| {
            if let Some(active) = valve_active(world, valve) {
                world.set_appearance(valve, VALVE_ENABLED, active);
            }
        });
        world.add_game_systems(Update, visual_update);
    }
}

#[cfg(test)]
#[path = "power_pipe_tests.rs"]
mod tests;
