//! Content.Server/_CE/Power/Node/CEVerticalCableNode.cs,
//! KingdomDream @ bb84097c31a1bab3c6d1712fb9aab865ca1e56c4.
//! Связываем ответные стояки только на подключённых соседних этажах.
//! Нет пока: портов между разными сетями этажей или независимыми движущимися станциями.

use astrocore_data::DataNode;
use astrocore_map::{MapWorldExt, TileCoord, TransformWorldExt};
use bevy_ecs::{entity::Entity, world::World};

use super::{NodeKind, NodeRef, nodes_in};

pub(super) fn flag(node: &DataNode, name: &str) -> bool {
    node.get(name).and_then(|value| astrocore_data::from_node::<bool>(value).ok()).unwrap_or(false)
}

pub(super) fn reachable(
    world: &World,
    entity: Entity,
    grid: Entity,
    cell: TileCoord,
    up: bool,
    down: bool,
) -> Vec<NodeRef> {
    // Граф неориентированный: этого достаточно, чтобы обычная труба достала стояк.
    let mut found: Vec<_> = nodes_in(world, grid, cell).into_iter()
        .filter_map(|(other, name, info)| (info.kind == NodeKind::Cable).then_some((other, name)))
        .collect();
    let Some(origin) = world.map_coordinates(entity) else { return found; };
    for (delta, enabled) in [(1, up), (-1, down)] {
        if !enabled {
            continue;
        }
        let Some(destination) = crate::ce::z_levels::network::offset(world, origin, delta) else {
            continue;
        };
        // Не переиспользуем локальный индекс чужого грида: ищем клетку на общем XY.
        let Some(tile) = world.tile_at(destination) else { continue; };
        found.extend(nodes_in(world, tile.grid, tile.coord).into_iter().filter_map(
            |(other, name, info)| match info.kind {
                NodeKind::CeVerticalCable { up, down } if (delta > 0 && down) || (delta < 0 && up) => {
                    Some((other, name))
                }
                _ => None,
            },
        ));
    }
    found
}

#[cfg(test)]
#[path = "ce_vertical_tests.rs"]
mod tests;
