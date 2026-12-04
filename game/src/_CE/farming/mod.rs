//! Серверный рост растений _CE: пассивная энергия, почва и расход при росте.
//! Источник: Content.Server/_CE/Farming/CEFarmingSystem{,.Resourse}.cs и
//! Content.Shared/_CE/Farming/Components @ bb84097c31a1bab3c6d1712fb9aab865ca1e56c4.
//! Нет пока: проверка растений, уже расставленных на карте.

use astrocore_ecs::{
    EntityUnpaused, EventWorldExt, GameRng, GameTime, GameWorldExt, MapInit,
    MetaData, Paused, RegistryWorldExt, Update,
};
use astrocore_map::{MapWorldExt, TileDefinitions};
use astrocore_net::NetRegistryWorldExt;
use bevy_ecs::{
    change_detection::DetectChangesMut,
    component::Component, entity::Entity, query::Without, world::World,
};

use crate::Side;

mod additional;
#[cfg(feature = "client")]
mod fruit_visuals;
mod gather;
mod growth;
mod kudzu;
mod metabolism;
mod network;
mod plant_solution;
mod produce;
mod seeds;
#[cfg(feature = "client")]
mod visuals;
use growth::{EnergyFromLight, Growing, Plant};
use metabolism::Metabolizer;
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
    let energy = world.get::<EnergyFromLight>(entity).copied().map_or(0.0, |source| {
        source.gain(super::roof::under_sunlight(world, entity))
    });
    if energy != 0.0 && let Some(mut plant) = world.get_mut::<Plant>(entity) {
        let old = plant.energy;
        plant.bypass_change_detection().adjust_budgets(energy, 0.0);
        if plant.energy != old {
            plant.set_changed();
        }
    }
    let dose = metabolism::consume(world, entity);
    let soil = world.tile_of(entity)
        .and_then(|tile| world.get_resource::<TileDefinitions>()?.get(tile.tile.type_id))
        .and_then(|definition| world.get::<Plant>(entity)?.soil_resource_gathering.get(&definition.id).copied())
        .unwrap_or(0.0);
    let mut components = world.query::<(&mut Plant, Option<&Metabolizer>, Option<&mut Producing>, Option<&Growing>)>();
    let Ok((mut plant, metabolizer, producing, growing)) = components.get_mut(world, entity) else { return; };
    let before = (plant.energy, plant.resource, plant.growth_level);
    let state = plant.bypass_change_detection();
    if let (Some(metabolizer), Some(dose)) = (metabolizer, dose) {
        metabolizer.apply(state, dose);
    }
    if let Some(mut producing) = producing
        && producing.bypass_change_detection().grow_fruit(state)
    {
        producing.set_changed();
    }
    state.adjust_budgets(0.0, soil);
    if let Some(growing) = growing {
        state.grow(*growing);
    }
    if before != (state.energy, state.resource, state.growth_level) {
        plant.set_changed();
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
        kudzu::after_update(world, entity);
    }
}

pub(super) fn install(world: &mut World, side: Side) {
    world.register_data_component_as::<Plant>("CEPlant");
    world.register_data_component_as::<Growing>("CEPlantGrowing");
    world.register_data_component_as::<EnergyFromLight>("CEPlantEnergyFromLight");
    world.register_data_component_as::<Producing>("CEPlantProducing");
    world.register_net_component::<Plant>();
    world.register_net_component::<Producing>();
    metabolism::install(world, side);
    gather::install(world, side);
    additional::install(world, side);
    seeds::install(world, side);
    kudzu::install(world, side);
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
