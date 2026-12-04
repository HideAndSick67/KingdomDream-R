//! Плата определяет прототип конечного узла конструкции (BoardNodeEntity.cs и
//! MachineBoardComponent.cs, KingdomDream @ bb84097c31a1bab3c6d1712fb9aab865ca1e56c4).
//! Пока только машинные платы: компьютерные и электронные отдельного типа не подключены.

use std::collections::BTreeMap;

use astrocore_data::DataNode;
use astrocore_ecs::RegistryWorldExt;
use astrocore_map::ContainerWorldExt;
use astrocore_prototypes::Prototypes;
use bevy_ecs::{component::Component, entity::Entity, world::World};
use serde::{Deserialize, Serialize};

#[derive(Component, Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct MachineBoard {
    pub(super) prototype: String,
    #[serde(default)]
    pub(super) stack_requirements: BTreeMap<String, i32>,
    #[serde(default)]
    pub(super) component_requirements: BTreeMap<String, PartRequirement>,
    #[serde(default)]
    pub(super) tag_requirements: BTreeMap<String, PartRequirement>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct PartRequirement {
    pub(super) amount: i32,
    pub(super) default_prototype: String,
    #[serde(default)]
    pub(super) examine_name: Option<String>,
}

pub(super) fn container_name(entity: &DataNode) -> Option<String> {
    if entity.type_tag() != Some("BoardNodeEntity") {
        return None;
    }
    entity.get("container")?.as_str().map(str::to_owned)
}

pub(super) fn machine_prototype<'a>(
    world: &'a World,
    frame: Entity,
    container: &str,
) -> Option<&'a str> {
    let board = *world.container(frame, container)?.entities().first()?;
    let id = world.get::<MachineBoard>(board)?.prototype.as_str();
    world.get_resource::<Prototypes>()?.entity(id)?;
    Some(id)
}

pub(super) fn install(world: &mut World) {
    world.register_data_component::<MachineBoard>();
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::construction::{Construction, change_node, graph};
    use crate::testing::{spawn_at, station, world_with};
    use astrocore_map::ContainerKind;

    #[test]
    fn a_board_node_reads_the_prototype_from_the_installed_board() {
        let mut world = world_with(r#"
- type: entity
  id: ExampleFrame
  components:
  - type: Construction
    graph: BoardGraph
    node: frame
    containers: [machine_board]
- type: entity
  id: ExampleMachine
- type: entity
  id: ExampleBoard
  components:
  - type: MachineBoard
    prototype: ExampleMachine
- type: constructionGraph
  id: BoardGraph
  start: frame
  graph:
  - node: frame
    entity: ExampleFrame
  - node: machine
    entity: !type:BoardNodeEntity { container: machine_board }
"#);
        let grid = station(&mut world);
        let frame = spawn_at(&mut world, "ExampleFrame", grid, 1, 1);
        let board = spawn_at(&mut world, "ExampleBoard", grid, 1, 1);
        let graph = graph(&mut world, "BoardGraph").unwrap();
        let container = graph.nodes["machine"].board_container.as_deref().unwrap();
        world.ensure_container(frame, container, ContainerKind::List);
        assert_eq!(machine_prototype(&world, frame, container), None);
        assert!(!change_node(&mut world, frame, None, "machine", true));
        assert_eq!(world.get::<Construction>(frame).unwrap().node, "frame");
        let _ = world.force_insert_into_container(board, frame, container);
        assert_eq!(machine_prototype(&world, frame, container), Some("ExampleMachine"));
        assert!(change_node(&mut world, frame, None, "machine", true));
        let new = world.query::<(Entity, &Construction)>()
            .iter(&world)
            .find_map(|(entity, construction)| {
                (entity != frame && construction.node == "machine").then_some(entity)
            })
            .unwrap();
        assert_eq!(world.container(new, container).unwrap().entities(), &[board]);
    }
}
