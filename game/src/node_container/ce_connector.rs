//! Content.Server/_CE/Power/Node/CEConnectorNode.cs, KingdomDream @ bb84097c31a1bab3c6d1712fb9aab865ca1e56c4.
//! Клапан соединяет боковые узлы через отключаемый центральный узел.
//! Нет пока: соседних этажей (это отдельный тип CECableVerticalNode).

use super::{CARDINALS, NodeContainer, NodeKind, NodeRef, nodes_in};
use astrocore_data::DataNode;
use astrocore_map::TileCoord;
use bevy_ecs::{entity::Entity, world::World};

pub(super) fn enabled(world: &World, entity: Entity, node: &str, kind: NodeKind) -> bool {
    if kind != NodeKind::CeConnectorCenter {
        return true;
    }
    crate::ce::power_pipe::valve_active(world, entity).unwrap_or_else(|| {
        world.get::<NodeContainer>(entity)
            .and_then(|container| container.nodes.get(node))
            .and_then(|data| data.get("active"))
            .and_then(DataNode::as_str)
            .is_none_or(|value| !value.eq_ignore_ascii_case("false"))
    })
}

pub(super) fn reachable(world: &World, grid: Entity, cell: TileCoord, kind: NodeKind) -> Vec<NodeRef> {
    match kind {
        NodeKind::CeConnectorCenter => nodes_in(world, grid, cell).into_iter()
            .filter_map(|(entity, name, info)| matches!(info.kind, NodeKind::CeConnectorEdge(_))
                .then_some((entity, name)))
            .collect(),
        NodeKind::CeConnectorEdge(facing) => std::iter::once((None, cell))
            .chain(CARDINALS.into_iter().map(|dir| (Some(dir), cell.offset(dir.int_vec()))))
            .flat_map(|(dir, at)| nodes_in(world, grid, at).into_iter()
                .filter_map(move |(entity, name, info)| {
                    let cable = info.kind == NodeKind::Cable && dir == Some(facing);
                    let center = info.kind == NodeKind::CeConnectorCenter
                        && enabled(world, entity, &name, info.kind);
                    (cable || center).then_some((entity, name))
                }))
            .collect(),
        _ => Vec::new(),
    }
}
