//! Управление взглядом вверх. Источник: CEZLevelViewerComponent.cs,
//! CESharedZLevelsSystem.View.cs и CEZLevelsSystem.View.cs, KingdomDream
//! @ bb84097c31a1bab3c6d1712fb9aab865ca1e56c4.
//! Нет пока: автопросмотра лестницы, взгляда вниз и клиентского предсказания.

use astrocore_ecs::{EventWorldExt, MapInit};
use astrocore_map::{MapWorldExt, MoveEvent, TransformWorldExt, UpperLevelView, open_upper_level};
use astrocore_net::{Actor, PlayerAttached, PlayerDetached};
use bevy_ecs::{component::Component, entity::Entity, world::World};

use crate::Side;
use crate::actions::{ActionEvent, ActionsWorldExt};
use crate::examine::loc;
use crate::popups::{PopupType, PopupWorldExt};

use super::network;

const PROTOTYPE: &str = "CEActionToggleLookUp";

#[derive(Component)]
struct LevelViewer {
    action: Entity,
}

fn can_look_up(world: &World, viewer: Entity) -> bool {
    world.map_coordinates(viewer).is_some_and(|at| {
        world.map_entity(at.map).is_some_and(|map| {
            open_upper_level(world, map, at.z, at.position).is_some()
        })
    })
}

fn notify(world: &mut World, viewer: Entity, key: &str) {
    let message = loc(world, key, &[]);
    world.popup_entity_for(&message, viewer, viewer, PopupType::SmallCaution);
}

pub(super) fn has_viewer(world: &World, entity: Entity) -> bool {
    world.get::<LevelViewer>(entity).is_some()
}

pub(super) fn disable(world: &mut World, viewer: Entity, feedback: bool) {
    if world.get::<UpperLevelView>(viewer).is_none() {
        return;
    }
    if let Ok(mut entity) = world.get_entity_mut(viewer) {
        entity.remove::<UpperLevelView>();
    }
    if let Some(action) = world.get::<LevelViewer>(viewer).map(|c| c.action) {
        world.set_toggled(action, false);
    }
    if feedback {
        notify(world, viewer, "kd-zlevel-look-up-disabled");
    }
}

fn detach(world: &mut World, viewer: Entity) {
    super::look_down::cancel(world, viewer);
    disable(world, viewer, false);
    if let Some(action) = world.get::<LevelViewer>(viewer).map(|c| c.action) {
        world.remove_action(viewer, action);
    }
    if let Ok(mut entity) = world.get_entity_mut(viewer) {
        entity.remove::<LevelViewer>();
    }
}

fn refresh(world: &mut World, viewer: Entity) {
    let on_network = world
        .map_coordinates(viewer)
        .is_some_and(|at| network::contains(world, at));
    if !on_network {
        detach(world, viewer);
        return;
    }
    if world.get::<LevelViewer>(viewer).is_none()
        && let Some(action) = world.add_action(viewer, PROTOTYPE, None)
    {
        world.entity_mut(viewer).insert(LevelViewer { action });
    }
    if world.get::<UpperLevelView>(viewer).is_some() && !can_look_up(world, viewer) {
        disable(world, viewer, true);
    }
}

fn toggle(world: &mut World, viewer: Entity, event: &mut ActionEvent) {
    if event.handled || event.kind != "CEToggleZLevelLookUpAction" || event.performer != viewer {
        return;
    }
    if !world
        .get::<LevelViewer>(viewer)
        .is_some_and(|component| component.action == event.action)
    {
        return;
    }
    event.handled = true;
    if world.get::<UpperLevelView>(viewer).is_some() {
        disable(world, viewer, true);
        return;
    }
    if !can_look_up(world, viewer) {
        notify(world, viewer, "kd-zlevel-look-up-fail");
        return;
    }
    super::look_down::cancel(world, viewer);
    world.entity_mut(viewer).insert(UpperLevelView);
    world.set_toggled(event.action, true);
    notify(world, viewer, "kd-zlevel-look-up-enabled");
}

pub(super) fn install(world: &mut World, side: Side) {
    if !side.is_server() {
        return;
    }
    world.subscribe::<Actor, PlayerAttached>(|world, viewer, _| refresh(world, viewer));
    world.subscribe::<Actor, MapInit>(|world, viewer, _| refresh(world, viewer));
    world.subscribe::<Actor, MoveEvent>(|world, viewer, _| refresh(world, viewer));
    world.subscribe::<LevelViewer, PlayerDetached>(|world, viewer, _| detach(world, viewer));
    world.subscribe::<LevelViewer, ActionEvent>(toggle);
}
