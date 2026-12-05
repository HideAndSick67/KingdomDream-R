//! Оригинальная структура htnCompound и типизированных задач. Payload оператора и сервиса
//! оставляем неизменным, пока их не прочитает соответствующий исполнитель.

use std::collections::BTreeMap;

use astrocore_data::DataNode;
use astrocore_prototypes::Prototypes;

use crate::entity_effects::{flag, tag, text};

#[derive(Clone, Debug)]
pub struct Primitive {
    pub operator: DataNode,
    pub preconditions: Vec<DataNode>,
    pub services: Vec<DataNode>,
    pub apply_effects_on_startup: bool,
}

#[derive(Clone, Debug)]
pub enum Task {
    Compound(String),
    Primitive(Primitive),
}

#[derive(Clone, Debug)]
pub struct Branch {
    pub preconditions: Vec<DataNode>,
    pub tasks: Vec<Task>,
}

#[derive(Clone, Debug)]
pub struct Compound {
    pub branches: Vec<Branch>,
    pub allow_recursion: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GraphError {
    pub prototype: String,
    pub field: &'static str,
}

#[derive(Default, Debug)]
pub struct Graph {
    pub compounds: BTreeMap<String, Compound>,
}

impl Graph {
    /// Malformed records are reported separately so one bad prototype does not hide other graphs.
    pub fn from_prototypes(prototypes: &Prototypes) -> (Self, Vec<GraphError>) {
        let mut graph = Self::default();
        let mut errors = Vec::new();
        for id in prototypes.ids("htnCompound") {
            if let Some(node) = prototypes.resolved_node("htnCompound", id) {
                if let Err(error) = graph.insert(id, node) {
                    errors.push(error);
                }
            } else {
                errors.push(GraphError { prototype: id.to_owned(), field: "htnCompound" });
            }
        }
        (graph, errors)
    }

    pub fn insert(&mut self, id: &str, node: &DataNode) -> Result<(), GraphError> {
        let error = |field| GraphError { prototype: id.to_owned(), field };
        let mut branches = Vec::new();
        for branch in node.get("branches").and_then(DataNode::as_seq).ok_or_else(|| error("branches"))? {
            let conditions = optional_list(branch, "preconditions").ok_or_else(|| error("preconditions"))?;
            let mut tasks = Vec::new();
            for task in branch.get("tasks").and_then(DataNode::as_seq).ok_or_else(|| error("tasks"))? {
                match tag(task) {
                    "HTNCompoundTask" => {
                        let name = text(task, "task").filter(|name| !name.is_empty()).ok_or_else(|| error("task"))?;
                        tasks.push(Task::Compound(name));
                    }
                    "HTNPrimitiveTask" => {
                        let operator = task.get("operator").filter(|node| !tag(node).is_empty())
                            .cloned().ok_or_else(|| error("operator"))?;
                        tasks.push(Task::Primitive(Primitive {
                            operator,
                            preconditions: optional_list(task, "preconditions").ok_or_else(|| error("preconditions"))?,
                            services: optional_list(task, "services").ok_or_else(|| error("services"))?,
                            apply_effects_on_startup: flag(task, "applyEffectsOnStartup").unwrap_or(true),
                        }));
                    }
                    _ => return Err(error("task tag")),
                }
            }
            branches.push(Branch { preconditions: conditions, tasks });
        }
        self.compounds.insert(id.to_owned(), Compound {
            branches,
            allow_recursion: flag(node, "allowRecursion").unwrap_or(false),
        });
        Ok(())
    }
}

fn optional_list(node: &DataNode, key: &str) -> Option<Vec<DataNode>> {
    match node.get(key) {
        Some(value) => value.as_seq().map(<[DataNode]>::to_vec),
        None => Some(Vec::new()),
    }
}
