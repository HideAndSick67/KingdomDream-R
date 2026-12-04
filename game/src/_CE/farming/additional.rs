//! Рубка и добыча дерева/волокон при поломке растения.
//! Источник: Content.Shared/_CE/Farming/CESharedFarmingSystem.GatherAdditional.cs и
//! Components/CEPlantAdditionalProduceOnDestructComponent.cs
//! @ bb84097c31a1bab3c6d1712fb9aab865ca1e56c4. Нет пока: клиентского предсказания.

use astrocore_audio::{AudioWorldExt, SoundSpecifier};
use astrocore_ecs::{EventWorldExt, LifecycleWorldExt, RegistryWorldExt};
use astrocore_map::TransformWorldExt;
use bevy_ecs::{component::Component, entity::Entity, world::World};
use indexmap::IndexMap;
use serde::{Deserialize, Serialize};

use crate::{
    Side, destructible::Broken,
    do_after::{DoAfterArgs, DoAfterDone, DoAfterWorldExt},
    fixed_point::FixedPoint2,
    interaction::InteractUsing,
    whitelist::EntityWhitelist,
};

use super::{
    gather::{default_amount, default_delay, default_experience, default_sound, produce_count, spawn_drop},
    growth::Plant,
};
use super::super::skill_points::experience;

#[derive(Component, Default, Serialize, Deserialize)]
#[serde(default)]
struct OnDestruct {
    produce: IndexMap<String, i32>,
}

#[derive(Component, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct OnInteract {
    #[serde(default)]
    pub(super) produce: IndexMap<String, i32>,
    tool_whitelist: Option<EntityWhitelist>,
    #[serde(default = "default_delay")]
    gather_delay: f64,
    #[serde(default = "default_sound")]
    gather_sound: SoundSpecifier,
    #[serde(default = "default_experience")]
    experience_for_gathering_prototype: String,
    #[serde(default = "default_amount")]
    experience_for_gathering_amount: f32,
}

#[derive(Clone)]
struct Cut;

fn interact(world: &mut World, entity: Entity, event: &mut InteractUsing) {
    if event.handled {
        return;
    }
    let Some(config) = world.get::<OnInteract>(entity) else { return; };
    // В референсе IsWhitelistFailOrNull отклоняет и отсутствующий список.
    if config.tool_whitelist.as_ref().is_none_or(|list| !list.is_valid(world, event.used)) {
        return;
    }
    let mut request = DoAfterArgs::new(
        event.user, config.gather_delay, None, Some(event.used), Some(entity),
    );
    request.break_on_damage = true;
    request.break_on_move = true;
    request.break_on_hand_change = true;
    request.block_duplicate = false;
    request.cancel_duplicate = false;
    let sound = config.gather_sound.clone();
    if let Some(at) = world.map_coordinates(entity) {
        world.play_at(&sound, at, None);
    }
    event.handled = world.try_start_do_after(request, Cut).ok();
}

fn drops(config: &IndexMap<String, i32>, growth: f32) -> Vec<(String, i32)> {
    config.iter().filter_map(|(id, max)| {
        let count = produce_count(growth, *max);
        (count > 0).then(|| (id.clone(), count))
    }).collect()
}

fn broken(world: &mut World, entity: Entity, _: &mut Broken) {
    let Some(config) = world.get::<OnDestruct>(entity) else { return; };
    let Some(plant) = world.get::<Plant>(entity) else { return; };
    let Some(at) = world.coordinates(entity) else { return; };
    for (id, count) in drops(&config.produce, plant.growth_level) {
        for _ in 0..count {
            spawn_drop(world, &id, at, 0.3, false);
        }
    }
}

fn done(world: &mut World, entity: Entity, event: &mut DoAfterDone<Cut>) {
    if event.handled || event.cancelled {
        return;
    }
    let Some(config) = world.get::<OnInteract>(entity) else { return; };
    let Some(plant) = world.get::<Plant>(entity) else { return; };
    let Some(at) = world.coordinates(entity) else { return; };
    let produce = drops(&config.produce, plant.growth_level);
    let xp_kind = config.experience_for_gathering_prototype.clone();
    let xp_amount = FixedPoint2::from_f32(config.experience_for_gathering_amount);
    event.handled = true;
    for (id, count) in produce {
        for _ in 0..count {
            if spawn_drop(world, &id, at, 0.3, false) {
                experience::try_add(world, event.user, &xp_kind, xp_amount);
            }
        }
    }
    world.queue_delete(entity);
}

pub(super) fn install(world: &mut World, side: Side) {
    world.register_data_component_as::<OnDestruct>("CEPlantAdditionalProduceOnDestruct");
    world.register_data_component_as::<OnInteract>("CEPlantAdditionalProduceOnInteract");
    if side.is_server() {
        world.subscribe::<OnDestruct, Broken>(broken);
        world.subscribe::<OnInteract, InteractUsing>(interact);
        world.subscribe::<OnInteract, DoAfterDone<Cut>>(done);
    }
}
