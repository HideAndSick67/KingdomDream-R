//! Чары InHand: KDEnchantManaRegenEffect, KDEnchantHealthRegenEffect,
//! KDEnchantmentSystem, KingdomDream @ fc9a79882a4050fec931a8d8aa64a19ed3889eda.
//! Нет пока: проценты, другие триггеры, регенерация выносливости и стол чар.

use std::{collections::BTreeMap, time::Duration};

use astrocore_ecs::{GameTime, GameWorldExt, MetaData, Paused, RegistryWorldExt, Update};
use astrocore_map::ContainerWorldExt;
use bevy_ecs::{component::Component, entity::Entity, resource::Resource, world::World};
use serde::{Deserialize, Serialize};

use crate::{
    Side, battery, damage::DamageableWorldExt, fixed_point::FixedPoint2, hands::HandsWorldExt,
};

#[derive(Component, Clone, Copy, Debug, Default, Deserialize, Serialize)]
#[serde(default, rename_all = "camelCase")]
struct HeldRegeneration {
    mana_per_second: f32,
    health_per_second: FixedPoint2,
}

#[derive(Resource, Default)]
struct NextRegen(BTreeMap<Entity, Duration>);

pub(super) fn install(world: &mut World, side: Side) {
    world.register_data_component_as::<HeldRegeneration>("KDHeldRegeneration");
    if side.is_server() {
        world.init_resource::<NextRegen>();
        world.add_game_systems(Update, update);
    }
}

fn update(world: &mut World) {
    let Some(time) = world.get_resource::<GameTime>() else {
        return;
    };
    let now = time.cur_time();
    let mut items = world.query::<(Entity, &HeldRegeneration)>();
    let mut totals: BTreeMap<Entity, HeldRegeneration> = BTreeMap::new();
    for (item, effect) in items.iter(world) {
        if world.get::<MetaData>(item).is_some_and(MetaData::terminating) {
            continue;
        }
        let Some(user) = world.containing_container(item).map(|container| container.owner) else {
            continue;
        };
        if world.get::<MetaData>(user).is_some_and(MetaData::terminating)
            || world.hand_holding(user, item).is_none()
        {
            continue;
        }
        let total = totals.entry(user).or_default();
        total.mana_per_second += effect.mana_per_second;
        total.health_per_second += effect.health_per_second;
    }

    for (wearer, mana) in super::enchantments::equipped_mana(world) {
        totals.entry(wearer).or_default().mana_per_second += mana;
    }

    let due = world.resource_scope(|world, mut next: bevy_ecs::world::Mut<NextRegen>| {
        next.0.retain(|user, _| totals.contains_key(user));
        let mut due = Vec::new();
        for (user, effect) in totals {
            if world.get::<Paused>(user).is_some() {
                continue;
            }
            let deadline = next.0.entry(user).or_default();
            if now >= *deadline {
                *deadline = now + Duration::from_secs(1);
                due.push((user, effect));
            }
        }
        due
    });
    for (user, effect) in due {
        if effect.mana_per_second.is_finite() && effect.mana_per_second > 0.0 {
            let charge = battery::charge(world, user);
            battery::set_charge(world, user, charge + effect.mana_per_second);
        }
        if effect.health_per_second > FixedPoint2::ZERO {
            world.heal_evenly(user, -effect.health_per_second, None, None);
        }
    }
}
