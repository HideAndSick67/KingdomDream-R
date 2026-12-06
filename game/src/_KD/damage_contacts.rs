//! Урон от контакта: Content.Shared/Damage/{Components/DamageContactsComponent.cs,
//! Systems/DamageContactsSystem.cs}, KingdomDream @ bb84097c31a1bab3c6d1712fb9aab865ca1e56c4.
//! В КД используется глубоководьем. Один тик в секунду по первому контакту, без суммирования.

use std::time::Duration;

use astrocore_ecs::{EventWorldExt, GameTime, GameWorldExt, Paused, RegistryWorldExt, Update};
use astrocore_physics::{Broadphase, EndCollide, Physics, StartCollide};
use bevy_ecs::{component::Component, entity::Entity, query::Without, world::World};
use serde::{Deserialize, Serialize};

use crate::{
    Side,
    damage::{DamageSpecifier, DamageableWorldExt},
    mobs::{MobState, MobStateWorldExt},
    whitelist::EntityWhitelist,
};

#[derive(Component, Clone, Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
struct DamageContacts {
    damage: DamageSpecifier,
    #[serde(default)]
    ignore_whitelist: Option<EntityWhitelist>,
}

#[derive(Component)]
struct DamagedByContact {
    damage: DamageSpecifier,
    next_second: Duration,
}

fn enter(world: &mut World, source: Entity, target: Entity) {
    if world.get::<DamagedByContact>(target).is_some()
        || world.mob_state(target) == Some(MobState::Dead)
    {
        return;
    }
    let Some(config) = world.get::<DamageContacts>(source) else {
        return;
    };
    if config.ignore_whitelist.as_ref().is_some_and(|list| list.is_valid(world, target)) {
        return;
    }
    let damage = config.damage.clone();
    if let Ok(mut ent) = world.get_entity_mut(target) {
        ent.insert(DamagedByContact { damage, next_second: Duration::ZERO });
    }
}

fn leave(world: &mut World, source: Entity, target: Entity) {
    if world.get::<DamagedByContact>(target).is_none() || world.get::<Physics>(target).is_none() {
        return;
    }
    let another_contact = world.get_resource::<Broadphase>().is_some_and(|phase| {
        phase.contacting_entities(target).into_iter().any(|ent| {
            ent != source && world.get::<DamageContacts>(ent).is_some()
        })
    });
    if !another_contact && let Ok(mut ent) = world.get_entity_mut(target) {
        ent.remove::<DamagedByContact>();
    }
}

fn update_at(world: &mut World, now: Duration) {
    let mut query = world.query_filtered::<(Entity, &DamagedByContact), Without<Paused>>();
    let due: Vec<_> = query.iter(world)
        .filter(|(ent, state)| now >= state.next_second && world.mob_state(*ent) != Some(MobState::Dead))
        .map(|(ent, _)| ent).collect();
    for ent in due {
        let Some(mut state) = world.get_mut::<DamagedByContact>(ent) else { continue; };
        state.next_second = now + Duration::from_secs(1);
        let damage = state.damage.clone();
        world.change_damage(ent, &damage, false, false, None);
    }
}

fn update(world: &mut World) {
    let now = world.resource::<GameTime>().cur_time();
    update_at(world, now);
}

pub(super) fn install(world: &mut World, side: Side) {
    world.register_data_component_as::<DamageContacts>("KDDamageContacts");
    if side.is_server() {
        world.subscribe::<DamageContacts, StartCollide>(|world, source, event| {
            enter(world, source, event.other_entity);
        });
        world.subscribe::<DamageContacts, EndCollide>(|world, source, event| {
            leave(world, source, event.other_entity);
        });
        world.add_game_systems(Update, update);
    }
}

#[cfg(test)]
mod tests;
