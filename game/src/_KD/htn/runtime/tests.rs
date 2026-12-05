//! Порядок вызовов, живые ключи и отложенная очистка завершённого шага.

use astrocore_data::parse_yaml;
use crate::entity_effects::tag;
use crate::htn::PlannedStep;

use super::*;

fn primitive(name: &str, apply_effects_on_startup: bool) -> Primitive {
    Primitive {
        operator: parse_yaml(&format!("!type:{name} {{}}")).unwrap(),
        preconditions: Vec::new(),
        services: Vec::new(),
        apply_effects_on_startup,
    }
}

#[derive(Default)]
struct Host {
    calls: Vec<String>,
    finish_second: bool,
}

impl OperatorHost for Host {
    fn startup(&mut self, _: Entity, step: &Primitive, board: &mut Blackboard) -> bool {
        let name = tag(&step.operator);
        self.calls.push(format!("{name}.start"));
        if name == "Move" {
            board.values.insert("shared".into(), Value::Range(11.0));
        }
        true
    }

    fn update(&mut self, _: Entity, step: &Primitive, _: &mut Blackboard, _: f32) -> State {
        if tag(&step.operator) == "Move" || self.finish_second { State::Finished } else { State::Moving }
    }

    fn task_shutdown(&mut self, _: Entity, step: &Primitive, _: &mut Blackboard, _: End) {
        self.calls.push(format!("{}.task_end", tag(&step.operator)));
    }

    fn plan_shutdown(&mut self, _: Entity, step: &Primitive, _: &mut Blackboard) {
        self.calls.push(format!("{}.plan_end", tag(&step.operator)));
    }
}

#[test]
fn next_task_starts_before_plan_cleanup_and_keeps_live_board_entries() {
    let move_op = primitive("Move", true);
    let attack = primitive("Attack", true);
    let initial = Blackboard::default();
    let mut after_move = initial.clone();
    after_move.values.insert("shared".into(), Value::Range(1.0));
    let mut after_attack = after_move.clone();
    after_attack.values.insert("other".into(), Value::Range(2.0));
    let plan = Plan { branches: Vec::new(), steps: vec![
        PlannedStep { primitive: &move_op, after: after_move },
        PlannedStep { primitive: &attack, after: after_attack },
    ] };
    let mut run = Run::new(Entity::PLACEHOLDER, &initial, plan);
    let mut host = Host::default();
    let mut live = initial;
    assert_eq!(run.tick(&mut host, &mut live, 0.01), None);
    assert_eq!(host.calls, ["Move.start", "Move.task_end", "Attack.start"]);
    assert_eq!(live.values.get("shared"), Some(&Value::Range(11.0)));
    assert_eq!(live.values.get("other"), Some(&Value::Range(2.0)));
    host.finish_second = true;
    assert_eq!(run.tick(&mut host, &mut live, 0.01), Some(End::Finished));
    assert_eq!(&host.calls[3..], ["Attack.task_end", "Move.plan_end", "Attack.plan_end"]);
}

#[test]
fn interruption_does_not_start_or_clean_unreached_tasks() {
    let attack = primitive("Attack", false);
    let mut board = Blackboard::default();
    let mut after = board.clone();
    after.values.insert("ignored".into(), Value::Range(2.0));
    let plan = Plan { branches: Vec::new(), steps: vec![
        PlannedStep { primitive: &attack, after },
        PlannedStep { primitive: &attack, after: board.clone() },
    ] };
    let mut run = Run::new(Entity::PLACEHOLDER, &board, plan);
    let mut host = Host::default();
    assert_eq!(run.tick(&mut host, &mut board, 0.01), None);
    assert!(!board.values.contains_key("ignored"));
    run.interrupt(&mut host, &mut board, End::Replaced);
    assert_eq!(run.tick(&mut host, &mut board, 0.01), Some(End::Replaced));
    assert_eq!(host.calls, ["Attack.start", "Attack.task_end", "Attack.plan_end"]);
}
