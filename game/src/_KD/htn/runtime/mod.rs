//! Content.Server/NPC/HTN/{HTNSystem,HTNPlanState,PrimitiveTasks/HTNOperator}.cs,
//! KingdomDream @ bb84097c31a1bab3c6d1712fb9aab865ca1e56c4.
//! Встраиваемый исполнитель. План и живая доска раздельны, на старте применяются только
//! эффекты этой операции. Utility-сервисы обновляют живую доску при сохранении текущего плана.

mod blackboard;
mod dispatch;
mod escape;
mod idle;
mod melee;
pub mod move_to;
mod server;
mod spin;
mod utility;

pub use server::{blackboard, bind_value};
pub(super) use server::install;

use bevy_ecs::{entity::Entity, world::World};

pub use blackboard::{Blackboard, PreparedRoute, Value};
use blackboard::Effect;
use super::{Plan, Primitive};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum State {
    Moving,
    Finished,
    Failed,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum End {
    Finished,
    Failed,
    Replaced,
}

pub trait OperatorHost {
    fn startup(&mut self, actor: Entity, op: &Primitive, state: &mut Blackboard) -> bool;
    fn update(&mut self, actor: Entity, op: &Primitive, state: &mut Blackboard, dt: f32) -> State;
    fn task_shutdown(&mut self, actor: Entity, op: &Primitive, state: &mut Blackboard, end: End);
    fn plan_shutdown(&mut self, actor: Entity, op: &Primitive, state: &mut Blackboard);
}

/// У хоста есть доступ к миру, но исходный план владеет копией операций, а не ссылкой на YAML.
pub struct Run {
    actor: Entity,
    steps: Vec<Step>,
    index: usize,
    started: bool,
    terminal: Option<End>,
}
struct Step {
    primitive: Primitive,
    effects: Vec<Effect>,
}

impl Run {
    pub fn new(actor: Entity, initial: &Blackboard, plan: Plan<'_, Blackboard>) -> Self {
        let mut before = initial;
        let mut steps = Vec::with_capacity(plan.steps.len());
        for step in &plan.steps {
            steps.push(Step { primitive: step.primitive.clone(), effects: before.effects_to(&step.after) });
            before = &step.after;
        }
        Self { actor, steps, index: 0, started: false, terminal: None }
    }

    pub fn tick(&mut self, host: &mut impl OperatorHost, board: &mut Blackboard, dt: f32) -> Option<End> {
        if self.terminal.is_some() {
            return self.terminal;
        }
        while let Some(step) = self.steps.get(self.index) {
            if !self.started {
                self.started = true;
                if step.primitive.apply_effects_on_startup {
                    board.apply(&step.effects);
                }
                if !host.startup(self.actor, &step.primitive, board) {
                    self.stop(host, board, End::Failed);
                    return self.terminal;
                }
            }
            match host.update(self.actor, &step.primitive, board, dt) {
                State::Moving => return None,
                State::Failed => {
                    self.stop(host, board, End::Failed);
                    return self.terminal;
                }
                State::Finished => {
                    host.task_shutdown(self.actor, &step.primitive, board, End::Finished);
                    self.started = false;
                    self.index += 1;
                }
            }
        }
        self.stop(host, board, End::Finished);
        self.terminal
    }

    pub(super) fn active_services(&self) -> &[astrocore_data::DataNode] {
        if self.started && self.terminal.is_none() {
            &self.steps[self.index].primitive.services
        } else {
            &[]
        }
    }

    pub fn interrupt(&mut self, host: &mut impl OperatorHost, board: &mut Blackboard, end: End) {
        self.stop(host, board, end);
    }

    fn stop(&mut self, host: &mut impl OperatorHost, board: &mut Blackboard, end: End) {
        if self.terminal.is_some() { return; }
        if self.started {
            host.task_shutdown(self.actor, &self.steps[self.index].primitive, board, end);
        }
        // Чистим только запущенное: не трогаем ключи незапущенного MoveTo при отмене плана.
        let count = self.index + self.started as usize;
        for step in &self.steps[..count] {
            host.plan_shutdown(self.actor, &step.primitive, board);
        }
        self.started = false;
        self.terminal = Some(end);
    }

    /// Запуск поддерживаемых серверных операторов.
    pub fn tick_movement(&mut self, world: &mut World, board: &mut Blackboard, dt: f32) -> Option<End> {
        self.tick(&mut dispatch::WorldHost(world), board, dt)
    }

    pub fn interrupt_movement(&mut self, world: &mut World, board: &mut Blackboard) {
        self.interrupt(&mut move_to::Host(world), board, End::Replaced);
    }
}

#[cfg(test)]
mod tests;
