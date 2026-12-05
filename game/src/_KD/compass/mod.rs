//! Компас жизни: Content.{Server,Shared,Client}/_KD/Compass,
//! KingdomDream @ bb84097c31a1bab3c6d1712fb9aab865ca1e56c4.
//! Нет пока: собственных прототипов крестов без оригинального crause.rsi.
//! Вместо передачи координат в PVS компас реплицирует только поворот стрелки.

use astrocore_ecs::RegistryWorldExt;
use astrocore_math::{Angle, Vec2};
use astrocore_net::NetEventWorldExt;
use bevy_ecs::{component::Component, entity::Entity, world::World};
use serde::{Deserialize, Serialize};

use crate::Side;

const ARROW: &str = "KDCompass.Arrow";
const DOT: &str = "KDCompass.Dot";
const PAGE_SIZE: usize = 8;

#[derive(Component, Debug, Default, Deserialize, Serialize)]
#[serde(default, rename_all = "camelCase")]
struct KDCompass {
    #[serde(skip)]
    target: Option<Entity>,
}

#[derive(Component, Debug, Default, Deserialize, Serialize)]
#[serde(default, rename_all = "camelCase")]
struct KDCross {
    prestigious: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Serialize)]
enum Status {
    Alive,
    Wounded,
    Critical,
    Dead,
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize)]
struct Row {
    name: String,
    status: Status,
    selected: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize)]
struct CompassPage {
    id: u64,
    page: u32,
    more: bool,
    rows: Vec<Row>,
}

#[derive(Clone, Copy, Debug, Deserialize, Serialize)]
enum Choice {
    Page(u32),
    Select(u8),
    Clear,
    Close,
}

#[derive(Clone, Copy, Debug, Deserialize, Serialize)]
struct CompassChoice {
    id: u64,
    page: u32,
    action: Choice,
}

#[derive(Clone, Copy, Debug, Deserialize, Serialize)]
struct CompassClose {
    id: u64,
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Needle {
    Hidden,
    Dot,
    Arrow(Angle),
}

fn needle(source: Vec2, target: Vec2, same_deck: bool) -> Needle {
    if !source.is_finite() || !target.is_finite() {
        return Needle::Hidden;
    }
    let delta = target - source;
    if !same_deck || source.floor() == target.floor() || delta.length_squared() <= 0.25 {
        Needle::Dot
    } else {
        Needle::Arrow(Angle::from_world_vec(delta) - Angle(std::f32::consts::PI))
    }
}

mod server;
#[cfg(feature = "client")]
mod view;
#[cfg(feature = "client")]
pub use view::CompassUiPlugin;
#[cfg(test)]
mod tests;

pub(super) fn install(world: &mut World, side: Side) {
    world.register_data_component::<KDCompass>();
    world.register_data_component::<KDCross>();
    world.register_net_event::<CompassPage>();
    world.register_net_event::<CompassChoice>();
    world.register_net_event::<CompassClose>();
    if side.is_server() {
        server::install(world);
    }
    #[cfg(feature = "client")]
    if !side.is_server() {
        view::install(world);
    }
}
