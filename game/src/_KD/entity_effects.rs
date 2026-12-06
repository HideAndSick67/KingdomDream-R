//! Эффекты из Content.Shared/_KD/EntityEffects/Effects/{KDAddExperience,KDChargeChange}EntityEffectSystem.cs,
//! KingdomDream @ bb84097c31a1bab3c6d1712fb9aab865ca1e56c4.
//! Подключает теги оригинала к хранилищу опыта и внутренней батарее. Прототипы не меняет.

use std::sync::Arc;

use bevy_ecs::{entity::Entity, world::World};

use crate::{
    battery::change_charge_with_safety,
    ce::skill_points::{CeSkillStorage, experience},
    entity_effects::{EffectKind, EffectsWorldExt, flag, number},
    fixed_point::FixedPoint2,
    power::Battery,
};

#[derive(Debug)]
struct AddExperience {
    kind: String,
    amount: FixedPoint2,
}

impl EffectKind for AddExperience {
    fn apply(&self, world: &mut World, target: Entity, _: f32, user: Option<Entity>) {
        // Оригинальное событие поднимается на цели с CESkillStorage, но опыт получает пользователь.
        if let Some(user) = user
            && world.get::<CeSkillStorage>(target).is_some()
        {
            experience::try_add(world, user, &self.kind, self.amount);
        }
    }
}

#[derive(Debug)]
struct ChargeChange {
    delta: f32,
    safe: bool,
}

impl EffectKind for ChargeChange {
    fn apply(&self, world: &mut World, target: Entity, scale: f32, _: Option<Entity>) {
        if world.get::<Battery>(target).is_some() {
            change_charge_with_safety(world, target, self.delta * scale, self.safe);
        }
    }
}

pub(super) fn install(world: &mut World) {
    world.register_effect("KDAddExperience", |node| {
        Some(Arc::new(AddExperience {
            kind: node.get("experiencePointType")?.as_str()?.to_owned(),
            amount: FixedPoint2::from_f32(
                number(node, "experiencePointsAmount").filter(|v| v.is_finite())?,
            ),
        }))
    });
    world.register_effect("KDChargeChange", |node| {
        Some(Arc::new(ChargeChange {
            delta: number(node, "chargeDelta").unwrap_or(1.0),
            safe: flag(node, "safe").unwrap_or(false),
        }))
    });
}

#[cfg(test)]
mod tests;
