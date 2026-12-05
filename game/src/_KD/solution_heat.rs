//! Нагрев жидкостей на очагах и возврат к штатной температуре:
//! Content.Server/_KD/Temperature/{KDBonfireSolutionHeaterSystem,CP14FlammableSolutionHeaterComponent}.cs
//! и Content.Server/_CE/Temperature/CETemperatureSystem.cs, KingdomDream @ bb84097c31a1bab3c6d1712fb9aab865ca1e56c4.

use astrocore_ecs::{GameTime, GameWorldExt, Paused, RegistryWorldExt, Update};
use bevy_ecs::{component::Component, entity::Entity, query::{With, Without}, world::World};
use serde::{Deserialize, Serialize};

use crate::{
    Side, flammable::Flammable, placeable::ItemPlacer, power::is_powered,
    solution_container::{SolutionManager, enumerate_solutions, set_temperature, solution},
};

#[derive(Component, Debug, Clone, Copy, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
struct KDBonfireSolutionHeater {
    degrees_per_second: f32,
}

impl Default for KDBonfireSolutionHeater {
    fn default() -> Self { Self { degrees_per_second: 20.0 } }
}

#[derive(Component, Debug, Clone, Copy, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
struct FlammableSolutionHeater {
    degrees_per_stack: f32,
}

impl Default for FlammableSolutionHeater {
    fn default() -> Self { Self { degrees_per_stack: 100.0 } }
}

#[derive(Component, Debug, Clone, Copy, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
struct KDSolutionTemperature {
    standard_temp: f32,
}

impl Default for KDSolutionTemperature {
    fn default() -> Self { Self { standard_temp: 300.0 } }
}

fn modify_solutions(world: &mut World, owner: Entity, mut next: impl FnMut(f32, f32) -> f32) {
    if world.get::<SolutionManager>(owner).is_none() {
        return;
    }
    for (_, entity) in enumerate_solutions(world, owner) {
        let Some(current) = solution(world, entity) else { continue; };
        let temp = next(current.temperature, current.volume.float());
        if temp.is_finite() && temp != current.temperature {
            set_temperature(world, entity, temp);
        }
    }
}

fn approach(old: f32, target: f32, volume: f32, power: f32) -> f32 {
    if volume == 0.0 { old } else { old + (target - old) / volume * power }
}

pub(crate) fn apply_fire_and_normalize(world: &mut World) {
    let mut query = world.query_filtered::<(&FlammableSolutionHeater, &ItemPlacer, &Flammable), Without<Paused>>();
    let burning: Vec<_> = query.iter(world)
        .filter(|(_, _, fire)| fire.on_fire)
        .flat_map(|(heater, placer, fire)| {
            let target = fire.fire_stacks * heater.degrees_per_stack;
            placer.placed_entities.iter().map(move |&item| (item, target))
        })
        .collect();
    for (item, target) in burning {
        modify_solutions(world, item, |old, volume| approach(old, target, volume, 1.0));
    }
    let mut query = world.query_filtered::<(Entity, &KDSolutionTemperature), (With<SolutionManager>, Without<Paused>)>();
    let cooling: Vec<_> = query.iter(world).map(|(owner, temp)| (owner, temp.standard_temp)).collect();
    for (owner, target) in cooling {
        modify_solutions(world, owner, |old, volume| approach(old, target, volume, 0.05));
    }
}

fn update(world: &mut World) {
    let frame = world.resource::<GameTime>().frame_time();
    let mut query = world.query_filtered::<(Entity, &KDBonfireSolutionHeater, &ItemPlacer), Without<Paused>>();
    let heating: Vec<_> = query.iter(world)
        .filter(|(owner, _, _)| is_powered(world, *owner))
        .flat_map(|(_, heater, placer)| {
            let delta = heater.degrees_per_second * frame;
            placer.placed_entities.iter().map(move |&item| (item, delta))
        })
        .collect();
    for (item, delta) in heating {
        modify_solutions(world, item, |old, _| old + delta);
    }
}

pub(super) fn install(world: &mut World, side: Side) {
    world.register_data_component::<KDBonfireSolutionHeater>();
    world.register_data_component_as::<FlammableSolutionHeater>("CP14FlammableSolutionHeater");
    world.register_data_component::<KDSolutionTemperature>();
    if side.is_server() {
        world.add_game_systems(Update, update);
    }
}
