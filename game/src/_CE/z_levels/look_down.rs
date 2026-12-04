//! Удержание F для взгляда вниз. Источники: KDZLevelShootingSystem.cs,
 //! CESharedZLevelsSystem.View.cs и Resources/keybinds.yml, KingdomDream
 //! @ bb84097c31a1bab3c6d1712fb9aab865ca1e56c4.
 //! Нет пока: отдельного режима межэтажной стрельбы на коротком нажатии.

use astrocore_data::{DataNode, parse_yaml};
use astrocore_ecs::{GameTime, GameWorldExt, Update};
use astrocore_input::{BoundKeyState, InputWorldExt};
use astrocore_map::{LowerLevelView, Map, MapGrid, MapWorldExt, TileCoord, TransformWorldExt, open_lower_view};
use astrocore_net::Actor;
use astrocore_physics::{CollisionGroups, Fixtures, Physics};
use bevy_ecs::{component::Component, entity::Entity, world::World};

use crate::Side;
use crate::content::groups;
use crate::doors::Door;
use crate::tag::TagWorldExt;

pub(crate) const KEY: &str = "KDToggleShootDownZLevel";
const HOLD_SECONDS: f64 = 0.5;

#[derive(Component)]
struct LookDownHold {
    started: f64,
}

pub(crate) fn add_default(config: &mut DataNode) {
    let Some(binds) = config.as_map_mut()
        .and_then(|root| root.get_mut("binds"))
        .and_then(DataNode::as_seq_mut)
    else {
        return;
    };
    if binds.iter().any(|bind| bind.get("function").and_then(DataNode::as_str) == Some(KEY)) {
        return;
    }
    if let Ok(node) = parse_yaml("{function: KDToggleShootDownZLevel, type: State, key: F}") {
        binds.push(node);
    }
}

fn blocks_view(world: &World, entity: Entity) -> bool {
    if world.has_tag(entity, "Window")
        || world.get::<Door>(entity).is_some_and(|door| !door.occludes)
        || world.get::<Physics>(entity).is_some_and(|body| !body.can_collide)
    {
        return false;
    }
    world.get::<Fixtures>(entity).is_some_and(|fixtures| {
        fixtures.fixtures.values().any(|fixture| {
            fixture.hard && fixture.layer.intersects(CollisionGroups(groups::OPAQUE))
        })
    })
}

fn can_look_down(world: &World, viewer: Entity) -> bool {
    let Some(at) = world.map_coordinates(viewer) else {
        return false;
    };
    let Some(map) = world.map_entity(at.map) else {
        return false;
    };
    let Some((_, opening)) = open_lower_view(world, viewer, map, at.z, at.position) else {
        return false;
    };
    world.get::<Map>(map).is_some_and(|m| m.grids().iter().all(|&grid| {
        let (Some(cells), Some(pose)) = (world.get::<MapGrid>(grid), world.world_transform(grid))
        else {
            return false;
        };
        let Some(z) = at.z.checked_sub(pose.level) else {
            return true;
        };
        let cell = TileCoord::containing(pose.to_local(opening), z);
        !cells.anchored_at(cell).iter().any(|&entity| blocks_view(world, entity))
    }))
}

pub(super) fn cancel(world: &mut World, viewer: Entity) {
    if let Ok(mut entity) = world.get_entity_mut(viewer) {
        entity.remove::<(LookDownHold, LowerLevelView)>();
    }
}

fn update(world: &mut World) {
    let now = world.resource::<GameTime>().cur_time().as_secs_f64();
    let viewers: Vec<_> = world.query::<(Entity, &LookDownHold)>()
        .iter(world)
        .map(|(entity, hold)| (entity, hold.started))
        .collect();
    for (viewer, start) in viewers {
        if world.get::<Actor>(viewer).is_none() {
            cancel(world, viewer);
        } else if now - start >= HOLD_SECONDS {
            if !can_look_down(world, viewer) {
                cancel(world, viewer);
            } else if world.get::<LowerLevelView>(viewer).is_none() {
                super::viewer::disable(world, viewer, false);
                world.entity_mut(viewer).insert(LowerLevelView);
            }
        }
    }
}

pub(super) fn install(world: &mut World, side: Side) {
    if !side.is_server() {
        return;
    }
    world.bind_input(KEY, |world, input| {
        let Some(viewer) = input.player else {
            return false;
        };
        if input.state == BoundKeyState::Up {
            cancel(world, viewer);
        } else if super::viewer::has_viewer(world, viewer) && world.get::<LookDownHold>(viewer).is_none() {
            let started = world.resource::<GameTime>().cur_time().as_secs_f64();
            world.entity_mut(viewer).insert(LookDownHold { started });
        }
        false
    });
    world.add_game_systems(Update, update);
}
