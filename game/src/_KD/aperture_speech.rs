//! Слышимость источника снизу по KDZLevelsSpeakingSystem.cs
//! (Content.Server/_KD/ZLevels/Chat, KingdomDream @ bb84097c31a1bab3c6d1712fb9aab865ca1e56c4).
//! Нет пока: голоса сверху в режиме LookUp/StairPreviewUp и отдельного ретранслятора _CE.

use astrocore_console::{CVarDef, CVarFlags, ConfigWorldExt};
use astrocore_ecs::EventWorldExt;
use astrocore_map::{MapCoordinates, MapWorldExt, Transform, TransformWorldExt};
use astrocore_net::Session;
use bevy_ecs::{entity::Entity, world::World};

use crate::Side;
use crate::chat::{ExpandIcChatRecipients, GhostHearing, RecipientData};
use crate::examine::in_range_unoccluded;

const ENABLED: CVarDef<bool> = CVarDef::new(
    "kd.zlevels.enabled",
    true,
    CVarFlags::SERVER.union(CVarFlags::REPLICATED),
    "Межэтажные правила КД.",
);

fn expand(world: &mut World, event: &mut ExpandIcChatRecipients) {
    if !world.cvar(&ENABLED) || !event.voice_range.is_finite() || event.voice_range <= 0.0 {
        return;
    }
    let Some(source) = world.map_coordinates(event.source) else {
        return;
    };
    if !source.position.is_finite() {
        return;
    }
    let Some(upper) = source.z.checked_add(1) else {
        return;
    };
    let Some(map) = world.map_entity(source.map) else {
        return;
    };
    // Один и тот же ближайший проём для всех слушателей. Как в КД, по геометрии тайлов.
    let Some(opening) = super::aperture_audio::nearest(world, map, upper, source.position) else {
        return;
    };
    let opening = MapCoordinates::on_level(source.map, opening, upper);

    for (session, session_data) in world.query::<(Entity, &Session)>().iter(world) {
        if event.recipients.contains_key(&session) {
            continue;
        }
        let Some(listener) = session_data.attached else {
            continue;
        };
        let Some(here) = world.map_coordinates(listener) else {
            continue;
        };
        if here.map != source.map || here.z != upper || !here.position.is_finite() {
            continue;
        }
        let distance = source.position.distance(here.position);
        if distance >= event.voice_range {
            continue;
        }
        let grid = world.get::<Transform>(listener).and_then(Transform::grid);
        if !in_range_unoccluded(world, here, opening, event.voice_range, grid) {
            continue;
        }
        event.recipients.insert(
            session,
            RecipientData {
                range: distance,
                observer: world.get::<GhostHearing>(listener).is_some(),
                hide_chat_override: None,
            },
        );
    }
}

pub(super) fn install(world: &mut World, side: Side) {
    world.register_cvar(&ENABLED);
    if side.is_server() {
        world.subscribe_broadcast::<ExpandIcChatRecipients>(expand);
    }
}
