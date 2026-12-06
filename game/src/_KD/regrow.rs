//! Content.Shared/_KD/Regrow/KDRegrowEffects.cs и
//! Content.Shared/_KD/Wounds/{SharedKDWoundsSystem,KDWoundsCVars}.cs,
//! KingdomDream @ bb84097c31a1bab3c6d1712fb9aab865ca1e56c4.
//! Игровое зелье лечит существующие раны и восстанавливает здоровье обоих глаз.
//! Нет пока: восстановления отсутствующих частей тела, бонуса сна и рецепта.

use std::sync::Arc;

use astrocore_console::{CVarDef, CVarFlags, ConfigWorldExt};
use bevy_ecs::{entity::Entity, world::World};

use crate::{Side, entity_effects::{EffectKind, EffectsWorldExt, number}, wounds::heal_wounds_over_time};

use super::eye_injury::EyeHealth;

const SEVERITY_PER_UNIT: CVarDef<f32> = CVarDef::new(
    "kd.regrow.severity_heal_per_unit", 0.02,
    CVarFlags::SERVER.union(CVarFlags::REPLICATED),
    "Сколько тяжести игровой раны заживляет единица зелья.",
);

#[derive(Debug)]
struct RegrowWounds { amount: f32 }

impl EffectKind for RegrowWounds {
    fn apply(&self, world: &mut World, target: Entity, scale: f32, _: Option<Entity>) {
        let units = self.amount * scale;
        let severity = units * world.cvar(&SEVERITY_PER_UNIT).max(0.0);
        if units.is_finite() && units > 0.0 {
            heal_wounds_over_time(world, target, severity);
        }
    }
}

#[derive(Debug)]
struct HealEyes { amount: f32 }

fn restore_eye(hp: &mut f32, max: f32, heal: f32) {
    if *hp < max {
        *hp = (*hp + heal).min(max);
    }
}

impl EffectKind for HealEyes {
    fn apply(&self, world: &mut World, target: Entity, scale: f32, _: Option<Entity>) {
        let heal = self.amount * scale;
        if !heal.is_finite() || heal <= 0.0 { return; }
        if let Some(mut eyes) = world.get_mut::<EyeHealth>(target) {
            let max = eyes.max_eye_hp;
            restore_eye(&mut eyes.left_eye_hp, max, heal);
            restore_eye(&mut eyes.right_eye_hp, max, heal);
        }
    }
}

pub(super) fn install(world: &mut World, side: Side) {
    world.register_cvar(&SEVERITY_PER_UNIT);
    if !side.is_server() { return; }
    world.register_effect("KDRegrowWounds", |node| {
        Some(Arc::new(RegrowWounds { amount: number(node, "amount").unwrap_or(1.0) }))
    });
    world.register_effect("KDHealEyes", |node| {
        Some(Arc::new(HealEyes { amount: number(node, "amount").unwrap_or(1.5) }))
    });
}

#[cfg(test)]
mod tests;
