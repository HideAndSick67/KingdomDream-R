//! Ветки перебираются по порядку исходника. При провале откатываются доска,
//! набранные операции и продолжение составной задачи. Бюджет общий для всех попыток.

use astrocore_data::DataNode;

use super::{Graph, Primitive, RootTask, Task};

pub trait PlanningHost {
    type Blackboard: Clone;

    fn precondition(&mut self, condition: &DataNode, state: &Self::Blackboard) -> bool;

    /// Return the simulated state after the operation. None rejects the branch.
    fn plan_operator(&mut self, primitive: &Primitive, state: &Self::Blackboard) -> Option<Self::Blackboard>;
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PlanError {
    MissingCompound(String),
    BudgetExhausted,
}

#[derive(Debug)]
pub struct PlannedStep<'a, S> {
    pub primitive: &'a Primitive,
    pub after: S,
}

#[derive(Debug)]
pub struct Plan<'a, S> {
    pub steps: Vec<PlannedStep<'a, S>>,
    pub branches: Vec<(String, usize)>,
}

#[derive(Clone, Copy)]
enum Pending<'a> {
    Task(&'a Task),
    Compound(&'a str, usize),
}

struct Choice<'a, S> {
    id: &'a str,
    next: usize,
    continuation: Vec<Pending<'a>>,
    state: S,
    steps: usize,
    branches: usize,
}

fn spend(budget: &mut usize) -> Result<(), PlanError> {
    *budget = budget.checked_sub(1).ok_or(PlanError::BudgetExhausted)?;
    Ok(())
}

pub fn plan<'a, H: PlanningHost>(
    graph: &'a Graph,
    root: &'a RootTask,
    host: &mut H,
    mut state: H::Blackboard,
) -> Result<Option<Plan<'a, H::Blackboard>>, PlanError> {
    let mut pending = vec![Pending::Compound(root.task.as_str(), 0)];
    let mut choices = Vec::<Choice<'a, H::Blackboard>>::new();
    let mut plan = Plan { steps: Vec::new(), branches: Vec::new() };
    let mut budget = root.maximum_tasks.min(10_000);
    let mut failed = false;
    loop {
        if failed {
            let Some(choice) = choices.pop() else { return Ok(None) };
            state = choice.state;
            plan.steps.truncate(choice.steps);
            plan.branches.truncate(choice.branches);
            pending = choice.continuation;
            pending.push(Pending::Compound(choice.id, choice.next));
            failed = false;
        }
        let Some(task) = pending.pop() else {
            return Ok((!plan.steps.is_empty()).then_some(plan));
        };
        spend(&mut budget)?;
        let (id, from) = match task {
            Pending::Task(Task::Compound(id)) => (id.as_str(), 0),
            Pending::Compound(id, from) => (id, from),
            Pending::Task(Task::Primitive(primitive)) => {
                if primitive.preconditions.iter().all(|check| host.precondition(check, &state))
                    && let Some(after) = host.plan_operator(primitive, &state)
                {
                    state = after.clone();
                    plan.steps.push(PlannedStep { primitive, after });
                } else {
                    failed = true;
                }
                continue;
            }
        };

        let compound = graph.compounds.get(id).ok_or_else(|| PlanError::MissingCompound(id.to_owned()))?;
        let mut selected = None;
        for (index, branch) in compound.branches.iter().enumerate().skip(from) {
            spend(&mut budget)?;
            if branch.preconditions.iter().all(|check| host.precondition(check, &state)) {
                selected = Some((index, branch));
                break;
            }
        }
        let Some((index, branch)) = selected else {
            failed = true;
            continue;
        };
        if index + 1 < compound.branches.len() {
            choices.push(Choice {
                id,
                next: index + 1,
                continuation: pending.clone(),
                state: state.clone(),
                steps: plan.steps.len(),
                branches: plan.branches.len(),
            });
        }
        plan.branches.push((id.to_owned(), index));
        pending.extend(branch.tasks.iter().rev().map(Pending::Task));
    }
}

#[cfg(test)]
mod tests;
