//! Разрушение растения после снятия с якоря.
//! Источник: Content.Shared/_CE/Farming/CESharedFarmingSystem.cs, OnAnchorStateChanged
//! @ bb84097c31a1bab3c6d1712fb9aab865ca1e56c4.
//! Нет пока: проверки растений, уже расставленных на карте при её загрузке.

use astrocore_ecs::EventWorldExt;
use astrocore_map::AnchorStateChanged;
use bevy_ecs::world::World;

use crate::destructible::{destroy_entity, is_destroyed};

use super::growth::Plant;

pub(super) fn install(world: &mut World) {
    world.subscribe::<Plant, AnchorStateChanged>(|world, entity, event| {
        // Смена родителя и удаление тоже посылают AnchorStateChanged в Astrocore.
        // Не запускаем разрушение повторно и не считаем перенос грида выкапыванием.
        if !event.anchored && !event.detaching && !is_destroyed(world, entity) {
            destroy_entity(world, entity);
        }
    });
}
