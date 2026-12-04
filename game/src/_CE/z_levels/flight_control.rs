//! Управление полётом и три действия владельца.
//! Референс: Content.Shared/_CE/ZLevels/Flight/CESharedZFlightSystem.Controllable.cs и
//! Content.Server/_CE/ZLevels/Flight/CEZFlightSystem.cs, KingdomDream
//! @ bb84097c31a1bab3c6d1712fb9aab865ca1e56c4.
//! Нет пока: клиентского предсказания и следа полёта.

use astrocore_ecs::{ComponentRemove, EventWorldExt, LifecycleWorldExt, MapInit, RegistryWorldExt};
use astrocore_map::TransformWorldExt;
use bevy_ecs::{component::Component, entity::Entity, world::World};
use serde::{Deserialize, Serialize};

use super::{components::CeZPhysics, flight, network, vehicle};
use crate::{
    Side,
    actions::{Action, ActionEvent, ActionsWorldExt, ensure_action},
    do_after::{DoAfterArgs, DoAfterDone, DoAfterWorldExt},
};

#[derive(Component, Debug, Clone, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
struct ControllableFlight {
    up_action_proto: String,
    down_action_proto: String,
    toggle_action_proto: String,
    start_flight_do_after: Option<f64>,
    #[serde(skip)]
    actions: [Option<Entity>; 3],
}

impl Default for ControllableFlight {
    fn default() -> Self {
        Self {
            up_action_proto: "CEActionZFlightUp".into(),
            down_action_proto: "CEActionZFlightDown".into(),
            toggle_action_proto: "CEActionZFlightToggle".into(),
            start_flight_do_after: None,
            actions: [None; 3],
        }
    }
}

#[derive(Debug, Clone, Copy)]
struct StartFlight;

fn update_actions(world: &mut World, entity: Entity, active: bool) {
    let Some([up, down, toggle]) = world.get::<ControllableFlight>(entity).map(|c| c.actions)
    else {
        return;
    };
    for action in [up, down].into_iter().flatten() {
        world.set_action_enabled(action, active);
    }
    if let Some(toggle) = toggle {
        world.set_toggled(toggle, active);
    }
}

fn map_init(world: &mut World, entity: Entity, _: &mut MapInit) {
    if world.get::<CeZPhysics>(entity).is_none() || !flight::has_flyer(world, entity) {
        return;
    }
    let Some(at) = world.map_coordinates(entity) else {
        return;
    };
    let Some(control) = world.get::<ControllableFlight>(entity).cloned() else {
        return;
    };
    flight::set_target_height(world, entity, at.z);
    let mut actions = control.actions;
    for (action, prototype) in actions.iter_mut().zip([
        &control.up_action_proto,
        &control.down_action_proto,
        &control.toggle_action_proto,
    ]) {
        if action.is_none() {
            *action = if vehicle::is_flight_vehicle(world, entity) {
                ensure_action(world, entity, None, prototype)
            } else {
                world.add_action(entity, prototype, None)
            };
        }
    }
    if let Some(mut control) = world.get_mut::<ControllableFlight>(entity) {
        control.actions = actions;
    }
    let active = flight::is_active(world, entity);
    update_actions(world, entity, active);
}

fn removed(world: &mut World, entity: Entity, _: &mut ComponentRemove) {
    let Some(actions) = world.get::<ControllableFlight>(entity).map(|c| c.actions) else {
        return;
    };
    for action in actions.into_iter().flatten() {
        if let Some(owner) = world.get::<Action>(action).and_then(|component| component.attached_entity) {
            world.remove_action(owner, action);
        }
        world.queue_delete(action);
    }
}

fn on_action(world: &mut World, entity: Entity, event: &mut ActionEvent) {
    let allowed = if vehicle::is_flight_vehicle(world, entity) {
        vehicle::operator(world, entity) == Some(event.performer)
    } else {
        event.performer == entity
    };
    if event.handled || !allowed || !flight::has_flyer(world, entity) {
        return;
    }
    let Some(control) = world.get::<ControllableFlight>(entity) else {
        return;
    };
    let [up, down, toggle] = control.actions;
    let duration = control.start_flight_do_after;
    let delta = match event.kind.as_str() {
        "CEZFlightActionUp" if up == Some(event.action) => 1,
        "CEZFlightActionDown" if down == Some(event.action) => -1,
        "ToggleActionEvent" if toggle == Some(event.action) => {
            if flight::is_active(world, entity) {
                flight::deactivate(world, entity);
            } else if let Some(delay) = duration.filter(|d| d.is_finite() && *d > 0.0) {
                flight::set_visuals(world, entity, true);
                let mut args = DoAfterArgs::new(entity, delay, None, None, Some(entity));
                args.break_on_damage = true;
                if !world.try_start_do_after(args, StartFlight).ok() {
                    flight::set_visuals(world, entity, false);
                }
            } else {
                flight::try_activate(world, entity);
            }
            event.handled = true;
            return;
        }
        _ => return,
    };
    if !flight::is_active(world, entity) {
        return;
    }
    if let Some(to) = world
        .map_coordinates(entity)
        .and_then(|from| network::offset(world, from, delta))
    {
        flight::set_target_height(world, entity, to.z);
        event.handled = true;
    }
}

fn done(world: &mut World, entity: Entity, event: &mut DoAfterDone<StartFlight>) {
    if event.cancelled || event.handled
        || (vehicle::is_flight_vehicle(world, entity) && vehicle::operator(world, entity).is_none())
    {
        if !flight::is_active(world, entity) {
            flight::set_visuals(world, entity, false);
        }
        return;
    }
    if !flight::try_activate(world, entity) && !flight::is_active(world, entity) {
        flight::set_visuals(world, entity, false);
    }
    event.handled = true;
}

pub(super) fn grant_actions(world: &mut World, entity: Entity, user: Entity) {
    if let Some(actions) = world.get::<ControllableFlight>(entity).map(|c| c.actions) {
        for action in actions.into_iter().flatten() {
            world.add_action_direct(user, action);
        }
    }
}

pub(super) fn revoke_actions(world: &mut World, entity: Entity, user: Entity) {
    if let Some(actions) = world.get::<ControllableFlight>(entity).map(|c| c.actions) {
        for action in actions.into_iter().flatten() {
            world.remove_action(user, action);
        }
    }
}

pub(super) fn install(world: &mut World, side: Side) {
    world.register_data_component_as::<ControllableFlight>("CEControllableFlight");
    if !side.is_server() {
        return;
    }
    world.subscribe::<ControllableFlight, MapInit>(map_init);
    world.subscribe::<ControllableFlight, ComponentRemove>(removed);
    world.subscribe::<ControllableFlight, ActionEvent>(on_action);
    world.subscribe::<ControllableFlight, DoAfterDone<StartFlight>>(done);
    world.subscribe::<ControllableFlight, flight::FlightStarted>(|world, entity, _| {
        update_actions(world, entity, true);
    });
    world.subscribe::<ControllableFlight, flight::FlightStopped>(|world, entity, _| {
        update_actions(world, entity, false);
    });
}
