//! KDZoneWounds, KDWoundType, TargetBodyPart, TargetIntegrity: исходное состояние и шкала зоны.

use std::collections::BTreeMap;

use bevy_ecs::component::Component;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Ord, PartialOrd, Deserialize, Serialize)]
pub enum BodyZone {
    Head, Neck, Torso, Groin,
    LeftArm, LeftHand, RightArm, RightHand,
    LeftLeg, LeftFoot, RightLeg, RightFoot,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Ord, PartialOrd, Deserialize, Serialize)]
pub enum WoundKind { Blunt, Slash, Puncture, Burn }

impl WoundKind {
    pub const ALL: [Self; 4] = [Self::Blunt, Self::Slash, Self::Puncture, Self::Burn];

    pub(super) fn index(self) -> usize {
        match self { Self::Blunt => 0, Self::Slash => 1, Self::Puncture => 2, Self::Burn => 3 }
    }

    pub fn from_damage(id: &str) -> Option<Self> {
        Some(match id {
            "Blunt" => Self::Blunt,
            "Slash" => Self::Slash,
            "Piercing" => Self::Puncture,
            "Heat" | "Cold" | "Shock" | "Caustic" => Self::Burn,
            _ => return None,
        })
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct WoundTypes(u8);

impl WoundTypes {
    pub fn only(kind: WoundKind) -> Self { Self(1 << kind.index()) }
    pub fn has(self, kind: WoundKind) -> bool { self.0 & (1 << kind.index()) != 0 }
    pub(super) fn add(&mut self, kind: WoundKind) { self.0 |= 1 << kind.index(); }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Serialize)]
pub enum Integrity {
    Healthy, LightlyWounded, SomewhatWounded, ModeratelyWounded, HeavilyWounded,
    CriticallyWounded, Severed, Dead, Disabled,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Deserialize, Serialize)]
#[serde(default, rename_all = "camelCase")]
pub struct ZoneWounds {
    pub blunt_severity: f32,
    pub slash_severity: f32,
    pub puncture_severity: f32,
    pub burn_severity: f32,
    pub severed: bool,
    pub gibbed: bool,
    pub sewn: bool,
    pub sutured: bool,
    pub regrow_progress: f32,
}

impl ZoneWounds {
    pub fn severity(self, kind: WoundKind) -> f32 {
        match kind {
            WoundKind::Blunt => self.blunt_severity, WoundKind::Slash => self.slash_severity,
            WoundKind::Puncture => self.puncture_severity, WoundKind::Burn => self.burn_severity,
        }
    }

    fn severity_mut(&mut self, kind: WoundKind) -> &mut f32 {
        match kind {
            WoundKind::Blunt => &mut self.blunt_severity, WoundKind::Slash => &mut self.slash_severity,
            WoundKind::Puncture => &mut self.puncture_severity, WoundKind::Burn => &mut self.burn_severity,
        }
    }

    pub fn add_severity(&mut self, kind: WoundKind, amount: f32) {
        let severity = self.severity_mut(kind);
        *severity = (*severity + amount).clamp(0.0, 1.0);
        if amount > 0.0 && matches!(kind, WoundKind::Slash | WoundKind::Puncture) {
            self.sutured = false;
        }
    }

    pub fn heal(&mut self, types: WoundTypes, amount: f32) {
        for kind in WoundKind::ALL {
            if types.has(kind) {
                let severity = self.severity_mut(kind);
                *severity = (*severity - amount).max(0.0);
            }
        }
    }

    pub fn total(self) -> f32 {
        self.blunt_severity + self.slash_severity + self.puncture_severity + self.burn_severity
    }

    pub fn bleeding(self) -> bool {
        !self.sutured && (self.slash_severity > 0.1 || self.puncture_severity > 0.1)
    }

    pub fn functional_missing(self) -> bool { self.severed || self.gibbed || self.sewn }

    pub fn integrity(self) -> Integrity {
        let worst = self.blunt_severity.max(self.slash_severity).max(self.puncture_severity).max(self.burn_severity);
        if self.severed { Integrity::Severed }
        else if worst <= 0.01 { Integrity::Healthy }
        else if worst <= 0.25 { Integrity::LightlyWounded }
        else if worst <= 0.5 { Integrity::SomewhatWounded }
        else if worst <= 0.75 { Integrity::ModeratelyWounded }
        else if worst <= 1.0 { Integrity::HeavilyWounded }
        else { Integrity::CriticallyWounded }
    }
}

#[derive(Clone, Debug, Component, Deserialize, Serialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Wounds {
    pub zones: BTreeMap<BodyZone, ZoneWounds>,
    pub sever_threshold: f32,
    pub sever_min_hit_severity: f32,
    pub gib_threshold: f32,
    pub torso_gib_threshold: f32,
    pub impact_blood: String,
    pub crawl_speed_modifier: f32,
    pub graze_miss_streak: i32,
}

impl Default for Wounds {
    fn default() -> Self {
        Self {
            zones: BTreeMap::new(), sever_threshold: 0.8, sever_min_hit_severity: 0.15,
            gib_threshold: 1.4, torso_gib_threshold: 2.2,
            impact_blood: "KDHumanImpactBlood".to_owned(), crawl_speed_modifier: 0.4,
            graze_miss_streak: 0,
        }
    }
}
