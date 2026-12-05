//! Content.Shared/_KD/StatusEffect/{Systems/KDDamageModifierStatusEffectSystem,
//! Components/KDDamageModifierStatusEffectComponent,CP14ApplySpellStatusEffectSystem}.cs,
//! KingdomDream @ bb84097c31a1bab3c6d1712fb9aab865ca1e56c4.
//! Временные множители урона со статус-эффектов КД и старых прототипов CP14.
//! Нет пока: заклинания брони и периодических эффектов заклинаний.

use std::collections::BTreeMap;

use astrocore_ecs::{EventWorldExt, RegistryWorldExt};
use bevy_ecs::{component::Component, entity::Entity, world::World};
use serde::{Deserialize, Serialize};

use crate::{
    Side,
    damage::{DamageModify, DamageSpecifier},
    status_effect::{StatusEffect, StatusEffectRelayed, relay_event},
};

#[derive(Debug, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
struct Modifiers {
    global_defence: f32,
    defence: Option<BTreeMap<String, f32>>,
}

impl Default for Modifiers {
    fn default() -> Self {
        Self { global_defence: 1.0, defence: None }
    }
}

impl Modifiers {
    fn apply(&self, damage: &mut DamageSpecifier) {
        for (kind, amount) in &mut damage.types {
            if self.global_defence.is_finite() && self.global_defence != 1.0 {
                *amount = amount.scale(self.global_defence);
            }
            if let Some(factor) = self.defence.as_ref().and_then(|terms| terms.get(kind))
                && factor.is_finite() && *factor != 1.0
            {
                // Два умножения в том же порядке и с той же точностью FixedPoint2, что в КД.
                *amount = amount.scale(*factor);
            }
        }
    }
}

#[derive(Component, Debug, Serialize, Deserialize)]
#[serde(transparent)]
struct KDDamageModifierStatusEffect(Modifiers);

#[derive(Component, Debug, Serialize, Deserialize)]
#[serde(transparent)]
struct CP14DamageModifierStatusEffect(Modifiers);

fn is_active(world: &World, effect: Entity, target: Entity) -> bool {
    world.get::<StatusEffect>(effect)
        .is_some_and(|status| status.applied && status.applied_to == Some(target))
}

pub(super) fn install(world: &mut World, side: Side) {
    world.register_data_component::<KDDamageModifierStatusEffect>();
    world.register_data_component::<CP14DamageModifierStatusEffect>();
    if !side.is_server() {
        return;
    }
    relay_event::<DamageModify>(world);
    world.subscribe::<KDDamageModifierStatusEffect, StatusEffectRelayed<DamageModify>>(|world, effect, event| {
        if is_active(world, effect, event.applied_to)
            && let Some(config) = world.get::<KDDamageModifierStatusEffect>(effect)
        {
            config.0.apply(&mut event.args.damage);
        }
    });
    world.subscribe::<CP14DamageModifierStatusEffect, StatusEffectRelayed<DamageModify>>(|world, effect, event| {
        if is_active(world, effect, event.applied_to)
            && let Some(config) = world.get::<CP14DamageModifierStatusEffect>(effect)
        {
            config.0.apply(&mut event.args.damage);
        }
    });
}

#[cfg(test)]
mod tests;
