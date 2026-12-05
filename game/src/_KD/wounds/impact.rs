//! SharedKDWoundsSystem.ApplyDamageWounds: часть после выбора зоны и проверки попадания.
//! Порог отделения — только рекомендация вызывающему коду, не имитация удаления сущности.

use astrocore_math::Vec2;

use crate::damage::DamageSpecifier;

use super::state::{BodyZone, WoundKind, WoundTypes, Wounds};

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ZoneProtection {
    pub blunt: f32,
    pub slash: f32,
    pub puncture: f32,
    pub burn: f32,
}

impl ZoneProtection {
    pub(super) fn for_kind(self, kind: WoundKind) -> f32 {
        let amount = match kind {
            WoundKind::Blunt => self.blunt, WoundKind::Slash => self.slash,
            WoundKind::Puncture => self.puncture, WoundKind::Burn => self.burn,
        };
        if amount.is_finite() { amount.clamp(0.0, 1.0) } else { 0.0 }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct RemovalAssessment {
    pub gib: bool,
    pub sever: bool,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Impact {
    pub zone: BodyZone,
    pub types: WoundTypes,
    /// Прирост до ограничения отдельных типов, как исходный SeverityDelta.
    pub severity_delta: f32,
    pub zone_total: f32,
    pub direction: Option<Vec2>,
    pub removal: RemovalAssessment,
}

pub fn record(
    wounds: &mut Wounds, part: BodyZone, damage: &DamageSpecifier, armor: ZoneProtection,
    severity_per_damage: f32, direction: Option<Vec2>, blast: bool,
) -> Option<Impact> {
    if wounds.zones.get(&part).is_some_and(|zone| zone.severed || zone.gibbed) { return None; }
    let mut totals = [0.0; 4];
    for (kind, amount) in &damage.types {
        if amount.float() > 0.0
            && let Some(kind) = WoundKind::from_damage(kind)
        {
            totals[kind.index()] += amount.float();
        }
    }
    let mut types = WoundTypes::default();
    let mut delta = 0.0;
    let mut max_armor: f32 = 0.0;
    let scale = severity_per_damage.max(0.0001);
    for kind in WoundKind::ALL {
        let protection = armor.for_kind(kind);
        let amount = totals[kind.index()] * scale * (1.0 - protection);
        if !amount.is_finite() || amount <= 0.0 { continue; }
        wounds.zones.entry(part).or_default().add_severity(kind, amount);
        types.add(kind);
        delta += amount;
        max_armor = max_armor.max(protection);
    }
    if delta <= 0.0 { return None; }
    let total = wounds.zones[&part].total();
    let torso = part == BodyZone::Torso;
    let gib = if torso { wounds.torso_gib_threshold } else { wounds.gib_threshold };
    let sufficient_hit = delta >= wounds.sever_min_hit_severity;
    let removal = RemovalAssessment {
        gib: sufficient_hit && (torso || !blast) && total >= gib * (1.0 + max_armor),
        sever: sufficient_hit && !torso && (types.has(WoundKind::Slash) || blast)
            && total >= wounds.sever_threshold * (1.0 + max_armor),
    };
    Some(Impact { zone: part, types, severity_delta: delta, zone_total: total, direction, removal })
}

#[cfg(test)]
mod tests;
