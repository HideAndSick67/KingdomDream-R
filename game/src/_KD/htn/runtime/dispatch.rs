//! Content.Server/NPC/HTN/{Preconditions/Key*ExistsPrecondition,PrimitiveTasks/Operators/{WaitOperator,NoOperator}}.cs,
//! KingdomDream @ bb84097c31a1bab3c6d1712fb9aab865ca1e56c4. Неизвестные обработчики
//! отклоняют подветку, а не превращаются в успешное пустое действие.

use astrocore_data::DataNode;
use astrocore_ecs::GameRng;
use astrocore_map::TransformWorldExt;
use bevy_ecs::{entity::Entity, world::World};

use crate::entity_effects::{tag, text};
use crate::htn::{PlanningHost, Primitive, steering::juke};

use super::{Blackboard, End, OperatorHost, State, Value, escape, idle, melee, move_to, spin, utility::{self, Candidates}};

pub(super) struct Planner<'w>(pub &'w World, pub Entity, pub &'w Candidates, pub GameRng);

fn present(board: &Blackboard, key: &str) -> bool {
    board.values.contains_key(key) || board.data.contains_key(key)
}

impl PlanningHost for Planner<'_> {
    type Blackboard = Blackboard;

    fn precondition(&mut self, condition: &DataNode, board: &Blackboard) -> bool {
        match tag(condition) {
            "KeyExistsPrecondition" => text(condition, "key").is_some_and(|key| present(board, &key)),
            "KeyNotExistsPrecondition" => text(condition, "key").is_some_and(|key| !present(board, &key)),
            "TargetInRangePrecondition" => target_in_range(self.0, self.1, condition, board),
            _ => escape::precondition(self.0, self.1, condition).unwrap_or(false),
        }
    }

    fn plan_operator(&mut self, primitive: &Primitive, board: &Blackboard) -> Option<Blackboard> {
        match tag(&primitive.operator) {
            "MoveToOperator" => move_to::plan(self.0, self.1, primitive, board),
            "UtilityOperator" => utility::plan(self.0, self.2, self.1, primitive, board),
            "MeleeOperator" => melee::plan(self.0, primitive, board),
            "UnbuckleOperator" | "UnPullOperator" | "ContainerOperator" | "EscapeOperator" =>
                escape::plan(self.0, self.1, primitive, board),
            "WaitOperator" if text(&primitive.operator, "key").is_some() => Some(board.clone()),
            "JukeOperator" if juke::config(&primitive.operator).is_some() => Some(board.clone()),
            "PickAccessibleOperator" => idle::pick(self.0, self.1, primitive, board, &mut self.3),
            "RandomOperator" => idle::random(primitive, board, &mut self.3),
            "PickRandomRotationOperator" => Some(spin::pick(primitive, board, &mut self.3)),
            "RotateToTargetOperator" if spin::can_plan(primitive, board) => Some(board.clone()),
            "NoOperator" => Some(board.clone()),
            _ => None,
        }
    }
}

fn target_in_range(world: &World, actor: Entity, condition: &DataNode, board: &Blackboard) -> bool {
    let Some(key) = text(condition, "targetKey") else { return false };
    let Some(Value::Entity(target)) = board.values.get(&key) else { return false };
    let Some(to) = world.map_coordinates(*target) else { return false };
    let from = match board.values.get("OwnerCoordinates") {
        Some(Value::Coordinates(at)) => Some(*at),
        Some(Value::ParentCoordinates(at)) => world.to_map_coordinates(*at),
        Some(_) => None,
        None => world.map_coordinates(actor),
    };
    let Some(key) = text(condition, "rangeKey") else { return false };
    let range = board.number(&key).unwrap_or(match key.as_str() {
        "MovementRange" => 1.5, "MovementRangeClose" => 0.2, "MeleeRange" => 1.0, _ => 0.0,
    });
    range.is_finite() && range >= 0.0 && from.is_some_and(|from| from.in_range(&to, range))
}

pub(super) struct WorldHost<'w>(pub &'w mut World);

fn wait(board: &mut Blackboard, key: String, dt: f32) -> State {
    let time = match board.values.get(&key) {
        Some(Value::Range(time)) => Some(*time),
        Some(_) => None,
        None => board.data.get(&key).and_then(DataNode::as_str).and_then(|time| time.parse::<f32>().ok()),
    };
    let Some(time) = time.filter(|time| time.is_finite()) else { return State::Finished };
    let next = time - dt;
    board.values.insert(key, Value::Range(next));
    if next <= 0.0 { State::Finished } else { State::Moving }
}

impl OperatorHost for WorldHost<'_> {
    fn startup(&mut self, actor: Entity, op: &Primitive, board: &mut Blackboard) -> bool {
        match tag(&op.operator) {
            "MoveToOperator" => move_to::Host(&mut *self.0).startup(actor, op, board),
            "MeleeOperator" => melee::startup(self.0, actor, op, board),
            "UnbuckleOperator" | "UnPullOperator" | "ContainerOperator" | "EscapeOperator" =>
                escape::startup(self.0, actor, op, board),
            "WaitOperator" => text(&op.operator, "key").is_some(),
            "JukeOperator" => juke::start(self.0, actor, &op.operator),
            "NoOperator" | "UtilityOperator" | "PickAccessibleOperator" | "RandomOperator"
                | "PickRandomRotationOperator" | "RotateToTargetOperator" => true,
            _ => false,
        }
    }

    fn update(&mut self, actor: Entity, op: &Primitive, board: &mut Blackboard, dt: f32) -> State {
        match tag(&op.operator) {
            "MoveToOperator" => move_to::Host(&mut *self.0).update(actor, op, board, dt),
            "MeleeOperator" => melee::update_step(self.0, actor, op, board),
            "EscapeOperator" => escape::update(self.0, actor, op, board),
            "UnbuckleOperator" | "UnPullOperator" | "ContainerOperator" => State::Finished,
            "WaitOperator" => text(&op.operator, "key").map_or(State::Failed, |key| wait(board, key, dt)),
            "RotateToTargetOperator" => spin::update(self.0, actor, op, board, dt),
            "JukeOperator" | "NoOperator" | "UtilityOperator" | "PickAccessibleOperator"
                | "RandomOperator" | "PickRandomRotationOperator" => State::Finished,
            _ => State::Failed,
        }
    }

    fn task_shutdown(&mut self, actor: Entity, op: &Primitive, board: &mut Blackboard, end: End) {
        match tag(&op.operator) {
            "MoveToOperator" => move_to::Host(&mut *self.0).task_shutdown(actor, op, board, end),
            "MeleeOperator" => melee::shutdown(self.0, actor, op, board),
            "EscapeOperator" => escape::shutdown(self.0, actor, op, board),
            "JukeOperator" => juke::shutdown(self.0, actor, &op.operator, false),
            "RotateToTargetOperator" => spin::shutdown(op, board),
            "WaitOperator" if end != End::Replaced => {
                if let Some(key) = text(&op.operator, "key") {
                    board.values.remove(&key);
                    board.data.remove(&key);
                }
            }
            _ => {}
        }
    }

    fn plan_shutdown(&mut self, actor: Entity, op: &Primitive, board: &mut Blackboard) {
        match tag(&op.operator) {
            "MoveToOperator" => move_to::Host(&mut *self.0).plan_shutdown(actor, op, board),
            "JukeOperator" => juke::shutdown(self.0, actor, &op.operator, true),
            "EscapeOperator" => escape::shutdown(self.0, actor, op, board),
            _ => {}
        }
    }
}

#[cfg(test)]
#[path = "dispatch_tests.rs"]
mod tests;
