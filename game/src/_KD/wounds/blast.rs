//! Content.Server/Explosion/EntitySystems/ExplosionSystem.Processing.cs и
//! Content.Shared/_KD/Wounds/SharedKDWoundsSystem.cs,
//! KingdomDream @ bb84097c31a1bab3c6d1712fb9aab865ca1e56c4.
//! Общий урон от взрыва КД: после сопротивления взрыву, через броню торса ровно один раз.
//! Нет пока: раздачи ран по каждой фактически присутствующей части тела и последствий расчленения.

use bevy_ecs::{entity::Entity, world::World};

use crate::damage::{DamageSpecifier, DamageableWorldExt};

use super::{
    BodyZone, equipped_zone_protection,
    health_damage::{has_server_wounds, scale_health_damage},
};

/// Возвращает true, если урон обработан путём КД, в том числе при полной защите.
/// Нельзя пропускать его через обычные сопротивления и случайный выбор места попадания.
pub(crate) fn apply_blast_health(world: &mut World, target: Entity, damage: &DamageSpecifier) -> bool {
    if !has_server_wounds(world, target) {
        return false;
    }
    let mut health = damage.clone();
    let torso = equipped_zone_protection(world, target, BodyZone::Torso);
    scale_health_damage(&mut health, torso, false);
    // Референс не передаёт инициатора взрыва в событие урона КД.
    world.change_damage(target, &health, true, true, None);
    true
}

#[cfg(test)]
mod tests;
