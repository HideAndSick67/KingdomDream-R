use std::collections::BTreeSet;

use astrocore_map::{EntityCoordinates, Tile};
use astrocore_math::Vec2;

use super::*;
use crate::{node_container::{NodeGroups, rebuild}, testing::{spawn_at, station, world_with}};

#[test]
fn needs_a_linked_floor_and_a_reciprocal_riser_of_the_same_voltage() {
    let mut world = world_with(r#"
- type: entity
  id: Up
  components:
  - type: Transform
    anchored: true
  - type: NodeContainer
    nodes:
      power:
        !type:CableNode
        nodeGroupID: Apc
      rise:
        !type:CECableVerticalNode
        up: true
        nodeGroupID: Apc
- type: entity
  id: Down
  components:
  - type: Transform
    anchored: true
  - type: NodeContainer
    nodes:
      power:
        !type:CableNode
        nodeGroupID: Apc
      rise:
        !type:CECableVerticalNode
        down: true
        nodeGroupID: Apc
- type: entity
  id: HighDown
  components:
  - type: Transform
    anchored: true
  - type: NodeContainer
    nodes:
      rise:
        !type:CECableVerticalNode
        down: true
        nodeGroupID: HVPower
"#);
    let above = station(&mut world);
    let map_id = world.map_coordinates(above).unwrap().map;
    let map = world.map_entity(map_id).unwrap();
    let below = world.create_grid(map);
    world.set_coordinates(below, EntityCoordinates::on_level(map, Vec2::new(1.0, 0.0), -1), None).unwrap();
    let floor = world.tile_at(astrocore_map::MapCoordinates::on_level(map_id, Vec2::new(2.5, 2.5), 0))
        .map_or(Tile::new(1), |tile| tile.tile);
    world.set_tile(below, TileCoord::new(1, 2, 0), floor);

    let up = spawn_at(&mut world, "Up", below, 1, 2);
    let down = spawn_at(&mut world, "Down", above, 2, 2);
    world.set_tile(below, TileCoord::new(7, 8, 0), floor);
    let lower_wrong_way = spawn_at(&mut world, "Up", below, 7, 8);
    let upper_wrong_way = spawn_at(&mut world, "Up", above, 8, 8);
    let high = spawn_at(&mut world, "HighDown", above, 2, 2);

    rebuild(&mut world);
    let group = |world: &World, entity, name| world.resource::<NodeGroups>().group_of(entity, name).unwrap();
    assert_ne!(group(&world, up, "power"), group(&world, down, "power"));

    crate::ce::z_levels::network::bind_mapping(&mut world, map, BTreeSet::from([-1, 0]));
    rebuild(&mut world);
    let low = group(&world, up, "power");
    assert_eq!(low, group(&world, down, "power"));
    assert_ne!(group(&world, lower_wrong_way, "rise"), group(&world, upper_wrong_way, "rise"));
    assert_ne!(low, group(&world, high, "rise"));
}
