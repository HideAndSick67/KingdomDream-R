//! Восемь соседей и AABB, уменьшенный на 0.1, как в NPCJukeSystem. Фильтр пола
//! Astrocore заменяет часть отсутствующей оценки опасности на краю этажа.

use astrocore_map::{InContainer, MapGrid, TileCoord};
use astrocore_math::{Box2, Vec2};
use astrocore_physics::{Fixtures, Physics, PhysicsWorldExt};
use bevy_ecs::{entity::Entity, world::World};

const NEIGHBORS: [(i32, i32); 8] = [(1, 0), (1, 1), (0, 1), (-1, 1), (-1, 0), (-1, -1), (0, -1), (1, -1)];

pub(super) fn pick(world: &World, actor: Entity, grid: Entity, at: TileCoord, from: usize) -> Option<TileCoord> {
    let own = world.get::<Fixtures>(actor)?;
    let floor = world.get::<MapGrid>(grid)?;
    (0..8).find_map(|step| {
        let (x, y) = NEIGHBORS[(from + step) % 8];
        let tile = TileCoord::new(at.x.checked_add(x)?, at.y.checked_add(y)?, at.z);
        if floor.tile(tile).is_empty() { return None; }
        let mid = tile.center();
        let inset = Vec2::splat(0.4);
        let bounds = Box2::from_corners(mid - inset, mid + inset);
        let blocked = world.entities_intersecting(grid, at.z, bounds).into_iter().any(|entity| {
            entity != actor && entity != grid && world.get::<InContainer>(entity).is_none()
                && world.get::<Physics>(entity).is_some_and(|body| body.can_collide)
                && world.get::<Fixtures>(entity).is_some_and(|their| {
                    own.fixtures.values().any(|a| a.hard && their.fixtures.values().any(|b| b.hard && a.should_collide(b)))
                })
        });
        (!blocked).then_some(tile)
    })
}

pub(super) fn has_floor_ahead(world: &World, grid: Entity, level: i16, from: Vec2, delta: Vec2) -> bool {
    let ahead = from + delta.normalize_or_zero() * 0.45;
    world.get::<MapGrid>(grid).is_some_and(|map| !map.tile(TileCoord::containing(ahead, level)).is_empty())
}
