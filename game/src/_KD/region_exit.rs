//! Content.{Server,Shared,Client}/_KD/RegionExit, KingdomDream @ bb84097c31a1bab3c6d1712fb9aab865ca1e56c4.
//! Оригинальное подтверждение перед удалением тела; закрытие равно «Остаться».
//! Нет пока: системного запроса внимания к окну, если клиент не в фокусе.

use std::collections::HashMap;

use astrocore_ecs::{EventWorldExt, LifecycleWorldExt, RegistryWorldExt};
use astrocore_loc::LocArg;
use astrocore_net::{NetEvent, NetEventWorldExt, NetTarget, PlayerDisconnected, Session};
use bevy_ecs::{component::Component, entity::Entity, resource::Resource, world::World};
use serde::{Deserialize, Serialize};

use crate::{
    Side,
    examine::loc,
    ghost,
    mind::{self, Mind},
    popups::{PopupType, PopupWorldExt},
    step_trigger::{StepTriggerAttempt, StepTriggeredOn},
};

#[derive(Component, Debug, Default, Deserialize, Serialize)]
#[serde(default, rename_all = "camelCase")]
struct KDRegionExit {
    region_name: String,
}

#[derive(Debug, Clone, Copy, Deserialize, Serialize)]
struct RegionExitPrompt {
    id: u64,
}

#[derive(Debug, Clone, Copy, Deserialize, Serialize)]
struct RegionExitChoice {
    id: u64,
    leave: bool,
}

#[derive(Debug, Clone, Copy)]
struct Pending {
    id: u64,
    marker: Entity,
    body: Entity,
    mind: Entity,
}

#[derive(Resource, Default)]
struct PendingExits {
    next: u64,
    by_session: HashMap<Entity, Pending>,
}

impl PendingExits {
    fn accept(&mut self, session: Entity, id: u64) -> Option<Pending> {
        if self.by_session.get(&session)?.id != id {
            return None;
        }
        self.by_session.remove(&session)
    }
}

fn stepped(world: &mut World, marker: Entity, event: &mut StepTriggeredOn) {
    let body = event.tripper;
    if world.get::<ghost::Ghost>(body).is_some() {
        return;
    }
    let Some(mind) = mind::mind_of(world, body) else { return; };
    let Some(user) = world.get::<Mind>(mind).and_then(|mind| {
        (mind.owned_entity == Some(body)).then_some(mind.user_id).flatten()
    }) else { return; };
    let Some(session) = mind::session_of_user(world, user) else { return; };
    if !world.get::<Session>(session).is_some_and(|s| s.attached == Some(body)) {
        return;
    }
    let mut pending = world.resource_mut::<PendingExits>();
    if pending.by_session.contains_key(&session) {
        return;
    }
    pending.next = pending.next.wrapping_add(1);
    let id = pending.next;
    pending.by_session.insert(session, Pending { id, marker, body, mind });
    world.send_net_event(NetTarget::Session(session), &RegionExitPrompt { id });
}

fn choose(world: &mut World, event: &mut NetEvent<RegionExitChoice>) {
    let Some(session) = event.session else { return; };
    let Some(pending) = world.resource_mut::<PendingExits>().accept(session, event.event.id) else {
        return;
    };
    if !event.event.leave {
        return;
    }
    let (Some(marker), Some(session_state), Some(mind_state)) = (
        world.get::<KDRegionExit>(pending.marker),
        world.get::<Session>(session),
        world.get::<Mind>(pending.mind),
    ) else { return; };
    if session_state.attached != Some(pending.body)
        || mind_state.user_id != Some(session_state.user_id)
        || mind_state.owned_entity != Some(pending.body)
        || !world.is_alive(pending.body)
    {
        return;
    }
    let region = if marker.region_name.is_empty() { "this region" } else { &marker.region_name }.to_owned();
    let Some(at) = mind::grid_or_map_coordinates(world, pending.body) else { return; };
    let Some(ghost) = ghost::spawn_ghost(world, pending.mind, Some(at), false) else { return; };
    if !world.get::<Mind>(pending.mind).is_some_and(|mind| mind.owned_entity == Some(ghost)) {
        return;
    }
    world.queue_delete(pending.body);
    let text = loc(world, "kd-region-exit-gone", &[("region", LocArg::from(region))]);
    world.popup_entity_for(&text, ghost, ghost, PopupType::Small);
}

pub(super) fn install(world: &mut World, side: Side) {
    world.register_data_component::<KDRegionExit>();
    world.register_net_event::<RegionExitPrompt>();
    world.register_net_event::<RegionExitChoice>();
    if side.is_server() {
        world.init_resource::<PendingExits>();
        world.subscribe::<KDRegionExit, StepTriggerAttempt>(|_, _, event| {
            event.continues = true;
        });
        world.subscribe::<KDRegionExit, StepTriggeredOn>(stepped);
        world.subscribe_net_event::<RegionExitChoice>(choose);
        world.subscribe_broadcast::<PlayerDisconnected>(|world, event| {
            world.resource_mut::<PendingExits>().by_session.remove(&event.session);
        });
    }
    #[cfg(feature = "client")]
    if !side.is_server() {
        view::install(world);
    }
}

#[cfg(feature = "client")]
#[path = "region_exit_view.rs"]
mod view;
#[cfg(feature = "client")]
pub use view::RegionExitUiPlugin;

#[cfg(test)]
#[path = "region_exit_tests.rs"]
mod tests;
