//! Content.Server/NPC/HTN/HTNSystem.cs и HTNComponent.cs,
//! KingdomDream @ bb84097c31a1bab3c6d1712fb9aab865ca1e56c4. Цикл планирования и исполнения,
//! отсев ручного управления и замена плана по приоритету, как в HTNSystem. Планирование
//! синхронное с квотой на кадр. Нет пока: job scheduler Robust, точного цикла сна/PVS и Utility.

use std::collections::HashMap;

use astrocore_ecs::{EventWorldExt, GameRng, GameTime, GameWorldExt, Paused, Update};
use astrocore_net::{Actor, PlayerAttached};
use astrocore_prototypes::Prototypes;
use bevy_ecs::{
    change_detection::DetectChanges, entity::Entity, resource::Resource,
    schedule::IntoScheduleConfigs, world::World,
};

use crate::htn::{Graph, Htn, plan, steering};
use crate::mobs::{MobState, MobStateComponent};

use super::{Blackboard, End, Run, Value, dispatch::{Planner, WorldHost}, utility::{Candidates, service}, melee};

const PLANS_PER_FRAME: usize = 2;
const MIN_COOLDOWN: f32 = 0.05;
const DEFAULT_COOLDOWN: f32 = 0.45;

struct Agent {
    root: String,
    board: Blackboard,
    remaining: f32,
    branches: Vec<(String, usize)>,
    run: Option<Run>,
}

impl Agent {
    fn new(htn: &Htn) -> Self {
        Self {
            root: htn.root_task.task.clone(),
            board: Blackboard { data: htn.blackboard.clone(), ..Blackboard::default() },
            remaining: 0.0,
            branches: Vec::new(),
            run: None,
        }
    }

    fn stop(&mut self, world: &mut World, end: End) {
        if let Some(mut run) = self.run.take() {
            run.interrupt(&mut WorldHost(world), &mut self.board, end);
        }
        self.branches.clear();
    }
}

#[derive(Default, Resource)]
struct Runtime {
    agents: HashMap<Entity, Agent>,
    graph: Option<Graph>,
    cursor: usize,
}

pub fn bind_value(world: &mut World, actor: Entity, key: String, value: Value) -> bool {
    let Some(agent) = world.get::<Htn>(actor).map(Agent::new) else { return false };
    let Some(mut runtime) = world.get_resource_mut::<Runtime>() else { return false };
    let entry = runtime.agents.entry(actor).or_insert(agent);
    entry.board.values.insert(key, value);
    true
}

pub fn blackboard(world: &World, actor: Entity) -> Option<&Blackboard> {
    world.get_resource::<Runtime>()?.agents.get(&actor).map(|agent| &agent.board)
}

fn eligible(world: &World, actor: Entity) -> bool {
    world.get::<Htn>(actor).is_some_and(|htn| htn.enabled)
        && world.get::<Actor>(actor).is_none()
        && world.get::<MobStateComponent>(actor).is_none_or(|state| state.current_state == MobState::Alive)
}

fn better(old: &[(String, usize)], new: &[(String, usize)]) -> bool {
    // Сравнение записей обхода в HTNSystem: любая улучшенная ветка на той же глубине.
    old.iter().zip(new).any(|((_, was), (_, choice))| was > choice)
}

fn update(world: &mut World) {
    let time = world.resource::<GameTime>();
    let dt = time.frame_time();
    let now_seed = time.cur_time().as_nanos() as u64;
    if !dt.is_finite() || dt <= 0.0 { return; }
    world.resource_scope(|world, mut runtime: bevy_ecs::change_detection::Mut<Runtime>| {
        let runtime = &mut *runtime;
        let Some(prototypes) = world.get_resource_ref::<Prototypes>() else { return };
        if runtime.graph.is_none() || prototypes.is_changed() {
            runtime.graph = Some(Graph::from_prototypes(&prototypes).0);
            for agent in runtime.agents.values_mut() {
                agent.stop(world, End::Replaced);
                agent.remaining = 0.0;
            }
        }
        runtime.agents.retain(|actor, agent| {
            if eligible(world, *actor) { true } else {
                agent.stop(world, End::Failed);
                false
            }
        });
        let graph = runtime.graph.as_ref().expect("граф загружен");
        let mut actors: Vec<_> = world.query::<(Entity, &Htn)>().iter(world)
            .filter_map(|(actor, htn)| htn.enabled.then_some(actor))
            .collect();
        if actors.is_empty() { return; }
        actors.sort_unstable_by_key(|actor| actor.to_bits());
        let len = actors.len();
        actors.rotate_left(runtime.cursor % len);
        runtime.cursor = (runtime.cursor % len + PLANS_PER_FRAME) % len;
        let mut quota = PLANS_PER_FRAME;
        let mut candidates = None;

        for actor in actors {
            if !eligible(world, actor) || world.get::<Paused>(actor).is_some() { continue; }
            let htn = world.get::<Htn>(actor).expect("сущность отобрана");
            let agent = runtime.agents.entry(actor).or_insert_with(|| Agent::new(htn));
            let root_changed = agent.root != htn.root_task.task;
            let constant = htn.constantly_replan;
            let cooldown = if htn.plan_cooldown.is_finite() { htn.plan_cooldown.max(MIN_COOLDOWN) } else { DEFAULT_COOLDOWN };

            if root_changed {
                let fresh = Agent::new(htn);
                agent.stop(world, End::Replaced);
                *agent = fresh;
            }

            agent.remaining -= dt;
            if agent.remaining <= 0.0 && (constant || agent.run.is_none()) && quota > 0 {
                agent.remaining = cooldown;
                let htn = world.get::<Htn>(actor).expect("сущность отобрана");
                if graph.compounds.contains_key(&htn.root_task.task) {
                    quota -= 1;
                    let root = htn.root_task.clone();
                    let initial = agent.board.clone();
                    let index = candidates.get_or_insert_with(|| Candidates::snapshot(world));
                    let seed = world.get_resource_mut::<GameRng>().map_or_else(
                        || actor.to_bits() ^ now_seed, |mut rng| rng.next_u64(),
                    );
                    let next = plan(graph, &root, &mut Planner(world, actor, index, GameRng::seeded(seed)), initial.clone());
                    let replacement = next.ok().flatten().filter(|next| {
                        agent.run.is_none() || better(&agent.branches, &next.branches)
                    });
                    if let Some(next) = replacement {
                        let branches = next.branches.clone();
                        let run = Run::new(actor, &initial, next);
                        agent.stop(world, End::Replaced);
                        agent.branches = branches;
                        agent.run = Some(run);
                    } else if let Some(run) = &agent.run {
                        // HTNSystem выставляет CheckServices после перепланирования, когда
                        // остаётся прежний план. Сервисы относятся только к текущему шагу.
                        service::refresh(world, index, actor, &mut agent.board, run.active_services());
                    }
                }
            }
            if let Some(run) = agent.run.as_mut()
                && run.tick(&mut WorldHost(world), &mut agent.board, dt).is_some()
            {
                agent.run = None;
                agent.branches.clear();
            }
        }
    });
}

pub(in crate::htn) fn install(world: &mut World) {
    world.init_resource::<Runtime>();
    world.subscribe_broadcast::<PlayerAttached>(|world, event| {
        if let Some(mut runtime) = world.get_resource_mut::<Runtime>()
            && let Some(mut agent) = runtime.agents.remove(&event.entity)
        {
            agent.stop(world, End::Failed);
        }
    });
    world.add_game_systems(Update, (update, melee::tick).chain().before(steering::update));
}
