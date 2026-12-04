//! Осмотр растений: доступный урожай, требования к свету и качество почвы.
//! Источник: Content.Shared/_CE/Farming/CESharedFarmingSystem.Examine.cs
//! @ bb84097c31a1bab3c6d1712fb9aab865ca1e56c4.

use astrocore_ecs::EventWorldExt;
use astrocore_loc::{Loc, escape_text};
use astrocore_prototypes::Prototypes;
use bevy_ecs::{entity::Entity, world::World};

use crate::{Side, examine::{Examined, loc}};

use super::{
    additional::OnInteract, gather::produce_count, growth::{EnergyFromLight, Plant},
    produce::Producing, soil::CachedResource,
};

fn harvest_title(world: &World, event: &mut Examined) {
    event.push_markup(loc(world, "ce-farming-harvest-examine-title", &[]), 0);
}

fn harvest_line(world: &World, event: &mut Examined, prototype: &str, growth: f32, max: i32) {
    let Some(entity) = world.get_resource::<Prototypes>().and_then(|p| p.entity(prototype)) else {
        return;
    };
    let local = world.get_resource::<Loc>().and_then(|loc| loc.entity_name(prototype));
    let name = local.as_deref().or(entity.name.as_deref()).unwrap_or(prototype);
    let count = produce_count(growth, max);
    event.push_markup(format!("[color=yellow]{}:[/color] {count}/{max}", escape_text(name)), 0);
}

fn soil(world: &mut World, entity: Entity, event: &mut Examined) {
    if world.get::<CachedResource>(entity).is_some_and(|cached| cached.0 == 0.0) {
        event.push_markup(loc(world, "ce-farming-producing-examine-unefficient-soil", &[]), 0);
    }
}

fn cut(world: &mut World, entity: Entity, event: &mut Examined) {
    let (Some(plant), Some(cut)) = (world.get::<Plant>(entity), world.get::<OnInteract>(entity))
    else { return; };
    if cut.produce.is_empty() {
        return;
    }
    harvest_title(world, event);
    for (id, max) in &cut.produce {
        harvest_line(world, event, id, plant.growth_level, *max);
    }
}

fn fruit(world: &mut World, entity: Entity, event: &mut Examined) {
    let (Some(plant), Some(producing)) = (world.get::<Plant>(entity), world.get::<Producing>(entity))
    else { return; };
    if producing.gather_keys.is_empty() {
        return;
    }
    if plant.growth_level < 1.0 {
        event.push_markup(loc(world, "ce-farming-producing-examine-early", &[]), 0);
        return;
    }
    harvest_title(world, event);
    for entry in producing.gather_keys.values() {
        harvest_line(world, event, &entry.result, entry.growth, entry.max_produce);
    }
}

fn light(world: &mut World, entity: Entity, event: &mut Examined) {
    let Some(source) = world.get::<EnergyFromLight>(entity) else { return; };
    if source.daytime == source.nighttime {
        return;
    }
    let daylight = super::super::roof::under_sunlight(world, entity);
    if let Some(key) = light_warning(source.daytime, source.nighttime, daylight) {
        event.push_markup(loc(world, key, &[]), 0);
    }
}

fn light_warning(daytime: bool, nighttime: bool, daylight: bool) -> Option<&'static str> {
    match (daytime, nighttime, daylight) {
        (true, false, false) => Some("ce-farming-producing-examine-need-sun"),
        (false, true, true) => Some("ce-farming-producing-examine-need-dark"),
        _ => None,
    }
}

pub(super) fn install(world: &mut World, side: Side) {
    if side.is_server() {
        world.subscribe::<Plant, Examined>(soil);
        world.subscribe::<OnInteract, Examined>(cut);
        world.subscribe::<Producing, Examined>(fruit);
        world.subscribe::<EnergyFromLight, Examined>(light);
    }
}

#[cfg(test)]
#[path = "examine_tests.rs"]
mod tests;
