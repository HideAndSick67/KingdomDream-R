//! Адаптер карты: пустая клетка не проходится. Стационарные твёрдые фикстуры учитываются
//! с маской самого NPC. Динамические сущности и тела не своего грида обходятся будущим steering.

use std::collections::HashMap;

use astrocore_map::{InContainer, MapCoordinates, MapGrid, TileCoord, Transform, TransformWorldExt};
use astrocore_physics::{BodyType, Fixture, Fixtures, Physics, PhysicsWorldExt, Pose, collide};
use bevy_ecs::{entity::Entity, world::World};

use super::{Options, Route, SearchError, search};

fn blocked(world: &World, grid: Entity, actor: Entity, level: i16, pose: &Pose, body: &[&Fixture]) -> bool {
    body.iter().any(|fixture| {
        let shape = fixture.shape.at(pose);
        world.entities_intersecting(grid, level, shape.aabb()).into_iter().any(|entity| {
            if entity == actor || entity == grid || world.get::<InContainer>(entity).is_some()
                || !world.get::<Physics>(entity).is_some_and(|physics| physics.can_collide && physics.body_type == BodyType::Static)
            {
                return false;
            }
            let (Some(other), Some(transform)) = (world.get::<Fixtures>(entity), world.get::<Transform>(entity)) else {
                return false;
            };
            if world.parent(entity) != Some(grid) || transform.level() != level {
                return false;
            }
            let position = Pose { position: transform.local_position(), rotation: transform.local_rotation() };
            other.fixtures.values().any(|obstacle| {
                obstacle.hard && fixture.should_collide(obstacle)
                    && collide(&shape, &obstacle.shape.at(&position)).is_some()
            })
        })
    })
}

pub fn route_for_actor(world: &World, actor: Entity, goal: MapCoordinates, options: Options) -> Result<Route, SearchError> {
    let start = world.map_coordinates(actor).ok_or(SearchError::InvalidEndpoint)?;
    if start.map != goal.map || start.z != goal.z {
        return Err(SearchError::DifferentLevel);
    }
    if !goal.position.is_finite() || !start.position.is_finite()
        || world.get::<InContainer>(actor).is_some()
    {
        return Err(SearchError::InvalidEndpoint);
    }
    let transform = world.get::<Transform>(actor).ok_or(SearchError::InvalidEndpoint)?;
    let grid = transform.grid().ok_or(SearchError::InvalidEndpoint)?;
    let grid_pose = world.world_transform(grid).ok_or(SearchError::InvalidEndpoint)?;
    let grid_map = world.get::<MapGrid>(grid).ok_or(SearchError::InvalidEndpoint)?;
    let level = start.z.checked_sub(grid_pose.level).ok_or(SearchError::InvalidEndpoint)?;
    let start_cell = TileCoord::containing(grid_pose.to_local(start.position), level);
    let goal_cell = TileCoord::containing(grid_pose.to_local(goal.position), level);
    if grid_map.tile(start_cell).is_empty() || (options.arrival_radius == 0.0 && grid_map.tile(goal_cell).is_empty()) {
        return Err(SearchError::InvalidEndpoint);
    }
    let body: Vec<_> = world.get::<Fixtures>(actor).ok_or(SearchError::InvalidEndpoint)?
        .fixtures.values().filter(|fixture| fixture.hard).collect();
    if body.is_empty() {
        return Err(SearchError::InvalidEndpoint);
    }
    let rotation = world.world_transform(actor).ok_or(SearchError::InvalidEndpoint)?.rotation - grid_pose.rotation;
    let mut cells = HashMap::new();
    let mut edges = HashMap::new();
    search(start_cell, goal_cell, options, |from, to| {
        let standable = *cells.entry(to).or_insert_with(|| !grid_map.tile(to).is_empty()
            && !blocked(world, grid, actor, level, &Pose { position: to.center(), rotation }, &body));
        if !standable {
            return false;
        }
        *edges.entry((from, to)).or_insert_with(|| {
            let from = if from == start_cell { grid_pose.to_local(start.position) } else { from.center() };
            let to = to.center();
            // Промежуточные позы учитывают тонкие препятствия на границе клеток.
            [0.25, 0.5, 0.75].into_iter().all(|t| !blocked(world, grid, actor, level,
                &Pose { position: from + (to - from) * t, rotation }, &body))
        })
    })
}
