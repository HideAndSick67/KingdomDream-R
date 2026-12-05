//! Content.Shared/_KD/{ReagentEffect/CP14StaminaChange,EntityEffects/Effects/
//! KDStaminaChangeEntityEffectSystem}.cs, KingdomDream @ bb84097c31a1bab3c6d1712fb9aab865ca1e56c4.
//! Урон и восстановление выносливости: современный и исторический способы масштабирования.
//! Нет пока: отдельных подсказок справочника для этих двух эффектов.

use std::sync::Arc;

use bevy_ecs::{entity::Entity, world::World};

use crate::{
    entity_effects::{EffectKind, EffectsWorldExt, flag, number},
    solution_container::SolutionComponent,
    stamina::{Stamina, take_stamina_damage},
};

#[derive(Clone, Copy, Debug)]
enum Scaling {
    Modern,
    Legacy { by_quantity: bool },
}

#[derive(Debug)]
struct StaminaChange {
    delta: f32,
    scaling: Scaling,
}

impl StaminaChange {
    fn delta_at(&self, scale: f32, solution_volume: Option<f32>) -> f32 {
        self.delta * match self.scaling {
            Scaling::Modern => scale,
            Scaling::Legacy { by_quantity } => match solution_volume {
                Some(volume) if by_quantity => scale * volume,
                Some(_) => scale,
                None => 1.0,
            },
        }
    }
}

impl EffectKind for StaminaChange {
    fn apply(&self, world: &mut World, target: Entity, scale: f32, _: Option<Entity>) {
        if world.get::<Stamina>(target).is_none() {
            return;
        }
        let solution_volume = world.get::<SolutionComponent>(target).map(|solution| solution.solution.volume.float());
        let delta = self.delta_at(scale, solution_volume);
        if !delta.is_finite() || delta == 0.0 {
            return;
        }
        if delta < 0.0 {
            take_stamina_damage(world, target, -delta, None, None, false, None, false);
        } else if let Some(mut stamina) = world.get_mut::<Stamina>(target) {
            stamina.stamina_damage = (stamina.stamina_damage - delta).max(0.0);
        }
    }
}

pub(super) fn install(world: &mut World) {
    world.register_effect("CP14StaminaChange", |node| {
        let delta = number(node, "staminaDelta").filter(|number| number.is_finite())?;
        let scaling = Scaling::Legacy { by_quantity: flag(node, "scaleByQuantity").unwrap_or(false) };
        Some(Arc::new(StaminaChange { delta, scaling }))
    });
    world.register_effect("KDStaminaChange", |node| {
        let delta = number(node, "staminaDelta").filter(|number| number.is_finite())?;
        Some(Arc::new(StaminaChange { delta, scaling: Scaling::Modern }))
    });
}

#[cfg(test)]
mod tests;
