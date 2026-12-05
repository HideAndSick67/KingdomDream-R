//! Content.Shared/Power/EntitySystems/SharedBatterySystem.API.cs и
//! Content.Shared/_CE/MagicEnergy/Systems/CEMagicEnergySystem.cs, KingdomDream @ bb84097c31a1bab3c6d1712fb9aab865ca1e56c4.
//! События живут до записи нового заряда, как у исходной батареи.

use astrocore_ecs::EventWorldExt;
use bevy_ecs::{entity::Entity, world::World};

use crate::{Side, power::Battery};

mod damage;

#[derive(Clone, Copy, Debug)]
pub(crate) struct EnergyOvercharge {
    pub(crate) excess: f32,
}

#[derive(Clone, Copy, Debug)]
struct EnergyDeficit {
    missing: f32,
}

pub(crate) fn before_change(world: &mut World, entity: Entity, amount: f32) {
    let Some(battery) = world.get::<Battery>(entity) else { return; };
    let requested = battery.last_charge + amount;
    if amount > 0.0 && requested > battery.max_charge {
        let excess = requested - battery.max_charge;
        world.raise(entity, &mut EnergyOvercharge { excess });
    } else if amount < 0.0 && requested < 0.0 {
        world.raise(entity, &mut EnergyDeficit { missing: -requested });
    }
}

pub(crate) fn install(world: &mut World, side: Side) {
    damage::install(world, side);
}

#[cfg(test)]
#[path = "magic_energy_tests.rs"]
mod tests;
