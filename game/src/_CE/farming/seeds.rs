//! Посадка семян _CE на свободную клетку своего этажа.
//! Источник: Content.Shared/_CE/Farming/{CESharedFarmingSystem.Seeds,Components/CESeedComponent}.cs
//! @ bb84097c31a1bab3c6d1712fb9aab865ca1e56c4.
//! Нет пока: клиентского предсказания и проверки уже расставленных на карте растений.

use astrocore_data::DataMap;
use astrocore_ecs::{EventWorldExt, LifecycleWorldExt, RegistryWorldExt};
use astrocore_map::{
    EntityCoordinates, MapGrid, MapWorldExt, SpawnWorldExt, TileCoord, TileDefinitions,
    TransformWorldExt,
};
use astrocore_prototypes::{EntityPrototype, Prototypes};
use bevy_ecs::{component::Component, entity::Entity, world::World};
use serde::{Deserialize, Serialize};

use crate::{
    Side,
    do_after::{DoAfterArgs, DoAfterDone, DoAfterWorldExt},
    examine::{Examined, loc},
    interaction::AfterInteract,
    popups::{PopupType, PopupWorldExt},
    stack::{Stack, StackWorldExt},
};

#[derive(Component, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Seed {
    plant_proto: String,
    #[serde(default = "planting_time")]
    planting_time: f64,
}

const fn planting_time() -> f64 { 1.0 }

#[derive(Clone)]
struct PlantSeed(EntityCoordinates);

#[derive(Debug, Clone, Copy)]
enum PlantingError {
    NoGrid,
    WrongSoil,
    Occupied,
}

fn prototype<'a>(world: &'a World, id: &str) -> Option<&'a EntityPrototype> {
    world.get_resource::<Prototypes>()?.entity(id)
}

fn soil_allowed(soil: Option<&DataMap>, tile: Option<&str>) -> bool {
    soil.is_none_or(|soil| soil.is_empty() || tile.is_some_and(|tile| soil.contains_key(tile)))
}

fn can_plant(
    world: &World, plant: &EntityPrototype, at: EntityCoordinates,
) -> Result<(), PlantingError> {
    let grid = world.get::<MapGrid>(at.parent).ok_or(PlantingError::NoGrid)?;
    let cell = TileCoord::containing(at.position, at.z);
    let tile = grid.tile(cell);
    let tile_id = world.get_resource::<TileDefinitions>()
        .and_then(|tiles| tiles.get(tile.type_id)).map(|tile| tile.id.as_str());
    let soils = plant.component("CEPlant")
        .and_then(|component| component.node.get("soilResourceGathering"))
        .and_then(|node| node.as_map());
    if !soil_allowed(soils, tile_id) {
        return Err(PlantingError::WrongSoil);
    }
    if !grid.anchored_at(cell).is_empty() {
        return Err(PlantingError::Occupied);
    }
    Ok(())
}

pub(super) fn valid_location(world: &World, plant_id: &str, at: EntityCoordinates) -> bool {
    prototype(world, plant_id).is_some_and(|plant| can_plant(world, plant, at).is_ok())
}

fn valid_or_popup(world: &mut World, plant_id: &str, at: EntityCoordinates, user: Entity) -> bool {
    let Some(plant) = prototype(world, plant_id) else { return false; };
    let problem = match can_plant(world, plant, at) {
        Ok(()) => return true,
        Err(PlantingError::NoGrid) => return false,
        Err(PlantingError::WrongSoil) => {
            let name = plant.name.as_deref().unwrap_or(plant_id);
            loc(world, "ce-farming-soil-wrong", &[("seed", name.to_owned().into())])
        }
        Err(PlantingError::Occupied) => loc(world, "ce-farming-soil-occupied", &[]),
    };
    world.popup_entity_for(&problem, user, user, PopupType::Small);
    false
}

fn interact(world: &mut World, entity: Entity, event: &mut AfterInteract) {
    if event.handled || !event.can_reach || event.target.is_some() {
        return;
    }
    let Some(seed) = world.get::<Seed>(entity) else { return; };
    let duration = seed.planting_time;
    let plant = seed.plant_proto.clone();
    let Some(at) = world.snap_to_grid_or_map(event.click) else { return; };
    if !valid_or_popup(world, &plant, at, event.user) {
        return;
    }
    let mut args = DoAfterArgs::new(event.user, duration, None, None, Some(entity));
    args.break_on_damage = true;
    args.break_on_move = true;
    args.break_on_hand_change = true;
    args.block_duplicate = false;
    args.cancel_duplicate = false;
    world.try_start_do_after(args, PlantSeed(at));
    event.handled = true;
}

fn done(world: &mut World, entity: Entity, event: &mut DoAfterDone<PlantSeed>) {
    if event.handled || event.cancelled {
        return;
    }
    let Some(plant) = world.get::<Seed>(entity).map(|seed| seed.plant_proto.clone()) else { return; };
    let at = event.event.0;
    let Some(target) = world.to_map_coordinates(at) else { return; };
    let Some(user) = world.map_coordinates(event.user) else { return; };
    // В оригинале этажи — разные карты, поэтому смена этажа прерывала ожидание.
    if user.map != target.map || user.z != target.z || !valid_or_popup(world, &plant, at, event.user) {
        return;
    }
    event.handled = true;
    if world.spawn_attached(&plant, at).is_err() {
        return;
    }
    if let Some(count) = world.get::<Stack>(entity).map(|stack| stack.count).filter(|count| *count > 1) {
        world.set_stack_count(entity, count - 1);
    } else {
        world.queue_delete(entity);
    }
}

fn examined(world: &mut World, entity: Entity, event: &mut Examined) {
    let Some(seed) = world.get::<Seed>(entity) else { return; };
    let Some(plant) = prototype(world, &seed.plant_proto) else { return; };
    let name = plant.name.as_deref().unwrap_or(&seed.plant_proto);
    event.push_markup(loc(world, "ce-farming-seed-examine", &[("name", name.to_owned().into())]), 0);
}

pub(super) fn install(world: &mut World, side: Side) {
    world.register_data_component_as::<Seed>("CESeed");
    if side.is_server() {
        world.subscribe::<Seed, AfterInteract>(interact);
        world.subscribe::<Seed, DoAfterDone<PlantSeed>>(done);
        world.subscribe::<Seed, Examined>(examined);
    }
}

#[cfg(test)]
#[path = "seeds_tests.rs"]
mod tests;
