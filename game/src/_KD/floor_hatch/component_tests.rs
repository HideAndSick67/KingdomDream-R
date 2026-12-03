//! Формат KDFloorDoorComponent.cs и KDStoredTile.cs, KingdomDream
//! @ bb84097c31a1bab3c6d1712fb9aab865ca1e56c4.
//! Нет пока: проверки полного сохранения карты с люком.

use astrocore_data::{from_node, parse_yaml};
use astrocore_map::{Tile, TileDefinitions};

use super::{KdFloorDoor, StoredTile};

#[test]
fn reads_original_vector_and_stored_tile() {
    let node = parse_yaml(
        "tileSize: 1,1\nhideVisuallyOnly: true\nstoredTiles:\n  '-3,7':\n    prototype: FloorSteel\n    flags: 1\n    variant: 2\n    rotationMirroring: 3\n",
    )
    .unwrap();
    let hatch: KdFloorDoor = from_node(&node).unwrap();
    assert_eq!(hatch.tile_size, [1, 1]);
    assert!(hatch.policy.hide_visually_only);
    assert_eq!(hatch.hidden_tile_prototype, "KDTransparent");
    assert_eq!(hatch.stored_tiles["-3,7"].rotation_mirroring, 3);
}

#[test]
fn original_floor_round_trips_across_different_numeric_ids() {
    let mut first = TileDefinitions::default();
    let from = first.register("FloorSteel", None, 3);
    let mut second = TileDefinitions::default();
    second.register("DifferentFloor", None, 1);
    let to = second.register("FloorSteel", None, 3);
    let initial = Tile { type_id: from, variant: 2, flags: 1, rotation: 3 };
    let stored = StoredTile::from_tile(initial, &first).unwrap();
    assert_ne!(from, to);
    assert_eq!(stored.resolve(&second), Some(Tile { type_id: to, ..initial }));
}
