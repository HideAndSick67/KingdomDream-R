//! CEEnergy{Overcharge,Deficit}Damage из Content.Shared/_CE/MagicEnergy,
//! KingdomDream @ bb84097c31a1bab3c6d1712fb9aab865ca1e56c4. Реакция учитывает только фактический излишек или нехватку.

use std::time::Duration;

use astrocore_audio::{AudioWorldExt, SoundSpecifier};
use astrocore_ecs::{EventWorldExt, RegistryWorldExt};
use astrocore_map::{SpawnWorldExt, TransformWorldExt};
use bevy_ecs::{component::Component, entity::Entity, world::World};
use serde::{Deserialize, Serialize};

use crate::{Side, damage::{DamageSpecifier, DamageableWorldExt}, examine::loc,
    fixed_point::FixedPoint2, jittering::do_jitter, popups::{PopupType, PopupWorldExt}};

use super::{EnergyDeficit, EnergyOvercharge};

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
struct Impact {
    damage: DamageSpecifier,
    popup: String,
    vfx: String,
    overcharge_sound: SoundSpecifier,
}

impl Impact {
    fn defaults(key: &str) -> Self {
        Self {
            damage: DamageSpecifier::new([("Shock", FixedPoint2::new(1))]),
            popup: key.to_owned(),
            vfx: "CEOverchargeVFX".to_owned(),
            overcharge_sound: SoundSpecifier::path("/Audio/Magic/rumble.ogg"),
        }
    }
}

macro_rules! impact_component {
    ($name:ident, $popup:literal) => {
        #[derive(Component, Clone, Debug, Deserialize, Serialize)]
        #[serde(default, rename_all = "camelCase")]
        struct $name {
            damage: DamageSpecifier,
            popup: String,
            vfx: String,
            overcharge_sound: SoundSpecifier,
        }

        impl Default for $name {
            fn default() -> Self {
                let Impact { damage, popup, vfx, overcharge_sound } = Impact::defaults($popup);
                Self { damage, popup, vfx, overcharge_sound }
            }
        }

        impl From<$name> for Impact {
            fn from(value: $name) -> Self {
                let $name { damage, popup, vfx, overcharge_sound } = value;
                Self { damage, popup, vfx, overcharge_sound }
            }
        }
    };
}

impact_component!(CEEnergyOverchargeDamage, "ce-energy-overcharge-popup");
impact_component!(CEEnergyDeficitDamage, "ce-energy-deficit-popup");

fn show(world: &mut World, entity: Entity, impact: Impact, amount: f32) {
    if impact.damage.total() <= FixedPoint2::ZERO || amount <= 0.0 || !amount.is_finite() {
        return;
    }
    let location = world.map_coordinates(entity);
    world.change_damage(entity, &impact.damage.scale(amount), false, false, None);
    do_jitter(world, entity, Duration::from_millis(500), true, 2.0, 8.0, false);
    let message = loc(world, &impact.popup, &[]);
    world.popup_entity(&message, entity, PopupType::SmallCaution);
    if let Some(at) = location {
        let _ = world.spawn_on_map(&impact.vfx, at);
        world.play_at(&impact.overcharge_sound, at, None);
    }
}

pub(super) fn install(world: &mut World, side: Side) {
    world.register_data_component::<CEEnergyOverchargeDamage>();
    world.register_data_component::<CEEnergyDeficitDamage>();
    if side.is_server() {
        world.subscribe::<CEEnergyOverchargeDamage, EnergyOvercharge>(|world, entity, event| {
            if let Some(component) = world.get::<CEEnergyOverchargeDamage>(entity).cloned() {
                show(world, entity, component.into(), event.excess);
            }
        });
        world.subscribe::<CEEnergyDeficitDamage, EnergyDeficit>(|world, entity, event| {
            if let Some(component) = world.get::<CEEnergyDeficitDamage>(entity).cloned() {
                show(world, entity, component.into(), event.missing);
            }
        });
    }
}
