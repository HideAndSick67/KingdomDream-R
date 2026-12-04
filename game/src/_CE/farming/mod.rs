//! Серверный рост растений _CE: пассивная энергия, почва и расход при росте.
//! Источник: Content.Server/_CE/Farming/CEFarmingSystem{,.Resourse}.cs и
//! Content.Shared/_CE/Farming/Components @ bb84097c31a1bab3c6d1712fb9aab865ca1e56c4.
//! Нет пока: реагенты, семена, сбор и проверка посадки.

use astrocore_ecs::{
    EntityUnpaused, EventWorldExt, GameRng, GameTime, GameWorldExt, MapInit,
    MetaData, Paused, RegistryWorldExt, Update,
};
use astrocore_map::{MapWorldExt, TileDefinitions};
use astrocore_net::NetRegistryWorldExt;
use bevy_ecs::{component::Component, entity::Entity, query::Without, world::World};

use crate::Side;

#[cfg(feature = "client")]
mod fruit_visuals;
mod growth;
mod produce;
#[cfg(feature = "client")]
mod visuals;
use growth::{EnergyFromLight, Growing, Plant};
use produce::Producing;

#[derive(Component)]
struct NextUpdate(f64);

fn init(world: &mut World, entity: Entity) {
    let Some(plant) = world.get::<Plant>(entity) else { return; };
    let frequency = plant.update_frequency;
    let random_growth = plant.random_growth_level;
    if !frequency.is_finite() || frequency <= 0.0 {
        return;
    }
    let Some(now) = world.get_resource::<GameTime>().map(|time| time.cur_time().as_secs_f64())
    else { return; };
    let (delay, growth) = if let Some(mut rng) = world.get_resource_mut::<GameRng>() {
        let delay = rng.range_f32(0.0, frequency);
        let growth = if random_growth { rng.range_f32(0.0, 1.0) } else { 0.0 };
        (delay, growth)
    } else {
        (0.0, 0.0)
    };
    if let Some(mut plant) = world.get_mut::<Plant>(entity) && growth != 0.0 {
        plant.growth_level = (plant.growth_level + growth).clamp(0.0, 1.0);
    }
    world.entity_mut(entity).insert(NextUpdate(now + f64::from(delay)));
}

fn update_plant(world: &mut World, entity: Entity) {
    let Some(mut after) = world.get::<Plant>(entity).cloned() else { return; };
    let energy = world.get::<EnergyFromLight>(entity).copied().map_or(0.0, |source| {
        source.gain(super::roof::under_sunlight(world, entity))
    });
    let soil = world.tile_of(entity)
        .and_then(|tile| world.get_resource::<TileDefinitions>()?.get(tile.tile.type_id))
        .and_then(|definition| after.soil_resource_gathering.get(&definition.id).copied())
        .unwrap_or(0.0);
    after.adjust_budgets(energy, 0.0);
    if after.growth_level >= 1.0
        && let Some(mut producing) = world.get::<Producing>(entity).cloned()
        && producing.grow_fruit(&mut after)
        && let Some(mut current) = world.get_mut::<Producing>(entity)
    {
        *current = producing;
    }
    after.adjust_budgets(0.0, soil);
    if let Some(growing) = world.get::<Growing>(entity) {
        after.grow(*growing);
    }
    if let Some(mut current) = world.get_mut::<Plant>(entity) {
        if current.energy != after.energy { current.energy = after.energy; }
        if current.resource != after.resource { current.resource = after.resource; }
        if current.growth_level != after.growth_level { current.growth_level = after.growth_level; }
    }
}

fn tick(world: &mut World) {
    let Some(now) = world.get_resource::<GameTime>().map(|time| time.cur_time().as_secs_f64())
    else { return; };
    let mut timers = world.query_filtered::<(Entity, &NextUpdate, &Plant), Without<Paused>>();
    let due: Vec<_> = timers.iter(world).filter_map(|(entity, timer, plant)| {
        (now > timer.0 && !world.get::<MetaData>(entity).is_some_and(MetaData::terminating))
            .then_some((entity, f64::from(plant.update_frequency)))
    }).collect();
    for (entity, interval) in due {
        if !interval.is_finite() || interval <= 0.0 {
            world.entity_mut(entity).remove::<NextUpdate>();
            continue;
        }
        if let Some(mut timer) = world.get_mut::<NextUpdate>(entity) {
            timer.0 = now + interval;
        }
        update_plant(world, entity);
    }
}

pub(super) fn install(world: &mut World, side: Side) {
    world.register_data_component_as::<Plant>("CEPlant");
    world.register_data_component_as::<Growing>("CEPlantGrowing");
    world.register_data_component_as::<EnergyFromLight>("CEPlantEnergyFromLight");
    world.register_data_component_as::<Producing>("CEPlantProducing");
    world.register_net_serde::<Plant>();
    world.register_net_serde::<Producing>();
    #[cfg(feature = "client")]
    if !side.is_server() {
        visuals::install(world);
    }
    if side.is_server() {
        world.subscribe::<Plant, MapInit>(|world, entity, _| init(world, entity));
        world.subscribe::<Plant, EntityUnpaused>(|world, entity, event| {
            if let Some(mut timer) = world.get_mut::<NextUpdate>(entity) {
                timer.0 += event.paused_for.as_secs_f64();
            }
        });
        world.add_game_systems(Update, tick);
    }
}
