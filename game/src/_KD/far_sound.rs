//! Ближняя и дальняя дорожки одного звукового события КД.
//! Источник: `Content.Shared/_KD/FarSound/KDFarSoundComponent.cs` и
//! `Content.Server/_KD/FarSound/KDFarSoundSystem.cs` @ bb84097c31a1bab3c6d1712fb9aab865ca1e56c4.
//! Дальняя дорожка ограничена этажом: в оригинале этажи были отдельными картами.

use astrocore_audio::{AudioWorldExt, PlaySound, SoundSource, SoundSpecifier};
use astrocore_ecs::{EventWorldExt, RegistryWorldExt};
use astrocore_map::{MapCoordinates, TransformWorldExt};
use astrocore_net::{NetEventWorldExt, NetTarget, Session};
use bevy_ecs::{component::Component, entity::Entity, world::World};
use serde::{Deserialize, Serialize};

use crate::{Side, trigger::Trigger};

#[derive(Component, Debug, Clone, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
struct KdFarSound {
    close_sound: Option<SoundSpecifier>,
    far_sound: Option<SoundSpecifier>,
    far_range: f32,
}

impl Default for KdFarSound {
    fn default() -> Self {
        Self { close_sound: None, far_sound: None, far_range: 50.0 }
    }
}

fn in_range(source: MapCoordinates, listener: MapCoordinates, range: f32) -> bool {
    source.map == listener.map && source.z == listener.z
        && source.position.distance(listener.position) <= range
}

fn on_trigger(world: &mut World, entity: Entity, _: &mut Trigger) {
    let Some(config) = world.get::<KdFarSound>(entity).cloned() else { return; };
    let Some(at) = world.map_coordinates(entity) else { return; };

    if let Some(sound) = config.close_sound.as_ref() {
        world.play_at(sound, at, None);
    }

    let Some(sound) = config.far_sound.as_ref()
        .filter(|_| config.far_range.is_finite() && config.far_range >= 0.0) else { return; };
    let mut query = world.query::<(Entity, &Session)>();
    let recipients: Vec<_> = query.iter(world).filter_map(|(session, data)| {
        let listener = world.map_coordinates(data.attached?)?;
        in_range(at, listener, config.far_range).then_some(session)
    }).collect();
    if recipients.is_empty() {
        return;
    }

    // Одна выбранная запись для всех слушателей, как в одном вызове PlayGlobal.
    let Some((path, params)) = world.resolve_sound(sound) else { return; };
    let event = PlaySound { path, params, source: SoundSource::Global, stream: None };
    for session in recipients {
        world.send_net_event(NetTarget::Session(session), &event);
    }
}

pub(super) fn install(world: &mut World, side: Side) {
    world.register_data_component_as::<KdFarSound>("KDFarSound");
    if side.is_server() {
        world.subscribe::<KdFarSound, Trigger>(on_trigger);
    }
}

#[cfg(test)]
#[path = "far_sound_tests.rs"]
mod tests;
