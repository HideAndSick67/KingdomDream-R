use super::*;
use crate::{node_container::rebuild, testing::{spawn_at, station, world_with}};

#[test]
fn closed_valve_keeps_ends_separate_but_preserves_visual_connections() {
    let mut world = world_with(r#"
- type: entity
  id: Pipe
  components:
  - type: Transform
    anchored: true
  - type: NodeContainer
    nodes:
      power:
        !type:CableNode
        nodeGroupID: Apc
- type: entity
  id: Valve
  components:
  - type: Transform
    anchored: true
  - type: CEToggleableConnector
    active: false
  - type: NodeContainer
    nodes:
      center:
        !type:CEConnectorCenterNode
        nodeGroupID: Apc
      east:
        !type:CEConnectorEdgeNode
        direction: East
        nodeGroupID: Apc
      west:
        !type:CEConnectorEdgeNode
        direction: West
        nodeGroupID: Apc
"#);
    let grid = station(&mut world);
    let left = spawn_at(&mut world, "Pipe", grid, 1, 1);
    let valve = spawn_at(&mut world, "Valve", grid, 2, 1);
    let right = spawn_at(&mut world, "Pipe", grid, 3, 1);
    for active in [false, true, false] {
        set_valve(&mut world, valve, active);
        rebuild(&mut world);
        let groups = world.resource::<NodeGroups>();
        assert_eq!(groups.group_of(left, "power") == groups.group_of(right, "power"), active);
        assert_eq!(mask(&world, valve), 4 | 8);
    }
}
