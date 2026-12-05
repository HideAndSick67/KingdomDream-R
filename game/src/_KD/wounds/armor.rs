//! Content.Shared/Armor/{ArmorComponent,SharedArmorSystem}.cs и
//! Content.Shared/_KD/Wounds/SharedKDWoundsSystem.cs,
//! KingdomDream @ bb84097c31a1bab3c6d1712fb9aab865ca1e56c4.
//! Рассчитывает защиту надетой брони для зоны без изменения общего сопротивления.
//! Нет пока: опускания масок (MaskComponent не перенесён) и строк осмотра.

use std::collections::BTreeMap;

use bevy_ecs::{entity::Entity, world::World};

use crate::{inventory::{SlotFlags, worn_items}, melee::Armor};

use super::{BodyZone, WoundKind, ZoneProtection};

pub type ArmorByZone = BTreeMap<BodyZone, f32>;
pub type ArmorByKind = BTreeMap<WoundKind, ArmorByZone>;

// GetKDZoneProtectionEvent.TargetSlots: без рук, карманов, пояса и рюкзака.
// Остальные биты совпадают с SlotFlags.cs, включая добавленные _CE слоты.
const ARMOR_SLOTS: SlotFlags = SlotFlags(
    SlotFlags::HEAD.0 | SlotFlags::MASK.0 | SlotFlags::EYES.0 | (1 << 3) | (1 << 7)
        | SlotFlags::OUTERCLOTHING.0 | (1 << 6) | (1 << 20) | (1 << 18) | (1 << 17)
        | (1 << 13) | SlotFlags::GLOVES.0 | (1 << 23) | (1 << 22) | (1 << 14) | (1 << 19),
);

/// Берёт максимум отдельно для базовой защиты и каждого типа по всей надетой одежде.
/// Если хотя бы одна вещь явно указала данный тип, даже 0, используется максимум по типу.
pub fn equipped_zone_protection(world: &World, target: Entity, zone: BodyZone) -> ZoneProtection {
    let items = worn_items(world, target, ARMOR_SLOTS);
    resolve_zone(items.into_iter().filter_map(|item| world.get::<Armor>(item)), zone)
}

fn resolve_zone<'a>(armor: impl IntoIterator<Item = &'a Armor>, zone: BodyZone) -> ZoneProtection {
    let mut base: f32 = 0.0;
    let mut typed: [Option<f32>; 4] = [None; 4];
    for piece in armor {
        if let Some(value) = piece.zone_protection.get(&zone) {
            base = base.max(*value);
        }
        for kind in WoundKind::ALL {
            if let Some(value) = piece.type_zone_protection.get(&kind).and_then(|zones| zones.get(&zone)) {
                let slot = &mut typed[kind.index()];
                *slot = Some(slot.unwrap_or(0.0).max(*value));
            }
        }
    }
    let protection = |kind: WoundKind| typed[kind.index()].unwrap_or(base).clamp(0.0, 1.0);
    ZoneProtection {
        blunt: protection(WoundKind::Blunt),
        slash: protection(WoundKind::Slash),
        puncture: protection(WoundKind::Puncture),
        burn: protection(WoundKind::Burn),
    }
}

#[cfg(test)]
mod tests;
