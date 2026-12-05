//! Content.Server/NPC/HTN/PrimitiveTasks/Operators/{PickRandomRotation,RotateToTarget}Operator.cs,
//! KingdomDream @ bb84097c31a1bab3c6d1712fb9aab865ca1e56c4. IdleSpin выбирает мировой
//! угол и использует общее вращение Astrocore. Нет специального поворота предмета,
//! к которому NPC пристёгнут; исходный IdleSpin и так исключает пристёгнутого.

use astrocore_ecs::GameRng;
use astrocore_math::Angle;
use astrocore_net::Actor;
use bevy_ecs::{entity::Entity, world::World};

use crate::{entity_effects::{field, text}, htn::Primitive, mouse_rotator::try_rotate_to};

use super::{Blackboard, State, Value};

fn target_key(op: &Primitive) -> String {
    text(&op.operator, "targetKey").unwrap_or_else(|| "RotateTarget".to_owned())
}

pub(super) fn pick(op: &Primitive, board: &Blackboard, rng: &mut GameRng) -> Blackboard {
    let mut after = board.clone();
    let rotation = Angle::radians(rng.range_f32(0.0, std::f32::consts::TAU));
    after.values.insert(target_key(op), Value::Rotation(rotation));
    after
}

fn settings(op: &Primitive, board: &Blackboard) -> Option<(Angle, Angle, f32)> {
    let key = target_key(op);
    let goal = match board.values.get(&key) {
        Some(Value::Rotation(angle)) => *angle,
        Some(_) => return None,
        None => astrocore_data::from_node(board.data.get(&key)?).ok()?,
    };
    let speed_key = text(&op.operator, "rotateSpeedKey").unwrap_or_else(|| "RotateSpeed".to_owned());
    let speed = board.number(&speed_key).or_else(|| (speed_key == "RotateSpeed").then_some(f32::MAX))?;
    let tolerance: Angle = field(&op.operator, "tolerance").unwrap_or_else(|| Angle::degrees(1.0));
    if !goal.0.is_finite() || !speed.is_finite() || speed < 0.0
        || !tolerance.0.is_finite() || tolerance.0 < 0.0
    {
        return None;
    }
    Some((goal, tolerance, speed))
}

pub(super) fn can_plan(op: &Primitive, board: &Blackboard) -> bool { settings(op, board).is_some() }

pub(super) fn update(world: &mut World, actor: Entity, op: &Primitive, board: &Blackboard, dt: f32) -> State {
    if world.get::<Actor>(actor).is_some() { return State::Failed; }
    let Some((goal, tolerance, speed)) = settings(op, board) else { return State::Failed };
    if try_rotate_to(world, actor, goal, dt, tolerance, f64::from(speed)) {
        State::Finished
    } else {
        State::Moving
    }
}

pub(super) fn shutdown(op: &Primitive, board: &mut Blackboard) {
    let key = target_key(op);
    board.values.remove(&key);
    board.data.remove(&key);
}

#[cfg(test)]
mod tests {
    use astrocore_data::parse_yaml;

    use super::*;

    fn primitive(yaml: &str) -> Primitive {
        Primitive { operator: parse_yaml(yaml).unwrap(), preconditions: Vec::new(), services: Vec::new(), apply_effects_on_startup: true }
    }

    #[test]
    fn planned_angle_is_used_by_rotate_and_removed_on_shutdown() {
        let choose = primitive("!type:PickRandomRotationOperator { targetKey: Angle }");
        let rotate = primitive("!type:RotateToTargetOperator { targetKey: Angle, tolerance: 2 }");
        let mut board = pick(&choose, &Blackboard::default(), &mut GameRng::seeded(1));
        let (goal, tolerance, speed) = settings(&rotate, &board).unwrap();
        assert!((0.0..std::f32::consts::TAU).contains(&goal.0));
        assert_eq!(tolerance, Angle::degrees(2.0));
        assert_eq!(speed, f32::MAX);
        shutdown(&rotate, &mut board);
        assert!(!can_plan(&rotate, &board));
    }
}
