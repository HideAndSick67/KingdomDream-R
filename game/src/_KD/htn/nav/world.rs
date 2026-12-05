//! Адаптер карты: пустая клетка не проходится. Стационарные твёрдые фикстуры учитываются
//! с маской самого NPC. Динамические сущности и тела не своего грида обходятся будущим steering.

use std::collections::HashMap;

use astrocore_ecs::GameRng;
use astrocore_map::{WorldTransform, InContainer, MapCoordinates, MapGrid, TileCoord, Transform, TransformWorldExt};
use astrocore_physics::{BodyType, Fixture, Fixtures, Physics, PhysicsWorldExt, Pose, collide};
use bevy_ecs::{entity::Entity, world::World};

use super::{Options, Route, SearchError, random, search};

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

struct WalkGrid {
    start: MapCoordinates,
    grid: Entity,
    pose: WorldTransform,
    tile: TileCoord,
}

fn with_edges<T>(
    world: &World, actor: Entity,
    navigate: impl FnOnce(&WalkGrid, &MapGrid, &mut dyn FnMut(TileCoord, TileCoord) -> bool) -> Result<T, SearchError>,
) -> Result<T, SearchError> {
    let start = world.map_coordinates(actor).ok_or(SearchError::InvalidEndpoint)?;
    if !start.position.is_finite() || world.get::<InContainer>(actor).is_some() {
        return Err(SearchError::InvalidEndpoint);
    }
    let grid = world.get::<Transform>(actor).and_then(Transform::grid).ok_or(SearchError::InvalidEndpoint)?;
    let pose = world.world_transform(grid).ok_or(SearchError::InvalidEndpoint)?;
    let map = world.get::<MapGrid>(grid).ok_or(SearchError::InvalidEndpoint)?;
    let level = start.z.checked_sub(pose.level).ok_or(SearchError::InvalidEndpoint)?;
    let local = pose.to_local(start.position);
    let tile = TileCoord::containing(local, level);
    let body: Vec<_> = world.get::<Fixtures>(actor).ok_or(SearchError::InvalidEndpoint)?
        .fixtures.values().filter(|fixture| fixture.hard).collect();
    if body.is_empty() || map.tile(tile).is_empty() { return Err(SearchError::InvalidEndpoint); }
    let rotation = world.world_transform(actor).ok_or(SearchError::InvalidEndpoint)?.rotation - pose.rotation;
    let mut cells = HashMap::new();
    let mut edges = HashMap::new();
    let mut crosses = |from: TileCoord, to: TileCoord| {
        let standable = *cells.entry(to).or_insert_with(|| !map.tile(to).is_empty()
            && !blocked(world, grid, actor, level, &Pose { position: to.center(), rotation }, &body));
        if !standable { return false; }
        *edges.entry((from, to)).or_insert_with(|| {
            let from = if from == tile { local } else { from.center() };
            let to = to.center();
            [0.25, 0.5, 0.75].into_iter().all(|t| !blocked(world, grid, actor, level,
                &Pose { position: from + (to - from) * t, rotation }, &body))
        })
    };
    navigate(&WalkGrid { start, grid, pose, tile }, map, &mut crosses)
}

pub fn route_for_actor(world: &World, actor: Entity, goal: MapCoordinates, options: Options) -> Result<Route, SearchError> {
    with_edges(world, actor, |walk, map, crosses| {
        if walk.start.map != goal.map || walk.start.z != goal.z { return Err(SearchError::DifferentLevel); }
        if !goal.position.is_finite() { return Err(SearchError::InvalidEndpoint); }
        let end = TileCoord::containing(walk.pose.to_local(goal.position), walk.tile.z);
        if options.arrival_radius == 0.0 && map.tile(end).is_empty() { return Err(SearchError::InvalidEndpoint); }
        search(walk.tile, end, options, crosses)
    })
}

pub(in crate::htn) fn random_route(
    world: &World, actor: Entity, range: f32, rng: &mut GameRng,
) -> Result<(MapCoordinates, MapCoordinates, Entity, Route), SearchError> {
    with_edges(world, actor, |walk, _, crosses| {
        let (tile, route) = random::reachable(walk.tile, range, rng, crosses)?;
        let goal = if tile == walk.tile { walk.start } else {
            MapCoordinates::on_level(walk.start.map, walk.pose.to_world(tile.center()), walk.start.z)
        };
        Ok((walk.start, goal, walk.grid, route))
    })
}
