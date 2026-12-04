//! Обогрев от активных источников КД.
//! Источники: `Content.Server/_KD/Temperature/KDHeatSourceSystem.cs`,
//! `Content.Shared/_KD/Temperature/KDHeatSourceComponent.cs` и
//! `Content.Shared/_CE/Temperature/CETemperatureComponent.cs` @ bb84097c31a1bab3c6d1712fb9aab865ca1e56c4.
//! Нет пока: жизненный цикл расходуемого факела, поэтому его тепло не включается.

use std::collections::BTreeMap;

use astrocore_ecs::{GameTime, GameWorldExt, MetaData, Paused, RegistryWorldExt, Update};
use astrocore_map::{ContainerWorldExt, TransformWorldExt};
use astrocore_math::Vec2;
use astrocore_prototypes::Prototypes;
use bevy_ecs::{
    component::Component, entity::Entity, query::{Or, With}, world::World,
};
use serde::{Deserialize, Serialize};

use crate::{
    Side, hands::Hands, power::is_powered,
    temperature::{Temperature, change_heat},
};

#[derive(Component, Debug, Clone, Copy, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
struct HeatSource {
    range: f32,
    heat_power: f32,
    is_active: bool,
    held_heat_multiplier: f32,
}

impl Default for HeatSource {
    fn default() -> Self {
        Self { range: 2.0, heat_power: 5.0, is_active: true, held_heat_multiplier: 0.5 }
    }
}

#[derive(Component, Debug, Clone, Copy, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
struct CeTemperature {
    current_temperature: f32,
    min_safe_temperature: f32,
    max_safe_temperature: f32,
    specific_heat: f32,
}

impl Default for CeTemperature {
    fn default() -> Self {
        Self {
            current_temperature: 310.15, min_safe_temperature: 288.15,
            max_safe_temperature: 317.15, specific_heat: 3500.0,
        }
    }
}

fn can_heat(world: &World, entity: Entity) -> bool {
    world.get::<Paused>(entity).is_none()
        && !world.get::<MetaData>(entity).is_some_and(MetaData::terminating)
}

fn is_expendable(world: &World, entity: Entity) -> bool {
    let Some(prototype) = world.get::<MetaData>(entity)
        .and_then(|meta| meta.prototype.as_deref()) else { return false; };
    world.get_resource::<Prototypes>()
        .and_then(|prototypes| prototypes.entity_or_abstract(prototype))
        .is_some_and(|prototype| prototype.component("ExpendableLight").is_some())
}

fn apply(world: &mut World, target: Entity, heat: f32) {
    if !heat.is_finite() || heat == 0.0 || !can_heat(world, target) {
        return;
    }
    if world.get::<Temperature>(target).is_some() {
        change_heat(world, target, heat, false);
    } else if let Some(mut temp) = world.get_mut::<CeTemperature>(target) {
        temp.current_temperature += heat;
    }
}

fn update(world: &mut World) {
    let Some(frame) = world.get_resource::<GameTime>().map(GameTime::frame_time) else { return; };
    let mut query = world.query::<(Entity, &HeatSource)>();
    let sources: Vec<_> = query.iter(world).filter_map(|(entity, source)| {
        (source.is_active && can_heat(world, entity) && is_powered(world, entity)
            && !is_expendable(world, entity) && source.heat_power.is_finite())
            .then_some((entity, *source))
    }).collect();
    if sources.is_empty() {
        return;
    }

    let mut targets_by_level: BTreeMap<_, Vec<(Entity, Vec2)>> = BTreeMap::new();
    let mut query = world.query_filtered::<Entity, Or<(With<Temperature>, With<CeTemperature>)>>();
    for target in query.iter(world) {
        if !can_heat(world, target) || world.is_in_container_or_nested(target) {
            continue;
        }
        if let Some(at) = world.map_coordinates(target) && at.position.is_finite() {
            targets_by_level.entry((at.map.0, at.z)).or_default().push((target, at.position));
        }
    }
    for targets in targets_by_level.values_mut() {
        targets.sort_unstable_by(|a, b| a.1.x.total_cmp(&b.1.x));
    }

    for (entity, source) in sources {
        let holder = world.parent(entity).filter(|parent| world.get::<Hands>(*parent).is_some());
        if let Some(holder) = holder {
            apply(world, holder, source.heat_power * source.held_heat_multiplier * frame);
        }
        let range = if holder.is_some() { source.range * 0.5 } else { source.range };
        if !range.is_finite() || range <= 0.0 {
            continue;
        }
        let Some(at) = world.map_coordinates(entity).filter(|at| at.position.is_finite()) else {
            continue;
        };
        let Some(targets) = targets_by_level.get(&(at.map.0, at.z)) else { continue; };
        let first = targets.partition_point(|(_, pos)| pos.x < at.position.x - range);
        let last = targets.partition_point(|(_, pos)| pos.x <= at.position.x + range);
        for &(target, pos) in &targets[first..last] {
            if target == entity || Some(target) == holder {
                continue;
            }
            let factor = 1.0 - pos.distance(at.position) / range;
            if factor > 0.0 {
                apply(world, target, source.heat_power * factor * frame);
            }
        }
    }
}

pub(super) fn install(world: &mut World, side: Side) {
    world.register_data_component_as::<HeatSource>("KDHeatSource");
    world.register_data_component_as::<CeTemperature>("CETemperature");
    if side.is_server() {
        world.add_game_systems(Update, update);
    }
}
