//! Водитель пристёгнутого транспорта: CEVehicleSystem.Operator.cs и CEVehicleFlightSystem.cs,
//! KingdomDream @ bb84097c31a1bab3c6d1712fb9aab865ca1e56c4.
//! Нет пока: контейнерных и ключевых машин, передачи урона и доступа водителя.

use astrocore_ecs::{ComponentShutdown, EntityTerminating, EventWorldExt, LifecycleWorldExt, MapInit, RegistryWorldExt};
use astrocore_map::TransformWorldExt;
use astrocore_movement::{bind_input_relay, unbind_input_relay};
use astrocore_net::AppearanceWorldExt;
use bevy_ecs::{component::Component, entity::Entity, world::World};
use serde::{Deserialize, Serialize};

use super::{flight, flight_control};
use crate::{
    Side,
    action_blocker::{ActionBlockerWorldExt, UpdateCanMove, update_can_move},
    buckle::{Buckle, BuckleChanged},
    whitelist::EntityWhitelist,
};

#[derive(Component, Debug, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Vehicle {
    #[serde(default)]
    operator_whitelist: Option<EntityWhitelist>,
    #[serde(skip)]
    driver: Option<Entity>,
}

#[derive(Component, Debug, Default, Serialize, Deserialize)]
struct StrapVehicle {}

#[derive(Component, Debug, Default, Serialize, Deserialize)]
struct VehicleFlyer {}

#[derive(Component)]
struct OperatingVehicle(Entity);

pub(super) fn is_flight_vehicle(world: &World, entity: Entity) -> bool {
    world.get::<VehicleFlyer>(entity).is_some()
}

pub(super) fn operator(world: &World, vehicle: Entity) -> Option<Entity> {
    let driver = world.get::<Vehicle>(vehicle)?.driver?;
    if !world.get::<OperatingVehicle>(driver).is_some_and(|role| role.0 == vehicle)
        || world.parent(driver) != Some(vehicle)
        || world.get::<Buckle>(driver)?.buckled_to != Some(vehicle)
    {
        return None;
    }
    Some(driver)
}

fn refresh(world: &mut World, entity: Entity) {
    let moving = update_can_move(world, entity);
    let occupied = operator(world, entity).is_some();
    world.set_appearance(entity, "enum.CEVehicleVisuals.CanRun", moving);
    world.set_appearance(entity, "enum.CEVehicleVisuals.HasOperator", occupied);
}

fn release(world: &mut World, vehicle: Entity, driver: Entity) {
    let Some(mut state) = world.get_mut::<Vehicle>(vehicle) else {
        return;
    };
    if state.driver != Some(driver) {
        return;
    }
    state.driver = None;
    flight_control::revoke_actions(world, vehicle, driver);
    unbind_input_relay(world, driver, vehicle);
    if world.get::<OperatingVehicle>(driver).is_some_and(|role| role.0 == vehicle) {
        world.remove_comp::<OperatingVehicle>(driver);
    }
    if is_flight_vehicle(world, vehicle) {
        flight::deactivate(world, vehicle);
        if !flight::is_active(world, vehicle) {
            flight::set_visuals(world, vehicle, false);
        }
    }
    refresh(world, vehicle);
}

fn changed(world: &mut World, vehicle: Entity, event: &mut BuckleChanged) {
    if event.strap != vehicle {
        return;
    }
    let driver = event.buckle;
    if !event.buckled {
        release(world, vehicle, driver);
        return;
    }
    let Some(state) = world.get::<Vehicle>(vehicle) else {
        return;
    };
    if state.driver.is_some()
        || world.get::<OperatingVehicle>(driver).is_some()
        || state.operator_whitelist.as_ref().is_some_and(|list| !list.is_valid(world, driver))
        || !world.can_consciously_perform_action(driver)
        || !bind_input_relay(world, driver, vehicle)
    {
        return;
    }
    let Some(mut state) = world.get_mut::<Vehicle>(vehicle) else {
        unbind_input_relay(world, driver, vehicle);
        return;
    };
    state.driver = Some(driver);
    world.entity_mut(driver).insert(OperatingVehicle(vehicle));
    if is_flight_vehicle(world, vehicle) {
        flight_control::grant_actions(world, vehicle, driver);
    }
    refresh(world, vehicle);
}

pub(super) fn install(world: &mut World, side: Side) {
    world.register_data_component_as::<Vehicle>("CEVehicle");
    world.register_data_component_as::<StrapVehicle>("CEStrapVehicle");
    world.register_data_component_as::<VehicleFlyer>("CEVehicleFlyer");
    if !side.is_server() {
        return;
    }
    world.subscribe::<StrapVehicle, BuckleChanged>(changed);
    world.subscribe::<StrapVehicle, crate::buckle::BuckleAttempt>(|world, entity, event| {
        if event.strap == entity && !event.unbuckle && crate::foldable::is_folded(world, entity) {
            event.cancelled = true;
        }
    });
    world.subscribe::<StrapVehicle, crate::foldable::FoldAttempt>(|world, entity, event| {
        if operator(world, entity).is_some() {
            event.cancelled = true;
        }
    });
    world.subscribe::<Vehicle, MapInit>(|world, vehicle, _| refresh(world, vehicle));
    world.subscribe::<Vehicle, UpdateCanMove>(|world, vehicle, event| {
        if operator(world, vehicle).is_none()
            || (is_flight_vehicle(world, vehicle)
                && flight::has_flyer(world, vehicle)
                && !flight::is_active(world, vehicle))
        {
            event.cancelled = true;
        }
    });
    world.subscribe::<VehicleFlyer, flight::FlightStarted>(|world, vehicle, _| refresh(world, vehicle));
    world.subscribe::<VehicleFlyer, flight::FlightStopped>(|world, vehicle, _| refresh(world, vehicle));
    world.subscribe::<Vehicle, ComponentShutdown>(|world, vehicle, _| {
        if let Some(driver) = world.get::<Vehicle>(vehicle).and_then(|state| state.driver) {
            release(world, vehicle, driver);
        }
    });
    world.subscribe::<OperatingVehicle, EntityTerminating>(|world, driver, _| {
        if let Some(vehicle) = world.get::<OperatingVehicle>(driver).map(|role| role.0) {
            release(world, vehicle, driver);
        }
    });
}
