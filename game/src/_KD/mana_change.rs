//! Эффект реагентов CP14ManaChange из Content.Shared/_KD/ReagentEffect/CP14ManaChange.cs,
//! KingdomDream @ bb84097c31a1bab3c6d1712fb9aab865ca1e56c4.
//! В оригинале ScaleByQuantity использует объём всего раствора, не отдельного реагента.

use std::sync::Arc;

use bevy_ecs::{entity::Entity, world::World};

use crate::{
    battery::change_charge_with_safety,
    entity_effects::{EffectKind, EffectsWorldExt, flag, number},
    fixed_point::FixedPoint2,
    power::Battery,
    power_cell::{self, PowerCellSlot},
    solution_container::SolutionComponent,
};

#[derive(Debug)]
struct ManaChange {
    delta: f32,
    safe: bool,
    scale_by_quantity: bool,
}

fn delta_for(mana: f32, scale: f32, volume: Option<FixedPoint2>, by_quantity: bool) -> f32 {
    let scale = match volume {
        None => FixedPoint2::new(1),
        Some(volume) if by_quantity => volume.scale(scale),
        Some(_) => FixedPoint2::from_f32(scale),
    };
    scale.scale(mana).float()
}

impl EffectKind for ManaChange {
    fn apply(&self, world: &mut World, target: Entity, scale: f32, _: Option<Entity>) {
        if world.get::<Battery>(target).is_none() {
            return;
        }
        let volume = world.get::<SolutionComponent>(target).map(|state| state.solution.volume);
        let delta = delta_for(self.delta, scale, volume, self.scale_by_quantity);
        change_charge_with_safety(world, target, delta, self.safe);
        if world.get::<PowerCellSlot>(target).is_some() {
            // Оригинал пытается потратить -delta отдельно из батарейки слота.
            // Если delta положительна, TryUseCharge не меняет заряд батарейки.
            power_cell::try_use_charge(world, target, -delta, None);
        }
    }
}

pub(super) fn install(world: &mut World) {
    world.register_effect("CP14ManaChange", |node| {
        Some(Arc::new(ManaChange {
            delta: number(node, "manaDelta").filter(|v| v.is_finite())?,
            safe: flag(node, "safe").unwrap_or(false),
            scale_by_quantity: flag(node, "scaleByQuantity").unwrap_or(false),
        }))
    });
}

#[cfg(test)]
mod tests;
