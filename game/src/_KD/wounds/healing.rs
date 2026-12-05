//! Content.Shared/{_KD/Wounds/{SharedKDWoundsSystem,KDZoneWounds},Medical/Healing/HealingSystem}.cs,
//! KingdomDream @ bb84097c31a1bab3c6d1712fb9aab865ca1e56c4.
//! Предмет лечит только одну зону, не запас здоровья. Авто ищет максимум лечимой тяжести.
//! Нет пока: опыта и коэффициента UniversalTopicalsHealModifier.

use astrocore_console::ConfigWorldExt;
use astrocore_ecs::{EventWorldExt, GameRng};
use bevy_ecs::{entity::Entity, world::World};

use crate::damage::DamageSpecifier;

use super::{BodyZone, SEVERITY_PER_DAMAGE, Targeting, WoundKind, WoundTypes, Wounds, ZoneWounds,
    health_damage::has_server_wounds, manual_zone};

#[derive(Clone, Copy, Debug)]
pub struct WoundsHealed {
    /// None при восстановлении со временем по нескольким зонам.
    pub zone: Option<BodyZone>,
}

pub fn healable_wound_types(damage: &DamageSpecifier) -> WoundTypes {
    let mut result = WoundTypes::default();
    for (id, amount) in &damage.types {
        if amount.float() < 0.0 && let Some(kind) = WoundKind::from_damage(id) {
            result.add(kind);
        }
    }
    result
}

fn severity_of(zone: ZoneWounds, types: WoundTypes) -> f32 {
    WoundKind::ALL.into_iter().filter(|kind| types.has(*kind)).map(|kind| zone.severity(kind)).sum()
}

fn most_wounded(wounds: &Wounds, types: WoundTypes) -> Option<BodyZone> {
    let mut best = None;
    let mut severity = 0.0;
    for (&part, &zone) in &wounds.zones {
        if zone.severed || zone.gibbed { continue; }
        let score = severity_of(zone, types);
        if score > severity {
            severity = score;
            best = Some(part);
        }
    }
    best
}

fn manual(world: &mut World, user: Entity) -> Option<BodyZone> {
    if let Some(targeting) = world.get::<Targeting>(user) {
        Some(targeting.target)
    } else {
        let mut rng = world.get_resource_mut::<GameRng>()?;
        Some(manual_zone(&mut rng))
    }
}

pub fn has_healable_wounds(world: &mut World, target: Entity, user: Entity, types: WoundTypes) -> bool {
    if types == WoundTypes::default() || world.get::<Wounds>(target).is_none() { return false; }
    if world.get::<Targeting>(user).is_some_and(|targeting| targeting.auto_heal) {
        return world.get::<Wounds>(target).and_then(|w| most_wounded(w, types)).is_some();
    }
    manual(world, user).and_then(|part| world.get::<Wounds>(target)?.zones.get(&part))
        .is_some_and(|zone| severity_of(*zone, types) > 0.0)
}

fn apply_zone(wounds: &mut Wounds, part: BodyZone, damage: &DamageSpecifier, scale: f32) -> f32 {
    let Some(zone) = wounds.zones.get_mut(&part) else { return 0.0; };
    if zone.severed || zone.gibbed || !scale.is_finite() || scale <= 0.0 { return 0.0; }
    let mut amount_by_kind = [0.0; 4];
    for (id, amount) in &damage.types {
        if amount.float() < 0.0 && let Some(kind) = WoundKind::from_damage(id) {
            amount_by_kind[kind.index()] -= amount.float();
        }
    }
    let mut healed = 0.0;
    for kind in WoundKind::ALL {
        let severity = amount_by_kind[kind.index()] * scale;
        if severity <= 0.0 { continue; }
        healed += zone.severity(kind).min(severity);
        zone.heal(WoundTypes::only(kind), severity);
    }
    healed / scale
}

pub fn heal_from_item(world: &mut World, target: Entity, user: Entity, damage: &DamageSpecifier) -> f32 {
    if !has_server_wounds(world, target) { return 0.0; }
    let types = healable_wound_types(damage);
    if types == WoundTypes::default() { return 0.0; }
    let Some(manual) = manual(world, user) else { return 0.0; };
    let auto = world.get::<Targeting>(user).is_some_and(|t| t.auto_heal);
    let scale = world.cvar(&SEVERITY_PER_DAMAGE);
    let (part, healed) = {
        let Some(mut wounds) = world.get_mut::<Wounds>(target) else { return 0.0; };
        let part = if auto { most_wounded(&wounds, types).unwrap_or(manual) } else { manual };
        (part, apply_zone(&mut wounds, part, damage, scale))
    };
    if healed > 0.0 {
        if types.has(WoundKind::Slash) || types.has(WoundKind::Puncture) {
            super::bleeding::refresh(world, target);
        }
        world.raise(target, &mut WoundsHealed { zone: Some(part) });
    }
    healed
}

pub fn heal_wounds_over_time(world: &mut World, target: Entity, severity: f32) {
    if !has_server_wounds(world, target) || !severity.is_finite() || severity <= 0.0 { return; }
    let mut changed = false;
    if let Some(mut wounds) = world.get_mut::<Wounds>(target) {
        let mut all = WoundTypes::default();
        for kind in WoundKind::ALL { all.add(kind); }
        for zone in wounds.zones.values_mut() {
            if zone.severed || zone.gibbed || zone.total() <= 0.0 { continue; }
            zone.heal(all, severity);
            changed = true;
        }
    }
    if changed {
        super::bleeding::refresh(world, target);
        world.raise(target, &mut WoundsHealed { zone: None });
    }
}

#[cfg(test)]
mod tests;
