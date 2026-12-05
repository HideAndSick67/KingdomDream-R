//! Content.Shared/{_KD/Wounds/SharedKDWoundsSystem,_Shitmed/Targeting/{TargetingComponent,
//! SharedTargetingSystem}}.cs, KingdomDream @ bb84097c31a1bab3c6d1712fb9aab865ca1e56c4.
//! Серверный расчёт исхода на конкретной цели: нет пока HUD, синхронизации выбора,
//! уведомлений и автоматического применения исхода в DamageModify.

mod odds;

use std::collections::BTreeMap;

use astrocore_console::{CVarDef, CVarFlags, ConfigWorldExt};
use astrocore_ecs::{GameRng, RegistryWorldExt};
use bevy_ecs::{component::Component, entity::Entity, world::World};
use serde::{Deserialize, Serialize};

use crate::standing::StandingWorldExt;

use super::{BodyZone, Integrity, Wounds};

const FLAGS: CVarFlags = CVarFlags::SERVER.union(CVarFlags::REPLICATED);
const GRAZE_MULTIPLIER: CVarDef<f32> = CVarDef::new(
    "kd.wounds.graze_multiplier", 1.0, FLAGS, "Множитель шанса касательного попадания.",
);
const GRAZE_STREAK_BONUS: CVarDef<f32> = CVarDef::new(
    "kd.wounds.graze_streak_bonus", 0.015, FLAGS, "Поправка за каждый полный промах подряд.",
);

#[derive(Clone, Debug, Component, Deserialize, Serialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Targeting {
    pub target: BodyZone,
    pub auto_heal: bool,
    pub target_odds: BTreeMap<BodyZone, f32>,
    pub body_status: BTreeMap<BodyZone, Integrity>,
    pub swap_sound: String,
}

impl Default for Targeting {
    fn default() -> Self {
        use BodyZone::*;
        let odds = [
            (Head, 0.1), (Torso, 0.3), (Groin, 0.1),
            (LeftArm, 0.1), (LeftHand, 0.05), (RightArm, 0.1), (RightHand, 0.05),
            (LeftLeg, 0.1), (LeftFoot, 0.05), (RightLeg, 0.1), (RightFoot, 0.05),
        ];
        Self {
            target: Torso, auto_heal: false, target_odds: odds.into_iter().collect(),
            body_status: odds.into_iter().map(|(part, _)| (part, Integrity::Healthy)).collect(),
            swap_sound: "/Audio/Effects/toggleoncombat.ogg".to_owned(),
        }
    }
}

pub(super) fn install(world: &mut World) {
    world.register_data_component_as::<Targeting>("Targeting");
    world.register_cvar(&GRAZE_MULTIPLIER);
    world.register_cvar(&GRAZE_STREAK_BONUS);
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HitOutcome { Direct(BodyZone), Graze(BodyZone), Miss }

#[derive(Clone, Copy, Debug)]
pub struct HitRoll {
    pub downed: bool,
    pub has_origin: bool,
    pub force_miss: Option<bool>,
    pub force_graze: Option<bool>,
    pub neck_to_head: Option<bool>,
    pub graze_multiplier: f32,
    pub graze_streak_bonus: f32,
}

impl Default for HitRoll {
    fn default() -> Self {
        Self {
            downed: false, has_origin: true, force_miss: None, force_graze: None, neck_to_head: None,
            graze_multiplier: 1.0, graze_streak_bonus: 0.015,
        }
    }
}

pub fn manual_zone(rng: &mut GameRng) -> BodyZone {
    // GetRandomBodyPart выбирает равномерно из GetValidParts. TargetOdds — отдельные данные.
    *rng.pick(&odds::RANDOM_PARTS).expect("список постоянный и непустой")
}

pub fn choose_hit(
    aimed: BodyZone, streak: &mut i32, roll: HitRoll, rng: &mut GameRng,
) -> HitOutcome {
    let miss = roll.force_miss.unwrap_or_else(|| !(roll.downed || rng.prob(odds::hit_chance(aimed))));
    let mut zone = aimed;
    if miss {
        let graze = || ((odds::graze_chance(aimed) + *streak as f32 * roll.graze_streak_bonus.max(0.0))
            * roll.graze_multiplier.max(0.0)).clamp(0.0, 1.0);
        let connects = roll.force_graze.unwrap_or_else(|| {
            roll.force_miss != Some(true) && rng.prob(graze())
        });
        if !connects {
            if roll.has_origin { *streak = streak.saturating_add(1); }
            return HitOutcome::Miss;
        }
        zone = rng.pick(odds::graze_parts(aimed)).copied().unwrap_or(BodyZone::Torso);
    }
    if roll.has_origin { *streak = 0; }
    if zone == BodyZone::Neck {
        zone = if roll.neck_to_head.unwrap_or_else(|| rng.prob(0.5)) {
            BodyZone::Head
        } else {
            BodyZone::Torso
        };
    }
    if miss { HitOutcome::Graze(zone) } else { HitOutcome::Direct(zone) }
}

/// Вызвать только для положительного игрового урона по субъекту с KDWounds.
/// Как в C#: прицел берётся с источника; прочий урон выбирает зону без промаха.
pub fn choose_target_for_damage(world: &mut World, target: Entity, origin: Option<Entity>) -> Option<HitOutcome> {
    let mut streak = world.get::<Wounds>(target)?.graze_miss_streak;
    let aimed = origin.and_then(|entity| world.get::<Targeting>(entity)).map(|targeting| targeting.target);
    let roll = HitRoll {
        downed: world.is_down(target), has_origin: origin.is_some(),
        force_miss: aimed.is_none().then_some(false),
        graze_multiplier: world.cvar(&GRAZE_MULTIPLIER),
        graze_streak_bonus: world.cvar(&GRAZE_STREAK_BONUS),
        ..HitRoll::default()
    };
    let outcome = {
        let mut rng = world.get_resource_mut::<GameRng>()?;
        let zone = aimed.unwrap_or_else(|| manual_zone(&mut rng));
        choose_hit(zone, &mut streak, roll, &mut rng)
    };
    if let Some(mut wounds) = world.get_mut::<Wounds>(target)
        && wounds.graze_miss_streak != streak
    {
        wounds.graze_miss_streak = streak;
    }
    Some(outcome)
}

#[cfg(test)]
mod tests;
