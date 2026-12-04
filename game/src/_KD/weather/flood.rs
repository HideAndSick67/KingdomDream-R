//! Промывка и долив луж дождём по WeatherSystem.FillPuddles и
//! SharedPuddleSystem.TryFlood, KingdomDream @ bb84097c31a1bab3c6d1712fb9aab865ca1e56c4.
//! Нет пока: погоды, меняющей смесь воздуха и температуру луж.

use std::collections::BTreeMap;

use astrocore_ecs::{LifecycleWorldExt, Paused};
use astrocore_map::{MapWorldExt, TransformWorldExt};
use bevy_ecs::{component::Component, entity::Entity, query::{With, Without}, world::World};

use crate::fixed_point::FixedPoint2;
use crate::puddle::{self, Evaporation, Puddle};
use crate::solution::{DEFAULT_TEMPERATURE, ReagentId};
use crate::solution_container;
use crate::spreader::ActiveEdgeSpreader;

use super::cover;

#[derive(Component)]
struct RainEvaporation;

pub(super) fn mark_rain(world: &mut World, puddle: Entity) {
    if world.get::<Evaporation>(puddle).is_some() {
        world.entity_mut(puddle).insert(RainEvaporation);
    }
}

pub(super) fn evaporation_factor(
    world: &World,
    puddle: Entity,
    volume: FixedPoint2,
) -> FixedPoint2 {
    let one = FixedPoint2::new(1);
    if world.get::<RainEvaporation>(puddle).is_none() {
        return one;
    }
    let spread = world.get::<Puddle>(puddle)
        .filter(|p| p.overflow_volume > FixedPoint2::ZERO)
        .map_or(one, |p| one + volume / p.overflow_volume);
    FixedPoint2::new(5) * spread
}

pub(super) fn fill(world: &mut World, map: Entity, reagent: &str, min: f64, max: f64, cap: f64) {
    let water = cover::water_cells(world);
    let allowed = cover::outdoor_tile_kinds(world, &[], &[]);
    let puddles: Vec<_> = world.query_filtered::<Entity, (With<Puddle>, Without<Paused>)>()
        .iter(world).collect();
    let cap = FixedPoint2::from_f32(cap.max(0.0) as f32);
    let mut growth = BTreeMap::new();
    for entity in puddles {
        let Some(at) = world.map_coordinates(entity) else { continue; };
        if world.map_entity(at.map) != Some(map) {
            continue;
        }
        let Some(tile) = world.tile_of(entity) else { continue; };
        if !allowed.contains(&tile.tile.type_id) || water.contains(&(tile.grid, tile.coord))
            || cover::covered(world, map, at.z, tile)
        {
            continue;
        }
        let Some((solution, previous)) = puddle::puddle_solution_of(world, entity) else { continue; };
        if previous.volume <= FixedPoint2::ZERO {
            continue;
        }
        let dose = *growth.entry(at.z).or_insert_with(|| {
            FixedPoint2::from_f32(super::sample(world, min, max) as f32)
        });
        let added = if cap > FixedPoint2::ZERO {
            dose.min((cap - previous.volume).max(FixedPoint2::ZERO))
        } else {
            dose
        };
        let volume = previous.volume + added;
        let replaced = solution_container::modify(world, solution, |current, _| {
            current.remove_all();
            current.temperature = DEFAULT_TEMPERATURE;
            current.add_reagent(ReagentId::new(reagent), volume);
        }).is_some();
        if replaced {
            if world.get::<Puddle>(entity).is_some_and(|p| volume > p.overflow_volume) {
                world.ensure_comp::<ActiveEdgeSpreader>(entity);
            }
            mark_rain(world, entity);
        }
    }
}
