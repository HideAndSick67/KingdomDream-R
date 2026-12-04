//! Правило клетки по `KDPlayerPlacedTilesComponent.cs` @ bb84097c31a1bab3c6d1712fb9aab865ca1e56c4.
//! Нет пока: проверки сетевого предсказания.

use super::*;

#[test]
fn only_marked_cells_are_removable_on_a_protected_grid() {
    let mut world = World::new();
    let vicho = world.spawn_empty().id();
    let vanilla = world.spawn_empty().id();
    let cell = TileCoord::new(-2, 4, 0);
    let above = TileCoord::new(-2, 4, 1);
    protect(&mut world, vicho);
    assert!(!can_remove(&world, vicho, cell));
    assert!(can_remove(&world, vanilla, cell));
    record(&mut world, vicho, cell);
    protect(&mut world, vicho);
    assert!(can_remove(&world, vicho, cell));
    assert!(!can_remove(&world, vicho, above));
}
