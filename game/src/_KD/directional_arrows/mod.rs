//! Content.Client/DirectionalArrowIndicator/{DirectionalArrowIndicatorComponent,DirectionalArrowIndicatorSystem}.cs,
//! KingdomDream @ bb84097c31a1bab3c6d1712fb9aab865ca1e56c4.
//! Стрелки только для осмотревшего сущность игрока. Оригинальные RSI и прототипы из SS14.
//! Нет пока: специальных правил отображения других типов целей вне водного течения.

use astrocore_ecs::{EventWorldExt, RegistryWorldExt};
use astrocore_math::{Angle, Vec2};
use astrocore_net::{NetEntity, NetEventWorldExt, NetTarget, Session};
use bevy_ecs::{component::Component, entity::Entity, world::World};
use serde::{Deserialize, Serialize};

use crate::{Side, examine::Examined};

#[cfg(feature = "client")]
const EDGE: f32 = 0.78125;
const MAX_ARROWS: usize = 16;

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(default, rename_all = "camelCase")]
struct Arrow {
    offset: Vec2,
    rotation: Angle,
    arrow_type: String,
}

impl Default for Arrow {
    fn default() -> Self {
        Self { offset: Vec2::ZERO, rotation: Angle::ZERO, arrow_type: "RedDirectionalArrowIndicator".into() }
    }
}

#[derive(Component, Debug, Deserialize, Serialize)]
#[serde(default, rename_all = "camelCase")]
struct DirectionalArrowIndicator {
    lifetime: f32,
    invert_rotation: bool,
    arrows: Vec<Arrow>,
}

impl Default for DirectionalArrowIndicator {
    fn default() -> Self {
        Self { lifetime: 2.0, invert_rotation: false, arrows: Vec::new() }
    }
}

#[derive(Clone, Debug, Deserialize, Serialize)]
struct ShowDirectionalArrows {
    target: NetEntity,
    lifetime: f32,
    invert_rotation: bool,
    arrows: Vec<Arrow>,
}

fn examined(world: &mut World, entity: Entity, event: &mut Examined) {
    let Some(target) = world.get::<NetEntity>(entity).copied() else { return };
    let mut clients = world.query::<(Entity, &Session)>();
    let Some(session) = clients.iter(world).find_map(|(s, info)| (info.attached == Some(event.examiner)).then_some(s))
    else { return };
    let Some(data) = world.get::<DirectionalArrowIndicator>(entity) else { return };
    if data.lifetime <= 0.0 || !data.lifetime.is_finite() {
        return;
    }
    let arrows = if data.arrows.is_empty() {
        vec![Arrow::default()]
    } else {
        data.arrows.iter().filter(|arrow| {
            arrow.offset.is_finite() && arrow.rotation.0.is_finite() && arrow.arrow_type.len() <= 64
        }).take(MAX_ARROWS).cloned().collect()
    };
    let cue = ShowDirectionalArrows {
        target, lifetime: data.lifetime, invert_rotation: data.invert_rotation, arrows,
    };
    world.send_net_event(NetTarget::Session(session), &cue);
}

pub(super) fn install(world: &mut World, side: Side) {
    world.register_data_component::<DirectionalArrowIndicator>();
    world.register_net_event::<ShowDirectionalArrows>();
    if side.is_server() {
        world.subscribe::<DirectionalArrowIndicator, Examined>(examined);
    }
    #[cfg(feature = "client")]
    if !side.is_server() {
        client::install(world);
    }
}

#[cfg(feature = "client")]
mod client;
