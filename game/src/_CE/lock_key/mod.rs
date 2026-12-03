//! Профили ключей и замков: Content.Shared/_CE/LockKey и Content.Server/_CE/LockKey,
//! KingdomDream @ bb84097c31a1bab3c6d1712fb9aab865ca1e56c4.
//! Нет пока: записи опыта вора и редакторов профиля.

mod editors;
mod embedding;
mod interaction;
mod latch;
pub(crate) use latch::has_directional_latch;
mod lockpick;
mod shapes;

use astrocore_audio::{AudioParams, SoundSpecifier};
use astrocore_ecs::RegistryWorldExt;
use astrocore_net::NetRegistryWorldExt;
use bevy_ecs::{component::Component, world::World};
use serde::{Deserialize, Serialize};

use crate::Side;

#[derive(Component, Clone, Debug, Default, Deserialize, Serialize)]
#[serde(default, rename_all = "camelCase")]
struct Key {
    shape: Vec<i32>,
    auto_generate_shape: Option<String>,
}

#[derive(Component, Clone, Debug, Deserialize, Serialize)]
#[serde(default, rename_all = "camelCase")]
struct ShapedLock {
    shape: Vec<i32>,
    lock_pick_status: i32,
    auto_generate_shape: Option<String>,
    can_embedded: bool,
    embed_sound: SoundSpecifier,
    embed_delay: f64,
}

impl Default for ShapedLock {
    fn default() -> Self {
        Self {
            shape: Vec::new(),
            lock_pick_status: 0,
            auto_generate_shape: None,
            can_embedded: false,
            embed_sound: SoundSpecifier::path("/Audio/_CE/Effects/lockpick_use.ogg")
                .with_params(AudioParams {
                    volume: 0.5,
                    variation: Some(0.05),
                    ..Default::default()
                }),
            embed_delay: 2.0,
        }
    }
}

#[derive(Component, Clone, Debug, Default, Deserialize, Serialize)]
struct UniversalKey {}

#[derive(Component, Clone, Debug, Default, Deserialize, Serialize)]
struct KeyRing {}

#[derive(Component, Clone, Debug, Deserialize, Serialize)]
struct RandomLock {
    length: i32,
}

pub(crate) fn install(world: &mut World, side: Side) {
    world.register_data_component_as::<Key>("CEKey");
    world.register_data_component_as::<ShapedLock>("CELock");
    world.register_data_component_as::<UniversalKey>("CEKeyUniversal");
    world.register_data_component_as::<KeyRing>("CEKeyRing");
    world.register_data_component_as::<RandomLock>("CELockRandomShape");
    world.register_net_serde::<Key>();
    world.register_net_serde::<ShapedLock>();
    editors::install(world, side);
    latch::install(world, side);
    lockpick::install(world, side);
    if side.is_server() {
        shapes::install(world);
        interaction::install(world);
        embedding::install(world);
    }
}
