//! Слой box_core из ItemMapper в оригинальном frame.yml (KingdomDream
//! @ bb84097c31a1bab3c6d1712fb9aab865ca1e56c4). Общий ItemMapper пока не портирован.

use astrocore_client::Sprite;
use astrocore_ecs::{EventWorldExt, MapInit};
use astrocore_map::{EntInsertedIntoContainer, EntRemovedFromContainer};
use astrocore_net::{AppearanceChange, AppearanceValue, AppearanceWorldExt};
use bevy_ecs::{entity::Entity, world::World};

use crate::Side;

use super::machine_board::MachineBoard;
use super::machine_frame::{BOARD, MachineFrame, installed_board};

const CORE_VISIBLE: &str = "CE.MachineFrame.CoreVisible";
const CORE_LAYER: &str = "box_core";

fn set_core_state(world: &mut World, frame: Entity) {
    let visible = installed_board(world, frame).is_some_and(|board| world.get::<MachineBoard>(board).is_some());
    world.set_appearance(frame, CORE_VISIBLE, visible);
}

fn apply_core_state(world: &mut World, frame: Entity) {
    let visible = matches!(world.appearance(frame, CORE_VISIBLE), Some(AppearanceValue::Bool(true)));
    if let Some(mut sprite) = world.get_mut::<Sprite>(frame)
        && let Some(index) = sprite.layer_index(CORE_LAYER)
        && sprite.layers[index].visible != visible
    {
        sprite.layers[index].visible = visible;
    }
}

pub(super) fn install(world: &mut World, side: Side) {
    if side.is_server() {
        world.subscribe::<MachineFrame, MapInit>(|world, frame, _| set_core_state(world, frame));
        world.subscribe::<MachineFrame, EntInsertedIntoContainer>(|world, frame, event| {
            if event.container.as_ref() == BOARD {
                set_core_state(world, frame);
            }
        });
        world.subscribe::<MachineFrame, EntRemovedFromContainer>(|world, frame, event| {
            if event.container.as_ref() == BOARD {
                set_core_state(world, frame);
            }
        });
    } else {
        world.subscribe::<MachineFrame, AppearanceChange>(|world, frame, _| apply_core_state(world, frame));
    }
}
