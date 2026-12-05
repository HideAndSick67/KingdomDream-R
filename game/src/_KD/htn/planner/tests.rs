//! Вложенный откат, продолжение родителя и ограничение циклов.

use astrocore_data::parse_yaml;
use crate::entity_effects::tag;
use super::*;

struct Host;

impl PlanningHost for Host {
    type Blackboard = u32;

    fn precondition(&mut self, _: &DataNode, _: &u32) -> bool {
        true
    }

    fn plan_operator(&mut self, primitive: &Primitive, state: &u32) -> Option<u32> {
        match tag(&primitive.operator) {
            "Increment" => Some(*state + 1),
            "Fail" => None,
            "NeedsZero" if *state == 0 => Some(100),
            _ => None,
        }
    }
}

#[test]
fn failed_nested_branch_rewinds_and_keeps_the_parent_continuation() {
    let mut graph = Graph::default();
    graph.insert("Root", &parse_yaml(r#"
branches:
- tasks:
  - !type:HTNCompoundTask { task: Choice }
  - !type:HTNPrimitiveTask
    operator: !type:Increment {}
"#).unwrap()).unwrap();
    graph.insert("Choice", &parse_yaml(r#"
branches:
- tasks:
  - !type:HTNPrimitiveTask
    operator: !type:Increment {}
  - !type:HTNPrimitiveTask
    operator: !type:Fail {}
- tasks:
  - !type:HTNPrimitiveTask
    operator: !type:NeedsZero {}
"#).unwrap()).unwrap();
    let root = RootTask { task: "Root".into(), maximum_tasks: 100 };
    let plan = plan(&graph, &root, &mut Host, 0).unwrap().unwrap();
    assert_eq!(plan.branches, vec![("Root".to_owned(), 0), ("Choice".to_owned(), 1)]);
    assert_eq!(plan.steps.iter().map(|step| step.after).collect::<Vec<_>>(), [100, 101]);
}

#[test]
fn recursion_obeys_the_total_planning_budget() {
    let mut graph = Graph::default();
    graph.insert("Loop", &parse_yaml(r#"
allowRecursion: true
branches:
- tasks:
  - !type:HTNCompoundTask { task: Loop }
"#).unwrap()).unwrap();
    let root = RootTask { task: "Loop".into(), maximum_tasks: 10 };
    assert!(matches!(plan(&graph, &root, &mut Host, 0), Err(PlanError::BudgetExhausted)));
}
