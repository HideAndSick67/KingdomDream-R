//! Поиск тех, на кого упали: CEZLevelDamageSystem.cs, KingdomDream
//! @ bb84097c31a1bab3c6d1712fb9aab865ca1e56c4. Широкая фаза Astrocore
//! разделена по корням, поэтому отдельно опрашиваются карта и её гриды.
//! Нет пока: общий поиск нефизических незакреплённых сущностей.

use std::collections::BTreeSet;

use astrocore_map::{ContainerWorldExt, Map, MapGrid, MapWorldExt, TileCoord, TransformWorldExt};
use astrocore_math::{Box2, Vec2};
use astrocore_physics::PhysicsWorldExt;
use bevy_ecs::{entity::Entity, world::World};

const RADIUS: f32 = 0.25;

pub(super) fn around(world: &World, faller: Entity) -> BTreeSet<Entity> {
    let (Some(position), Some(map)) = (
        world.map_coordinates(faller),
        world.map_coordinates(faller).and_then(|at| world.map_entity(at.map)),
    ) else {
        return BTreeSet::new();
    };
    let Some(map_data) = world.get::<Map>(map) else {
        return BTreeSet::new();
    };
    let mut targets = BTreeSet::new();
    for root in std::iter::once(map).chain(map_data.grids().iter().copied()) {
        let Some(pose) = world.world_transform(root) else {
            continue;
        };
        let Some(level) = position.z.checked_sub(pose.level) else {
            continue;
        };
        let center = pose.to_local(position.position);
        let radius = Vec2::splat(RADIUS);
        targets.extend(world.entities_intersecting(
            root,
            level,
            Box2::from_corners(center - radius, center + radius),
        ));
        if let Some(grid) = world.get::<MapGrid>(root) {
            let min = TileCoord::containing(center - radius, level);
            let max = TileCoord::containing(center + radius, level);
            for x in min.x..=max.x {
                for y in min.y..=max.y {
                    for &target in grid.anchored_at(TileCoord::new(x, y, level)) {
                        if world.map_coordinates(target).is_some_and(|at| {
                            at.position.distance_squared(position.position) <= RADIUS * RADIUS
                        }) {
                            targets.insert(target);
                        }
                    }
                }
            }
        }
    }
    targets.retain(|target| {
        *target != faller
            && world.get::<Map>(*target).is_none()
            && world.get::<MapGrid>(*target).is_none()
            && world.containing_container(*target).is_none()
            && world
                .map_coordinates(*target)
                .is_some_and(|at| at.map == position.map && at.z == position.z)
    });
    targets
}
