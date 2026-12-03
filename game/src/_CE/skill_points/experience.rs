//! Начисление опыта и треугольная кривая уровней из CESharedSkillSystem.cs и
//! Content.Shared/_KD/Skill/KDExperiencePointPrototype.cs, KingdomDream @ bb84097c31a1bab3c6d1712fb9aab865ca1e56c4.
//! Нет пока: экрана прогресса и остальных источников опыта.
use astrocore_prototypes::Prototypes;
use bevy_ecs::{entity::Entity, world::World};

use crate::fixed_point::FixedPoint2;

use super::CeSkillStorage;

pub(crate) fn try_add(world: &mut World, user: Entity, kind: &str, amount: FixedPoint2) -> bool {
    let Some(prototype) = world
        .get_resource::<Prototypes>()
        .and_then(|prototypes| prototypes.resolved_node("kdExperiencePoint", kind))
    else {
        return false;
    };
    let scale = match prototype.get("levelingUpScale") {
        None => Some(100.0),
        Some(node) => node.as_scalar().and_then(|scalar| scalar.text.parse::<f64>().ok()),
    };
    let Some(scale) = scale.filter(|scale| scale.is_finite() && *scale > 0.0) else {
        return false;
    };
    let Some(points_kind) = prototype.get("skillPointType").and_then(|node| node.as_str())
    else {
        return false;
    };
    let points_kind = points_kind.to_owned();
    let Some(mut storage) = world.get_mut::<CeSkillStorage>(user) else {
        return false;
    };
    let xp = storage.experience_points.entry(kind.to_owned()).or_default();
    let before = level(xp.double(), scale);
    *xp = FixedPoint2::from_cents(xp.0.saturating_add(amount.0));
    let earned = level(xp.double(), scale) - before;
    if earned > 0 {
        super::try_add(world, user, &points_kind, FixedPoint2::new(earned));
    }
    true
}

fn level(xp: f64, scale: f64) -> i32 {
    // Keep the reward representable as a FixedPoint2, even for a malformed tiny scale.
    let (mut low, mut high) = (0, i32::MAX / 100);
    while low < high {
        let mid = low + (high - low + 1) / 2;
        let n = f64::from(mid);
        if n * scale * (n + 1.0) / 2.0 <= xp {
            low = mid;
        } else {
            high = mid - 1;
        }
    }
    low
}

#[cfg(test)]
mod tests;
