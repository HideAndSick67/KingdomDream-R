//! Content.Shared/_KD/Eyes/{KDEyesComponent,KDEyeProtectionComponent,KDEyesCVars}.cs и
//! Content.Server/_KD/Eyes/KDEyesSystem.cs, KingdomDream @ bb84097c31a1bab3c6d1712fb9aab865ca1e56c4.
//! Ранение одного глаза при попадании в голову, защита экипировкой, восстановление.
//! Нет пока: затемнения поля зрения, значков глаз и мигания.

use astrocore_console::{CVarDef, CVarFlags, ConfigWorldExt};
use astrocore_ecs::{EventWorldExt, GameRng, RegistryWorldExt};
use astrocore_net::NetRegistryWorldExt;
use bevy_ecs::{component::Component, entity::Entity, world::World};
use serde::{Deserialize, Serialize};

use crate::{
    Side, damage::Rejuvenate, inventory::{SlotFlags, worn_items}, wounds::{BodyZone, Impact},
};

const FLAGS: CVarFlags = CVarFlags::SERVER.union(CVarFlags::REPLICATED);
const HIT_CHANCE: CVarDef<f32> = CVarDef::new("kd.eyes.hit_chance", 0.10, FLAGS, "Шанс повредить глаз при ранении головы.");
const DAMAGE_PER_HIT: CVarDef<f32> = CVarDef::new("kd.eyes.damage_per_hit", 15.0, FLAGS, "Урон одному глазу при успешном попадании.");
const GEAR: SlotFlags = SlotFlags(SlotFlags::HEAD.0 | SlotFlags::MASK.0 | SlotFlags::EYES.0);

#[derive(Component, Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub(crate) struct EyeHealth {
    pub max_eye_hp: f32,
    pub left_eye_hp: f32,
    pub right_eye_hp: f32,
    pub blind_half_angle: f32,
}

impl Default for EyeHealth {
    fn default() -> Self {
        Self { max_eye_hp: 30.0, left_eye_hp: 30.0, right_eye_hp: 30.0, blind_half_angle: 60.0 }
    }
}

impl EyeHealth {
    pub(crate) fn fully_blind(self) -> bool { self.left_eye_hp <= 0.0 && self.right_eye_hp <= 0.0 }

    // Синхронные данные для будущего конуса зрения. Отрисовка пока не подключена.
    #[allow(dead_code)]
    pub(crate) fn cone_halves(self, angle: f32) -> (f32, f32) {
        if self.fully_blind() { return (0.0, 0.0); }
        let half = angle * 0.5;
        (
            if self.left_eye_hp <= 0.0 { half.min(self.blind_half_angle) } else { half },
            if self.right_eye_hp <= 0.0 { half.min(self.blind_half_angle) } else { half },
        )
    }

    fn damage_eye(&mut self, left: bool, damage: f32) {
        let hp = if left { &mut self.left_eye_hp } else { &mut self.right_eye_hp };
        *hp = (*hp - damage).max(0.0);
    }
}

#[derive(Component, Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
struct EyeProtection {
    protection: f32,
}

impl Default for EyeProtection {
    fn default() -> Self { Self { protection: 0.5 } }
}

fn hit_chance(base: f32, protect: impl Iterator<Item = f32>) -> f32 {
    let strongest = protect.fold(0.0_f32, f32::max).clamp(0.0, 1.0);
    (base * (1.0 - strongest)).clamp(0.0, 1.0)
}

fn on_impact(world: &mut World, target: Entity, event: &mut Impact) {
    if event.zone != BodyZone::Head || world.get::<EyeHealth>(target).is_none_or(|eyes| eyes.fully_blind()) {
        return;
    }
    let gear = worn_items(world, target, GEAR);
    let chance = hit_chance(world.cvar(&HIT_CHANCE), gear.into_iter()
        .filter_map(|item| world.get::<EyeProtection>(item).map(|gear| gear.protection)));
    let left = {
        let Some(mut rng) = world.get_resource_mut::<GameRng>() else { return; };
        if !rng.prob(chance) { return; }
        rng.prob(0.5)
    };
    let damage = world.cvar(&DAMAGE_PER_HIT);
    if let Some(mut eyes) = world.get_mut::<EyeHealth>(target) {
        eyes.damage_eye(left, damage);
    }
}

pub(super) fn install(world: &mut World, side: Side) {
    world.register_data_component_as::<EyeHealth>("KDEyes");
    world.register_data_component_as::<EyeProtection>("KDEyeProtection");
    world.register_net_serde::<EyeHealth>();
    world.register_net_serde::<EyeProtection>();
    world.register_cvar(&HIT_CHANCE);
    world.register_cvar(&DAMAGE_PER_HIT);
    if !side.is_server() { return; }
    world.subscribe::<EyeHealth, Impact>(on_impact);
    world.subscribe::<EyeHealth, Rejuvenate>(|world, target, _| {
        if let Some(mut eyes) = world.get_mut::<EyeHealth>(target) {
            eyes.left_eye_hp = eyes.max_eye_hp;
            eyes.right_eye_hp = eyes.max_eye_hp;
        }
    });
}

#[cfg(test)]
mod tests;
