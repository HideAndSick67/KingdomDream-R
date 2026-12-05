//! Content.{Server,Shared}/_KD/Animation/KDJump{EmoteSystem,AnimationComponent}.cs,
//! KingdomDream @ bb84097c31a1bab3c6d1712fb9aab865ca1e56c4.
//! Обычные KDJump и KDHop на месте; сервер не сдвигает тело или его коллайдер.
//! Нет пока: отдельной анимации слоёв тела и одежды, других поз.

use astrocore_ecs::{EventWorldExt, LifecycleWorldExt, RegistryWorldExt};
use astrocore_net::{Appearance, AppearanceValue, AppearanceWorldExt};
use bevy_ecs::{component::Component, entity::Entity, world::World};
use serde::{Deserialize, Serialize};

use crate::{Side, chat::EmoteEvent};

const KEY: &str = "kdJumpAnimation.sequence";

#[derive(Component, Debug, Default, Deserialize, Serialize)]
struct KDJumpAnimation {}

fn on_emote(world: &mut World, entity: Entity, event: &mut EmoteEvent) {
    if event.handled {
        return;
    }
    let hop_bit = match event.emote.as_str() {
        "KDJump" => 0,
        "KDHop" => 1,
        _ => return,
    };
    // Младший бит хранит вид движения, остальные отличают повторные эмоции.
    let previous = match world.appearance(entity, KEY) {
        Some(AppearanceValue::Int(n)) => *n,
        _ => 0,
    };
    if world.get::<Appearance>(entity).is_none() {
        world.add_comp(entity, Appearance::default());
    }
    let cue = (previous & !1).wrapping_add(2) | hop_bit;
    event.handled = world.set_appearance(entity, KEY, cue);
}

pub(super) fn install(world: &mut World, side: Side) {
    world.register_data_component::<KDJumpAnimation>();
    if side.is_server() {
        world.subscribe::<KDJumpAnimation, EmoteEvent>(on_emote);
    }
    #[cfg(feature = "client")]
    if !side.is_server() {
        view::install(world);
    }
}

#[cfg(any(feature = "client", test))]
mod motion;
#[cfg(feature = "client")]
mod view;
