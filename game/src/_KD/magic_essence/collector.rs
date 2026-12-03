//! Контактный сбор частиц: CP14MagicEssenceSystem.OnCollectorCollide,
//! CP14MagicEssenceComponent и CP14MagicEssenceCollecttorComponent,
//! KingdomDream @ bb84097c31a1bab3c6d1712fb9aab865ca1e56c4.
//! Нет пока: притягивания частиц до контакта.

use astrocore_audio::{AudioParams, AudioWorldExt, SoundSpecifier};
use astrocore_ecs::{EventWorldExt, LifecycleWorldExt, RegistryWorldExt};
use astrocore_physics::StartCollide;
use bevy_ecs::{component::Component, entity::Entity, world::World};
use serde::{Deserialize, Serialize};

use crate::{Side, battery, power_cell, solution_container};

#[derive(Component, Clone, Debug, Deserialize, Serialize)]
#[serde(default, rename_all = "camelCase")]
struct Collector {
    collect_range: f32,
    attract_range: f32,
    solution: String,
}

impl Default for Collector {
    fn default() -> Self {
        Self {
            collect_range: 1.0,
            attract_range: 5.0,
            solution: "collector".into(),
        }
    }
}

#[derive(Component, Clone, Debug, Deserialize, Serialize)]
#[serde(default, rename_all = "camelCase")]
struct LooseEssence {
    solution: String,
    consume_sound: SoundSpecifier,
}

impl Default for LooseEssence {
    fn default() -> Self {
        Self {
            solution: "essence".into(),
            consume_sound: SoundSpecifier::path("/Audio/_CP14/Effects/essence_consume.ogg")
                .with_params(AudioParams {
                    volume: -2.0,
                    variation: Some(0.2),
                    ..Default::default()
                }),
        }
    }
}

// A second fixture can report contact before the deletion queue is flushed.
#[derive(Component)]
struct Collecting;

pub(super) fn install(world: &mut World, side: Side) {
    world.register_data_component_as::<Collector>("CP14MagicEssenceCollector");
    world.register_data_component_as::<LooseEssence>("CP14MagicEssence");
    if side.is_server() {
        world.subscribe::<Collector, StartCollide>(|world, receiver, event| {
            collect(world, receiver, event.other_entity);
        });
    }
}

fn collect(world: &mut World, receiver: Entity, particle: Entity) {
    if receiver == particle || world.get::<Collecting>(particle).is_some() {
        return;
    }
    let Some(input) = world.get::<LooseEssence>(particle).cloned() else {
        return;
    };
    let Some(output) = world.get::<Collector>(receiver).map(|c| c.solution.clone()) else {
        return;
    };
    let Some(cell) = power_cell::battery_in_slot(world, receiver) else {
        return;
    };
    if battery::charge(world, cell) <= 0.0 || !power_cell::has_draw_charge(world, receiver, None) {
        return;
    }

    let Some((source, contents)) = solution_container::solution_named(world, particle, &input.solution) else {
        return;
    };
    let Some(target) = solution_container::try_get_solution(world, receiver, &output) else {
        return;
    };
    if source == target
        || contents.is_empty()
        || !solution_container::solution(world, target)
            .is_some_and(|solution| solution.can_add_solution(&contents))
    {
        return;
    }

    world.entity_mut(particle).insert(Collecting);
    if !solution_container::force_add_solution(world, target, &contents) {
        world.entity_mut(particle).remove::<Collecting>();
        return;
    }
    solution_container::remove_all_solution(world, source);
    world.play_entity(&input.consume_sound, receiver, None);
    world.queue_delete(particle);
}
