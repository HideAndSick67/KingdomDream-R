//! Content.Shared/_KD/Wounds/{SharedKDWoundsSystem,KDZoneWounds}.cs,
//! KingdomDream @ bb84097c31a1bab3c6d1712fb9aab865ca1e56c4.
//! Пересчёт кровопотери по открытым ранам после попадания, лечения и наложения швов.
//! Как в референсе, базовый Bloodstream.OnDamageChanged остаётся отдельным обработчиком.
//! Нет пока: предмета для швов и визуальных эффектов крови от конкретной раны.

use astrocore_ecs::EventWorldExt;
use bevy_ecs::{entity::Entity, world::World};

use crate::bloodstream::{Bloodstream, modify_bleed_amount};

use super::{Wounds, health_damage::has_server_wounds};

const BLEED_PER_SEVERITY: f32 = 2.0;

#[derive(Clone, Copy, Debug)]
pub struct WoundsSutured;

fn bleed_from_wounds(wounds: &Wounds) -> f32 {
    wounds.zones.values().copied().filter(|zone| zone.bleeding())
        .map(|zone| zone.slash_severity.max(zone.puncture_severity) * BLEED_PER_SEVERITY)
        .sum()
}

/// Источник устанавливает целевую скорость через штатную разницу; лимиты и индикатор остаются
/// ответственностью Bloodstream. Это не периодический сброс: только при изменениях нужных ран.
pub(super) fn refresh(world: &mut World, target: Entity) {
    if !has_server_wounds(world, target) { return; }
    let Some(current) = world.get::<Bloodstream>(target).map(|blood| blood.bleed_amount) else { return; };
    let Some(wounds) = world.get::<Wounds>(target) else { return; };
    let amount = bleed_from_wounds(wounds) - current;
    modify_bleed_amount(world, target, amount);
}

pub fn has_bleeding_wounds(world: &World, target: Entity) -> bool {
    world.get::<Wounds>(target).is_some_and(|wounds| wounds.zones.values().any(|zone| zone.bleeding()))
}

fn suture(wounds: &mut Wounds) -> bool {
    let mut changed = false;
    for zone in wounds.zones.values_mut().filter(|zone| zone.bleeding()) {
        zone.sutured = true;
        changed = true;
    }
    changed
}

/// TrySutureBleeding закрывает все текущие кровоточащие зоны, не леча сами раны.
pub fn try_suture_bleeding(world: &mut World, target: Entity) -> bool {
    if !has_server_wounds(world, target) { return false; }
    let changed = world.get_mut::<Wounds>(target).is_some_and(|mut wounds| suture(&mut wounds));
    if changed {
        refresh(world, target);
        world.raise(target, &mut WoundsSutured);
    }
    changed
}

#[cfg(test)]
mod tests;
