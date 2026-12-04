//! Лента _CE начинает движение вперёд при появлении питания, останавливается без него.
//! Источник: Content.Server/_CE/Conveyor/{CEConveyorComponent,CEConveyorSystem}.cs,
//! KingdomDream @ bb84097c31a1bab3c6d1712fb9aab865ca1e56c4.
//! Нет пока: переноса сборки обоих вариантов лестничного конвейера.

use astrocore_ecs::{EventWorldExt, RegistryWorldExt};
use bevy_ecs::{component::Component, entity::Entity, world::World};
use serde::{Deserialize, Serialize};

use crate::{Side, conveyor::{Conveyor, ConveyorState, set_state}, power::PowerChanged};

#[derive(Component, Default, Deserialize, Serialize)]
struct CEConveyor {}

fn on_power(world: &mut World, entity: Entity, event: &mut PowerChanged) {
    let Some(mut conveyor) = world.get_mut::<Conveyor>(entity) else { return; };
    conveyor.powered = event.powered;
    let state = if event.powered { ConveyorState::Forward } else { ConveyorState::Off };
    set_state(world, entity, state);
}

pub(crate) fn install(world: &mut World, side: Side) {
    world.register_data_component::<CEConveyor>();
    if side.is_server() {
        world.subscribe::<CEConveyor, PowerChanged>(on_power);
    }
}

#[cfg(test)]
mod tests;
