//! Правило прозрачного верхнего пола из CERoofSystem.cs @ bb84097c31a1bab3c6d1712fb9aab865ca1e56c4.

use std::collections::BTreeSet;

use astrocore_map::{LevelApertures, Tile};

use super::blocks_sun;

#[test]
fn only_opaque_upper_tiles_block_sun() {
    let levels = LevelApertures {
        levels: BTreeSet::from([-1, 0, 1]),
        transparent_tiles: BTreeSet::from([2]),
    };
    assert!(blocks_sun(Tile::new(1), &levels));
    assert!(!blocks_sun(Tile::new(2), &levels));
    assert!(!blocks_sun(Tile::EMPTY, &levels));
}
