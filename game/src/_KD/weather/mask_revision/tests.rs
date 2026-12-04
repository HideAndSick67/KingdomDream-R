//! Инвалидация при изменении тайлов, по WeatherRenderMaskSystem.cs, KingdomDream
//! @ bb84097c31a1bab3c6d1712fb9aab865ca1e56c4.
//! Нет пока: интеграционной проверки прихода репликации.

use super::*;

#[test]
fn a_tile_event_invalidates_the_current_mask() {
    let mut world = World::new();
    world.init_resource::<Revision>();
    world.subscribe_broadcast::<TileChanged>(|world, _| invalidate(world));
    let grid = world.spawn_empty().id();
    assert_eq!(world.resource::<Revision>().0, 0);
    world.raise_broadcast(&mut TileChanged { grid, changes: Vec::new() });
    assert_eq!(world.resource::<Revision>().0, 1);
}
