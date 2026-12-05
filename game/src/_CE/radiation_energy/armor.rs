//! Inventory relay и осмотр CEEnergyRadiationArmor: Content.{Server,Shared}/_CE/MagicEnergy,
//! KingdomDream @ bb84097c31a1bab3c6d1712fb9aab865ca1e56c4. Карманы и предметы в руках не влияют на приток маны.

use astrocore_ecs::{EventWorldExt, RegistryWorldExt};
use astrocore_loc::LocArg;
use bevy_ecs::{component::Component, entity::Entity, world::World};
use serde::{Deserialize, Serialize};

use crate::{Side, examine::{Examined, loc}, inventory::{SlotFlags, worn_items}};

#[derive(Component, Debug, Deserialize, Serialize)]
#[serde(default)]
struct CEEnergyRadiationArmor {
    armor: f32,
}

impl Default for CEEnergyRadiationArmor {
    fn default() -> Self { Self { armor: 0.1 } }
}

pub(super) fn multiplier(world: &World, entity: Entity) -> f32 {
    worn_items(world, entity, SlotFlags::WITHOUT_POCKET).into_iter()
        .filter_map(|item| world.get::<CEEnergyRadiationArmor>(item))
        .fold(1.0, |remaining, piece| {
            if piece.armor.is_finite() && piece.armor > 0.0 {
                (remaining - piece.armor).max(0.0)
            } else {
                remaining
            }
        })
}

pub(super) fn install(world: &mut World, side: Side) {
    world.register_data_component::<CEEnergyRadiationArmor>();
    if side.is_server() {
        world.subscribe::<CEEnergyRadiationArmor, Examined>(|world, item, exam| {
            let Some(armor) = world.get::<CEEnergyRadiationArmor>(item).map(|a| a.armor) else { return; };
            if armor.is_finite() && armor > 0.0 {
                let percent = (armor.min(1.0) * 100.0).round_ties_even() as i64;
                exam.push_markup(loc(world, "ce-energy-armor-examined", &[("value", LocArg::from(percent))]), 0);
            }
        });
    }
}
