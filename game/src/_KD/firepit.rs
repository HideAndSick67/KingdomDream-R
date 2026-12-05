//! Content.Server/_KD/Firepit/KDFirepit{Component,System}.cs,
//! KingdomDream @ bb84097c31a1bab3c6d1712fb9aab865ca1e56c4.
//! Один объект для обоих состояний: горение не заменяет кострище или столб.
//! Нет пока: предсказания поджога на клиенте.

use std::collections::BTreeMap;
use std::sync::Arc;

use astrocore_ecs::{EventWorldExt, GameTime, GameWorldExt, MapInit, Paused, RegistryWorldExt, Update};
use astrocore_light::PointLight;
use astrocore_map::{ContainerWorldExt, MapCoordinates, TransformWorldExt};
use astrocore_net::AppearanceWorldExt;
use astrocore_physics::{EndCollide, Fixtures, StartCollide};
use bevy_ecs::{component::Component, entity::Entity, query::Without, world::World};
use serde::{Deserialize, Serialize};

use crate::{
    Side, ambient_sound::set_ambience, entity_effects::{EffectKind, EffectsWorldExt},
    fixed_point::FixedPoint2, flammable::{Flammable, adjust_fire_stacks, ignite, is_hot, set_ignited},
    interaction::InteractUsing, item::Item, openable,
    reactive::{self, ReactionMethod}, solution_container as solutions,
    solution_transfer::SolutionTransfer,
};

const VISUAL: &str = "enum.ToggleableVisuals.Enabled";
type Contact = (Entity, String, String);

#[derive(Component, Debug, Deserialize, Serialize)]
#[serde(default, rename_all = "camelCase")]
struct KDFirepit {
    burning: bool,
    radius: f32,
    fire_stacks_per_tick: f32,
    interval: f64,
    #[serde(skip)]
    next_tick: f64,
    #[serde(skip)]
    contacts: BTreeMap<Contact, bool>,
}

impl Default for KDFirepit {
    fn default() -> Self {
        Self {
            burning: false, radius: 0.65, fire_stacks_per_tick: 2.0, interval: 1.0,
            next_tick: 0.0, contacts: BTreeMap::new(),
        }
    }
}

fn game_time(world: &World) -> f64 {
    world.get_resource::<GameTime>().map_or(0.0, |time| time.cur_time().as_secs_f64())
}

fn burning(world: &World, pit: Entity) -> bool {
    world.get::<KDFirepit>(pit).is_some_and(|data| data.burning)
}

fn set_burning(world: &mut World, pit: Entity, enabled: bool) {
    let now = game_time(world);
    let Some(mut data) = world.get_mut::<KDFirepit>(pit) else { return };
    data.burning = enabled;
    data.next_tick = now;
    world.set_appearance(pit, VISUAL, enabled);
    if let Some(mut light) = world.get_mut::<PointLight>(pit) && light.enabled != enabled {
        light.enabled = enabled;
    }
    set_ambience(world, pit, enabled);
    set_ignited(world, pit, enabled);
    super::heat_sources::set_active(world, pit, enabled);
}

fn try_pour(world: &mut World, pit: Entity, vessel: Entity, user: Entity) -> bool {
    let Some(source) = solutions::drainable_solution(world, vessel) else { return false };
    let Some(volume) = solutions::solution(world, source).map(|source| source.volume) else {
        return false;
    };
    if volume <= FixedPoint2::ZERO {
        return false;
    }
    if openable::is_closed(world, vessel, Some(user)) {
        return true;
    }
    let amount = match world.get::<SolutionTransfer>(vessel) {
        Some(transfer) if !transfer.can_send => return false,
        Some(transfer) => transfer.transfer_amount,
        None => FixedPoint2::new(5),
    }.min(volume);
    if amount <= FixedPoint2::ZERO {
        return false;
    }
    let poured = solutions::split_solution(world, source, amount);
    reactive::do_entity_reaction(world, pit, &poured, ReactionMethod::Touch);
    true
}

fn on_using(world: &mut World, pit: Entity, event: &mut InteractUsing) {
    if event.handled {
        return;
    }
    if burning(world, pit) {
        event.handled = try_pour(world, pit, event.used, event.user);
    } else if is_hot(world, event.used) {
        set_burning(world, pit, true);
        event.handled = true;
    }
}

fn loose_hot_item(world: &mut World, item: Entity) -> bool {
    world.get::<Item>(item).is_some() && !world.is_in_container_or_nested(item) && is_hot(world, item)
}

fn on_contact(world: &mut World, pit: Entity, event: &mut StartCollide) {
    let item = event.other_entity;
    if world.get::<Item>(item).is_none() || !world.get::<Fixtures>(item)
        .and_then(|fixtures| fixtures.fixtures.get(&event.other_fixture))
        .is_some_and(|fixture| fixture.hard)
    {
        return;
    }
    let hot = loose_hot_item(world, item);
    if let Some(mut data) = world.get_mut::<KDFirepit>(pit) {
        data.contacts.insert((item, event.our_fixture.clone(), event.other_fixture.clone()), hot);
    }
    if hot && !burning(world, pit) {
        set_burning(world, pit, true);
    }
}

fn off_contact(world: &mut World, pit: Entity, event: &mut EndCollide) {
    if let Some(mut data) = world.get_mut::<KDFirepit>(pit) {
        data.contacts.remove(&(event.other_entity, event.our_fixture.clone(), event.other_fixture.clone()));
    }
}

fn on_contact_heat(world: &mut World, pit: Entity) {
    // Передвигающийся предмет даёт StartCollide. Для уже лежащего предмета
    // реагируем только на холодный→горячий, не на каждый кадр после тушения.
    let contacts = match world.get::<KDFirepit>(pit) {
        Some(data) if !data.contacts.is_empty() => data.contacts.clone(),
        _ => return,
    };
    let mut ignites = false;
    for (contact, was_hot) in contacts {
        let hot = loose_hot_item(world, contact.0);
        if hot == was_hot {
            continue;
        }
        ignites |= hot;
        if let Some(mut data) = world.get_mut::<KDFirepit>(pit)
            && let Some(state) = data.contacts.get_mut(&contact)
        {
            *state = hot;
        }
    }
    if ignites && !burning(world, pit) {
        set_burning(world, pit, true);
    }
}

fn near(pit: MapCoordinates, target: MapCoordinates, radius: f32) -> bool {
    pit.map == target.map && pit.z == target.z
        && pit.position.distance_squared(target.position) <= radius * radius
}

fn update(world: &mut World) {
    let now = game_time(world);
    let mut query = world.query_filtered::<(Entity, &KDFirepit), Without<Paused>>();
    let pits: Vec<_> = query.iter(world)
        .filter_map(|(entity, data)| (data.burning || !data.contacts.is_empty()).then_some(entity))
        .collect();
    let mut due = Vec::new();
    for pit in pits {
        on_contact_heat(world, pit);
        let Some(mut data) = world.get_mut::<KDFirepit>(pit) else { continue };
        if !data.burning || now < data.next_tick {
            continue;
        }
        data.next_tick = now + data.interval.max(0.1);
        if data.radius > 0.0 && data.radius.is_finite() && data.fire_stacks_per_tick.is_finite() {
            due.push((pit, data.radius, data.fire_stacks_per_tick));
        }
    }
    if due.is_empty() {
        return;
    }
    let mut levels: BTreeMap<_, Vec<(Entity, MapCoordinates)>> = BTreeMap::new();
    let mut query = world.query_filtered::<(Entity, &Flammable), Without<Paused>>();
    for (entity, _) in query.iter(world) {
        if world.is_in_container_or_nested(entity) {
            continue;
        }
        if let Some(at) = world.map_coordinates(entity) && at.position.is_finite() {
            levels.entry((at.map.0, at.z)).or_default().push((entity, at));
        }
    }
    for (pit, radius, stacks) in due {
        let Some(at) = world.map_coordinates(pit) else { continue };
        let Some(others) = levels.get(&(at.map.0, at.z)) else { continue };
        for &(target, target_at) in others {
            if target != pit && near(at, target_at, radius) {
                adjust_fire_stacks(world, target, stacks, false);
                ignite(world, target);
            }
        }
    }
}

#[derive(Debug)]
struct ExtinguishFirepit(f32);

impl EffectKind for ExtinguishFirepit {
    fn apply(&self, world: &mut World, target: Entity, scale: f32, _user: Option<Entity>) {
        // В остальных системах тушение не меняется: обработчик нужен только кострищу.
        if self.0 * scale < 0.0 && burning(world, target) {
            set_burning(world, target, false);
        }
    }
}

pub(super) fn install(world: &mut World, side: Side) {
    world.register_data_component::<KDFirepit>();
    // Исходный ExtinguishEntityEffectSystem.cs: отрицательные fireStacksAdjustment,
    // умноженные на количество реагента, тушат этот отдельный источник.
    world.register_effect("Extinguish", |node| {
        Some(Arc::new(ExtinguishFirepit(
            crate::entity_effects::number(node, "fireStacksAdjustment").unwrap_or(-1.5),
        )))
    });
    if !side.is_server() {
        return;
    }
    world.subscribe::<KDFirepit, MapInit>(|world, pit, _| {
        let enabled = burning(world, pit);
        set_burning(world, pit, enabled);
    });
    world.subscribe::<KDFirepit, InteractUsing>(on_using);
    world.subscribe::<KDFirepit, StartCollide>(on_contact);
    world.subscribe::<KDFirepit, EndCollide>(off_contact);
    world.add_game_systems(Update, update);
}

#[cfg(test)]
#[path = "firepit_tests.rs"]
mod tests;
