//! События люков по KDFloorDoorSystem.cs, KingdomDream
//! @ bb84097c31a1bab3c6d1712fb9aab865ca1e56c4.
//! Нет пока: переходов между этажами, падения и видимости.

use astrocore_ecs::{ComponentShutdown, ComponentStartup, EventWorldExt, MetaData, RegistryWorldExt};
use astrocore_map::{EntParentChanged, TransformWorldExt};
use astrocore_physics::{Fixtures, PhysicsWorldExt};
use bevy_ecs::{entity::Entity, world::World};

use crate::{
    Side,
    device_linking::SignalReceived,
    doors::{self, Door, DoorState, DoorStateChanged},
};

use super::{
    component::KdFloorDoor,
    policy::{FloorChange, HatchPolicy},
    tiles,
};

pub(crate) fn install(world: &mut World, side: Side) {
    world.register_data_component_as::<KdFloorDoor>("KDFloorDoor");
    if !side.is_server() {
        return;
    }
    world.subscribe::<KdFloorDoor, ComponentStartup>(on_startup);
    world.subscribe::<KdFloorDoor, ComponentShutdown>(on_shutdown);
    world.subscribe::<KdFloorDoor, DoorStateChanged>(|world, entity, event| {
        on_state_changed(world, entity, event.state);
    });
    world.subscribe::<KdFloorDoor, EntParentChanged>(on_parent_changed);
    world.subscribe::<KdFloorDoor, SignalReceived>(on_signal);
}

fn direction(world: &World, entity: Entity) -> DoorState {
    world.get::<Door>(entity).map_or(DoorState::Closed, |door| door.state)
}

fn set_soft_fixtures(world: &mut World, entity: Entity) {
    if let Some(mut fixtures) = world.get_mut::<Fixtures>(entity) {
        if !fixtures.fixtures.values().any(|fixture| fixture.hard) {
            return;
        }
        for fixture in fixtures.fixtures.values_mut() {
            fixture.hard = false;
        }
        world.refresh_fixtures(entity);
    }
}

fn apply_here(world: &mut World, entity: Entity, change: FloorChange) {
    let Some(position) = tiles::grid_position(world, entity) else {
        return;
    };
    if let Some(mut component) = world.get_mut::<KdFloorDoor>(entity) {
        component.last_grid_position = Some(position);
    }
    tiles::apply(world, entity, position, change);
}

fn on_startup(world: &mut World, entity: Entity, _: &mut ComponentStartup) {
    set_soft_fixtures(world, entity);
    let state = direction(world, entity);
    let Some(mut component) = world.get_mut::<KdFloorDoor>(entity) else {
        return;
    };
    let change = component.policy.start(state);
    if !component.policy.hide_visually_only && component.policy.always_hide_tiles {
        component.stored_tiles.clear();
    }
    apply_here(world, entity, change);
}

fn on_state_changed(world: &mut World, entity: Entity, state: DoorState) {
    let Some(mut component) = world.get_mut::<KdFloorDoor>(entity) else {
        return;
    };
    let old = component.policy.last_state;
    let has_stored = !component.stored_tiles.is_empty();
    let change = component.policy.change_state(state, has_stored);
    let soften = component.policy.hide_visually_only
        || state == DoorState::Closed
        || (state == DoorState::Open && old != DoorState::Open);
    apply_here(world, entity, change);
    if soften {
        set_soft_fixtures(world, entity);
    }
}

fn on_parent_changed(world: &mut World, entity: Entity, _: &mut EntParentChanged) {
    if !world.get::<MetaData>(entity).is_some_and(|meta| meta.started && !meta.terminating()) {
        return;
    }
    let Some(component) = world.get::<KdFloorDoor>(entity) else {
        return;
    };
    if !component.policy.hide_visually_only {
        return;
    }
    if tiles::grid_position(world, entity).is_none()
        && let Some(previous) = component.last_grid_position
        && tiles::grid_is_live(world, previous.parent)
    {
        if world.set_coordinates(entity, previous, None).is_ok() {
            world.anchor(entity);
        }
        return;
    }
    let change = HatchPolicy::visual_floor_at_start(direction(world, entity));
    apply_here(world, entity, change);
}

fn on_shutdown(world: &mut World, entity: Entity, _: &mut ComponentShutdown) {
    let Some(component) = world.get::<KdFloorDoor>(entity) else {
        return;
    };
    if !component.policy.hide_visually_only || component.stored_tiles.is_empty() {
        return;
    }
    if let Some(position) = tiles::grid_position(world, entity).or(component.last_grid_position) {
        tiles::apply(world, entity, position, FloorChange::Restore);
    }
}

fn on_signal(world: &mut World, entity: Entity, event: &mut SignalReceived) {
    match event.port.as_str() {
        "Open" => {
            doors::try_open(world, entity, None, false);
        }
        "Close" => {
            doors::try_close(world, entity, None);
        }
        "Toggle" => {
            doors::try_toggle(world, entity, None);
        }
        _ => (),
    }
}
