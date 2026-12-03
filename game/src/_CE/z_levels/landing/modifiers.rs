//! CESafeFalling, CESoftPaws и CEFallingDamage, KingdomDream
//! @ bb84097c31a1bab3c6d1712fb9aab865ca1e56c4.
//! Нет пока: предсказанного на клиенте сообщения (используется серверное).

use std::collections::BTreeSet;

use astrocore_ecs::{EventWorldExt, RegistryWorldExt};
use bevy_ecs::{component::Component, entity::Entity, world::World};
use serde::{Deserialize, Serialize};

use crate::{
    Side,
    damage::{DamageSpecifier, DamageableWorldExt},
    examine::loc,
    popups::{PopupType, PopupWorldExt},
    standing::StandingWorldExt,
};

pub struct FallingDamage {
    pub faller: Entity,
    pub speed: f32,
    pub damage_multiplier: f32,
    pub stun_multiplier: f32,
}

pub struct FallingOnTargets {
    pub speed: f32,
    pub damage_multiplier: f32,
    pub stun_multiplier: f32,
}

pub struct TargetsUnderFaller {
    pub speed: f32,
    pub targets: BTreeSet<Entity>,
}

pub struct FellOn {
    pub faller: Entity,
    pub speed: f32,
}

#[derive(Component, Clone, Default, Deserialize, Serialize)]
#[serde(default, rename_all = "camelCase")]
struct SafeFalling {
    damage_multiplier: f32,
    stun_multiplier: f32,
}

#[derive(Component, Clone, Deserialize, Serialize)]
#[serde(default, rename_all = "camelCase")]
struct SoftPaws {
    max_speed_limit: f32,
    damage_multiplier: f32,
    stun_multiplier: f32,
    damage_hard_fall_multiplier: f32,
    stun_hard_fall_multiplier: f32,
}

impl Default for SoftPaws {
    fn default() -> Self {
        Self {
            max_speed_limit: 1.0,
            damage_multiplier: 0.0,
            stun_multiplier: 0.0,
            damage_hard_fall_multiplier: 0.5,
            stun_hard_fall_multiplier: 0.5,
        }
    }
}

#[derive(Component, Clone, Deserialize, Serialize)]
struct HazardOnLanding {
    damage: DamageSpecifier,
}

pub(super) fn install(world: &mut World, side: Side) {
    world.register_data_component_as::<SafeFalling>("CESafeFalling");
    world.register_data_component_as::<SoftPaws>("CESoftPaws");
    world.register_data_component_as::<HazardOnLanding>("CEFallingDamage");
    if !side.is_server() {
        return;
    }
    world.subscribe::<SafeFalling, FallingDamage>(|world, entity, event| {
        if let Some(safe) = world.get::<SafeFalling>(entity) {
            event.damage_multiplier *= safe.damage_multiplier;
            event.stun_multiplier *= safe.stun_multiplier;
        }
    });
    world.subscribe::<SoftPaws, FallingDamage>(|world, entity, event| {
        if world.is_down(entity) {
            return;
        }
        let Some(paws) = world.get::<SoftPaws>(entity) else {
            return;
        };
        let (damage, stun, text, kind) = if event.speed <= paws.max_speed_limit {
            (paws.damage_multiplier, paws.stun_multiplier, "ce-soft-paws", PopupType::Small)
        } else {
            (
                paws.damage_hard_fall_multiplier,
                paws.stun_hard_fall_multiplier,
                "ce-soft-paws-too-high",
                PopupType::SmallCaution,
            )
        };
        event.damage_multiplier *= damage;
        event.stun_multiplier *= stun;
        let message = loc(world, text, &[]);
        world.popup_entity_for(&message, entity, entity, kind);
    });
    world.subscribe::<HazardOnLanding, FellOn>(|world, entity, event| {
        if let Some(terrain) = world.get::<HazardOnLanding>(entity) {
            let damage = terrain.damage.scale(event.speed);
            world.change_damage(event.faller, &damage, false, true, Some(entity));
        }
    });
}
