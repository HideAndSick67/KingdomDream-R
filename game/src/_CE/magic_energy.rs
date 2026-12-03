//! Событие CEEnergyOverchargeEvent: Content.Shared/Power/EntitySystems/SharedBatterySystem.API.cs,
//! KingdomDream @ bb84097c31a1bab3c6d1712fb9aab865ca1e56c4.
//! Нет пока: порта дефицита, урона, радиации и режима safe.

use astrocore_ecs::EventWorldExt;
use bevy_ecs::{entity::Entity, world::World};

use crate::power::Battery;

/// Положительная прибавка при уже почти полной батарее, до записи нового заряда.
#[derive(Clone, Copy, Debug)]
pub(crate) struct EnergyOvercharge {
    pub(crate) excess: f32,
}

pub(crate) fn before_add(world: &mut World, entity: Entity, amount: f32) {
    if amount <= 0.0 {
        return;
    }
    let Some(battery) = world.get::<Battery>(entity) else {
        return;
    };
    let excess = battery.last_charge + amount - battery.max_charge;
    if excess > 0.0 {
        world.raise(entity, &mut EnergyOvercharge { excess });
    }
}
