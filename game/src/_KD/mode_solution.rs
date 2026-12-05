//! Content.{Server,Shared}/_KD/ModeSolution/{ModeSolutionSystem.cs,KDModeSolution.cs},
//! KingdomDream @ bb84097c31a1bab3c6d1712fb9aab865ca1e56c4.
//! Режим определяет только направление переливания; содержимое и крышку не меняет.
//! Нет пока: брожения; это отдельная исходная система Alchoholmaking.

use astrocore_ecs::{ComponentInit, EventWorldExt, RegistryWorldExt};
use bevy_ecs::{component::Component, entity::Entity, world::World};
use serde::{Deserialize, Serialize};

use crate::{Side, examine::Examined, solution_container::{DrainableSolution, RefillableSolution},
    verbs::{GetVerbs, Verb, VerbKind}};

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Deserialize, Serialize)]
enum Mode {
    #[default]
    Refill,
    Drain,
}

impl Mode {
    fn text(self) -> &'static str {
        match self {
            Self::Refill => "Приём",
            Self::Drain => "Выдача",
        }
    }

    fn other(self) -> Self {
        match self {
            Self::Refill => Self::Drain,
            Self::Drain => Self::Refill,
        }
    }
}

#[derive(Clone, Debug, Component, Deserialize, Serialize)]
#[serde(default, rename_all = "camelCase")]
struct KDModeSolution {
    current_mode: Mode,
    solution_name: String,
}

impl Default for KDModeSolution {
    fn default() -> Self {
        Self { current_mode: Mode::Refill, solution_name: "drink".to_owned() }
    }
}

fn synchronize(world: &mut World, uid: Entity, on_start: bool) {
    let Some(config) = world.get::<KDModeSolution>(uid).cloned() else { return; };
    let mut entity = world.entity_mut(uid);
    if !on_start {
        // Как в референсе: переключение пересоздаёт способности с их начальными параметрами.
        entity.remove::<(RefillableSolution, DrainableSolution)>();
    }
    match config.current_mode {
        Mode::Refill => {
            if let Some(mut refill) = entity.get_mut::<RefillableSolution>() {
                refill.solution = config.solution_name;
            } else {
                entity.insert(RefillableSolution {
                    solution: config.solution_name, max_refill: None, refill_time: 0.0,
                });
            }
        }
        Mode::Drain => {
            if let Some(mut drain) = entity.get_mut::<DrainableSolution>() {
                drain.solution = config.solution_name;
            } else {
                entity.insert(DrainableSolution { solution: config.solution_name, drain_time: 0.0 });
            }
        }
    }
}

fn toggle(world: &mut World, uid: Entity) {
    let Some(mut config) = world.get_mut::<KDModeSolution>(uid) else { return; };
    config.current_mode = config.current_mode.other();
    synchronize(world, uid, false);
}

fn get_verbs(world: &mut World, uid: Entity, event: &mut GetVerbs) {
    if event.kind != VerbKind::Interaction || !event.can_access || !event.can_interact {
        return;
    }
    let Some(config) = world.get::<KDModeSolution>(uid) else { return; };
    let mut verb = Verb::new(VerbKind::Interaction,
        format!("Переключить режим ({})", config.current_mode.other().text()),
        move |world| toggle(world, uid));
    verb.priority = 1;
    event.verbs.push(verb);
}

pub(super) fn install(world: &mut World, side: Side) {
    world.register_data_component::<KDModeSolution>();
    if !side.is_server() { return; }
    world.subscribe::<KDModeSolution, ComponentInit>(|world, uid, _| synchronize(world, uid, true));
    world.subscribe::<KDModeSolution, GetVerbs>(get_verbs);
    world.subscribe::<KDModeSolution, Examined>(|world, uid, event| {
        if let Some(config) = world.get::<KDModeSolution>(uid) {
            event.push_markup(format!("Режим: {}", config.current_mode.text()), 0);
        }
    });
}

#[cfg(test)]
#[path = "mode_solution_tests.rs"]
mod tests;
