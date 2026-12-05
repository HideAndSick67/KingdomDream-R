//! Content.Server/NPC/HTN/{HTNComponent,HTNCompoundPrototype,HTNBranch,HTNPlanJob}.cs,
//! KingdomDream @ bb84097c31a1bab3c6d1712fb9aab865ca1e56c4.
//! Чтение исходного YAML, планирование и запуск отдельных операторов. Сервер запускает поддержанные операции по исходному графу.
//! Нет пока: полной боевой ветки, Utility и всех операторов.

mod graph;
pub mod nav;
mod planner;
pub mod runtime;
pub mod steering;

pub use graph::{Branch, Compound, Graph, GraphError, Primitive, Task};
pub use planner::{Plan, PlanError, PlannedStep, PlanningHost, plan};

use std::collections::BTreeMap;

use astrocore_data::DataNode;
use astrocore_ecs::RegistryWorldExt;
use bevy_ecs::{component::Component, world::World};
use serde::{Deserialize, Serialize};

fn yes() -> bool { true }
fn maximum_tasks() -> usize { 1000 }
fn plan_cooldown() -> f32 { 0.45 }

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RootTask {
    pub task: String,
    #[serde(default = "maximum_tasks")]
    pub maximum_tasks: usize,
}

#[derive(Clone, Debug, Component, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Htn {
    pub root_task: RootTask,
    #[serde(default)]
    pub blackboard: BTreeMap<String, DataNode>,
    #[serde(default = "yes")]
    pub check_services: bool,
    #[serde(default = "plan_cooldown")]
    pub plan_cooldown: f32,
    #[serde(default = "yes")]
    pub constantly_replan: bool,
    #[serde(default = "yes")]
    pub enabled: bool,
}

pub(crate) fn install(world: &mut World, side: crate::Side) {
    world.register_data_component_as::<Htn>("HTN");
    if side.is_server() {
        steering::install(world);
        runtime::install(world);
    }
}
