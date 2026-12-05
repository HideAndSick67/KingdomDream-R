//! Семантика простых операторов исходного HTN.

use astrocore_data::parse_yaml;

use super::*;

#[test]
fn wait_counts_down_and_only_keeps_key_when_replaced() {
    let mut world = World::new();
    let mut board = Blackboard::default();
    board.values.insert("Time".into(), Value::Range(0.5));
    let op = Primitive {
        operator: parse_yaml("!type:WaitOperator { key: Time }").unwrap(),
        preconditions: Vec::new(), services: Vec::new(), apply_effects_on_startup: true,
    };
    let actor = Entity::PLACEHOLDER;
    let mut host = WorldHost(&mut world);
    assert_eq!(host.update(actor, &op, &mut board, 0.25), State::Moving);
    host.task_shutdown(actor, &op, &mut board, End::Replaced);
    assert_eq!(board.values.get("Time"), Some(&Value::Range(0.25)));
    assert_eq!(host.update(actor, &op, &mut board, 0.25), State::Finished);
    host.task_shutdown(actor, &op, &mut board, End::Finished);
    assert!(!present(&board, "Time"));
}

#[test]
fn unknown_operator_does_not_become_a_successful_noop() {
    let world = World::new();
    let primitive = Primitive {
        operator: parse_yaml("!type:UnknownOperator {}").unwrap(),
        preconditions: Vec::new(), services: Vec::new(), apply_effects_on_startup: true,
    };
    assert!(Planner(&world, Entity::PLACEHOLDER, &Candidates::default(), GameRng::seeded(0)).plan_operator(&primitive, &Blackboard::default()).is_none());
}
