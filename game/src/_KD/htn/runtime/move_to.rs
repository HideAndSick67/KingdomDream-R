//! Content.Server/NPC/HTN/PrimitiveTasks/Operators/MoveToOperator.cs,
//! KingdomDream @ bb84097c31a1bab3c6d1712fb9aab865ca1e56c4.
//! Bindings, маршрут из планирования, раздельное завершение шага/плана. Нет пока:
//! остановки по LOS, преследования движущейся цели и путей вне одного грида/этажа.

use astrocore_data::DataNode;
use astrocore_map::{MapCoordinates, Transform, TransformWorldExt};
use astrocore_physics::Physics;
use bevy_ecs::{entity::Entity, world::World};

use crate::entity_effects::{flag, tag, text};
use crate::htn::{Primitive, nav::{Options, route_for_actor}, steering};

use super::{Blackboard, End, OperatorHost, PreparedRoute, State, Value};

const OWNER_COORDINATES: &str = "OwnerCoordinates";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Shutdown { Task, Plan, Both }

struct Config {
    target: String,
    range: String,
    path: String,
    pathfind_in_planning: bool,
    remove_key: bool,
    shutdown: Shutdown,
}

impl Config {
    fn read(node: &DataNode) -> Option<Self> {
        if tag(node) != "MoveToOperator" || flag(node, "stopOnLineOfSight") == Some(true) {
            return None;
        }
        let state = text(node, "shutdownState").unwrap_or_else(|| "TaskFinished".to_owned());
        let mut task = false;
        let mut plan = false;
        for part in state.split(',').map(str::trim) {
            match part {
                "TaskFinished" => task = true,
                "PlanFinished" => plan = true,
                _ => return None,
            }
        }
        let shutdown = match (task, plan) {
            (true, true) => Shutdown::Both,
            (true, false) => Shutdown::Task,
            (false, true) => Shutdown::Plan,
            (false, false) => return None,
        };
        Some(Self {
            target: text(node, "targetKey").unwrap_or_else(|| "TargetCoordinates".to_owned()),
            range: text(node, "rangeKey").unwrap_or_else(|| "MovementRange".to_owned()),
            path: text(node, "pathfindKey").unwrap_or_else(|| "MovementPathfind".to_owned()),
            pathfind_in_planning: flag(node, "pathfindInPlanning").unwrap_or(true),
            remove_key: flag(node, "removeKeyOnFinish").unwrap_or(true),
            shutdown,
        })
    }

    fn target(&self, world: &World, board: &Blackboard) -> Option<MapCoordinates> {
        match board.values.get(&self.target)? {
            Value::Coordinates(at) => Some(*at),
            Value::ParentCoordinates(at) => world.to_map_coordinates(*at),
            _ => None,
        }
    }

    fn range(&self, board: &Blackboard) -> Option<f32> {
        let range = if let Some(value) = board.values.get(&self.range) {
            let Value::Range(range) = value else { return None };
            *range
        } else if let Some(node) = board.data.get(&self.range) {
            node.as_str()?.parse().ok()?
        } else {
            match self.range.as_str() {
                "MovementRange" => 1.5,
                "MovementRangeClose" => 0.2,
                "MeleeRange" => 1.0,
                _ => 0.0,
            }
        };
        (range.is_finite() && range >= 0.0).then_some(range)
    }
}

pub fn plan(world: &World, actor: Entity, primitive: &Primitive, board: &Blackboard) -> Option<Blackboard> {
    let config = Config::read(&primitive.operator)?;
    world.get::<Physics>(actor)?;
    let grid = world.get::<Transform>(actor)?.grid()?;
    let origin = world.map_coordinates(actor)?;
    let target = config.target(world, board)?;
    let simulated = match board.values.get(OWNER_COORDINATES) {
        Some(Value::Coordinates(at)) => *at,
        _ => origin,
    };
    if simulated.map != target.map || simulated.z != target.z || !target.position.is_finite() {
        return None;
    }
    let range = config.range(board)?;
    let mut after = board.clone();
    let reusable = matches!(board.values.get(&config.path), Some(Value::Route(path))
        if path.origin == origin && path.goal == target && path.grid == grid
            && (path.range == 0.0 || path.range == range));
    if config.pathfind_in_planning || !reusable {
        after.values.remove(&config.path);
    }
    if simulated.in_range(&target, range) {
        after.values.insert(OWNER_COORDINATES.to_owned(), Value::Coordinates(simulated));
    } else {
        if config.pathfind_in_planning {
            // Серверная навигация пока строит путь от физической позиции, не симулированной.
            if simulated != origin { return None; }
            let route = route_for_actor(world, actor, target, Options { arrival_radius: range, ..Options::default() }).ok()?;
            after.values.insert(config.path, Value::Route(PreparedRoute { origin, goal: target, grid, range, route }));
        }
        after.values.insert(OWNER_COORDINATES.to_owned(), Value::Coordinates(target));
    }
    Some(after)
}

fn cleanup(world: &mut World, actor: Entity, config: &Config, board: &mut Blackboard) {
    board.values.remove(&config.path);
    if config.remove_key {
        board.values.remove(&config.target);
    }
    steering::cancel(world, actor);
}

pub(super) struct Host<'w>(pub &'w mut World);

impl OperatorHost for Host<'_> {
    fn startup(&mut self, actor: Entity, op: &Primitive, board: &mut Blackboard) -> bool {
        let Some(config) = Config::read(&op.operator) else { return false };
        board.values.remove(OWNER_COORDINATES);
        let Some((target, range)) = config.target(self.0, board).zip(config.range(board)) else { return false };
        let origin = self.0.map_coordinates(actor);
        let grid = self.0.get::<Transform>(actor).and_then(Transform::grid);
        let route = match board.values.get(&config.path) {
            Some(Value::Route(route)) if Some(route.origin) == origin && Some(route.grid) == grid
                && route.goal == target && (route.range == 0.0 || route.range == range) => Some(route.route.clone()),
            _ => None,
        };
        steering::start_with_route(self.0, actor, target, Options { arrival_radius: range, ..Options::default() }, route).is_ok()
    }

    fn update(&mut self, actor: Entity, op: &Primitive, _: &mut Blackboard, _: f32) -> State {
        let Some(config) = Config::read(&op.operator) else { return State::Failed };
        match steering::status(self.0, actor) {
            Some(steering::Status::Moving) if config.shutdown == Shutdown::Plan => State::Finished,
            Some(steering::Status::Moving) => State::Moving,
            Some(steering::Status::InRange) => State::Finished,
            _ => State::Failed,
        }
    }

    fn task_shutdown(&mut self, actor: Entity, op: &Primitive, board: &mut Blackboard, _: End) {
        if let Some(config) = Config::read(&op.operator) && config.shutdown != Shutdown::Plan {
            cleanup(self.0, actor, &config, board);
        }
    }

    fn plan_shutdown(&mut self, actor: Entity, op: &Primitive, board: &mut Blackboard) {
        if let Some(config) = Config::read(&op.operator) && config.shutdown != Shutdown::Task {
            cleanup(self.0, actor, &config, board);
        }
    }
}
