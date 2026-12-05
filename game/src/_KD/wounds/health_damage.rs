//! Content.Shared/_KD/Wounds/SharedKDWoundsSystem.cs, KingdomDream @ bb84097c31a1bab3c6d1712fb9aab865ca1e56c4.
//! Серверный OnDamageModify: один выбор зоны, один слой брони, один расчёт раны.
//! Нет пока: веерного распределения взрыва, удаления частей тела и предсказания на клиенте.

use astrocore_map::TransformWorldExt;
use astrocore_math::Vec2;
use bevy_ecs::{entity::Entity, resource::Resource, world::World};

use crate::{
    damage::{DamageModify, DamageSpecifier},
    examine::loc,
    fixed_point::FixedPoint2,
    popups::{PopupType, PopupWorldExt},
};

use super::{
    HitOutcome, WoundKind, Wounds, ZoneProtection, apply_zoned_impact,
    choose_target_for_damage, equipped_zone_protection,
};

#[derive(Resource)]
struct ServerWounds;

pub(super) fn install_server(world: &mut World) {
    world.insert_resource(ServerWounds);
}

pub(super) fn has_server_wounds(world: &World, target: Entity) -> bool {
    world.get_resource::<ServerWounds>().is_some() && world.get::<Wounds>(target).is_some()
}

pub(crate) fn modify_health_damage(world: &mut World, target: Entity, event: &mut DamageModify) {
    if !has_server_wounds(world, target)
        || event.damage.total() <= FixedPoint2::ZERO
    {
        return;
    }

    let Some(hit) = choose_target_for_damage(world, target, event.origin) else {
        return;
    };
    let zone = match hit {
        HitOutcome::Miss => {
            event.damage.types.clear();
            notify_hit(world, target, "kd-wounds-small-limb-miss");
            return;
        }
        HitOutcome::Direct(zone) => zone,
        HitOutcome::Graze(zone) => {
            notify_hit(world, target, "kd-wounds-graze");
            zone
        }
    };

    let armor = equipped_zone_protection(world, target, zone);
    let absent = world.get::<Wounds>(target).and_then(|w| w.zones.get(&zone))
        .is_some_and(|part| part.severed || part.gibbed);
    let before_zone = event.damage.clone();
    scale_health_damage(&mut event.damage, armor, absent);
    if !absent {
        let direction = impact_direction(world, target, event.origin);
        let _ = apply_zoned_impact(world, target, zone, &before_zone, armor, direction, false);
    }
}

pub(super) fn scale_health_damage(damage: &mut DamageSpecifier, armor: ZoneProtection, absent: bool) {
    damage.types.retain(|id, amount| {
        if *amount <= FixedPoint2::ZERO {
            return true;
        }
        let Some(kind) = WoundKind::from_damage(id) else {
            return true;
        };
        if absent {
            return false;
        }
        let protection = armor.for_kind(kind);
        if protection > 0.0 {
            *amount = FixedPoint2::from_f32(amount.float() * (1.0 - protection));
        }
        *amount != FixedPoint2::ZERO
    });
}

fn notify_hit(world: &mut World, target: Entity, key: &str) {
    let message = loc(world, key, &[]);
    world.popup_entity(&message, target, PopupType::Small);
}

fn impact_direction(world: &mut World, target: Entity, origin: Option<Entity>) -> Option<Vec2> {
    let origin = origin.filter(|origin| *origin != target)?;
    let to = world.map_coordinates(target)?;
    let from = world.map_coordinates(origin)?;
    if to.map != from.map {
        return None;
    }
    let delta = to.position - from.position;
    let squared = delta.length_squared();
    (squared.is_finite() && squared >= 0.0001).then(|| delta / squared.sqrt())
}

#[cfg(test)]
mod tests;
