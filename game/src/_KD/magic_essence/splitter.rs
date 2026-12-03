//! CP14MagicEssenceSystem.OnEnergyOverload / TrySplitToEssence,
//! KingdomDream @ bb84097c31a1bab3c6d1712fb9aab865ca1e56c4.
//! Нет пока: притягивание частиц сборщиком.

use astrocore_ecs::{EventWorldExt, LifecycleWorldExt, RegistryWorldExt};
use astrocore_map::{ContainerWorldExt, MapCoordinates, SpawnWorldExt, Transform, TransformWorldExt};
use astrocore_prototypes::Prototypes;
use bevy_ecs::{component::Component, entity::Entity, query::With, world::World};
use serde::{Deserialize, Serialize};

use crate::{
    Side, battery, ce::magic_energy::EnergyOvercharge, power::Battery, stack::Stack, throwing,
    whitelist::EntityWhitelist,
};

use super::components::EssenceContainer;

#[derive(Component, Clone, Debug, Deserialize, Serialize)]
#[serde(default, rename_all = "camelCase")]
struct Splitter {
    impact_effect: String,
    throw_force: f32,
    whitelist: Option<EntityWhitelist>,
}

impl Default for Splitter {
    fn default() -> Self {
        Self {
            impact_effect: "CP14EssenceSplitterImpactEffect".into(),
            throw_force: 10.0,
            whitelist: None,
        }
    }
}

pub(super) fn install(world: &mut World, side: Side) {
    world.register_data_component_as::<Splitter>("CP14MagicEssenceSplitter");
    if side.is_server() {
        world.subscribe::<Splitter, EnergyOvercharge>(overload);
    }
}

fn nearby(world: &mut World, center: MapCoordinates) -> Vec<(Entity, MapCoordinates)> {
    let mut query = world.query_filtered::<Entity, With<Transform>>();
    query
        .iter(world)
        .filter(|&entity| world.containing_container(entity).is_none())
        .filter_map(|entity| {
            let at = world.map_coordinates(entity)?;
            center.in_range(&at, 0.5).then_some((entity, at))
        })
        .collect()
}

fn overload(world: &mut World, machine: Entity, event: &mut EnergyOvercharge) {
    if event.excess <= 0.0 || world.get::<Battery>(machine).is_none() {
        return;
    }
    let Some(config) = world.get::<Splitter>(machine).cloned() else {
        return;
    };
    battery::set_charge(world, machine, 0.0);
    let Some(here) = world.map_coordinates(machine) else {
        return;
    };
    for (item, at) in nearby(world, here) {
        if item == machine {
            continue;
        }
        if config.whitelist.as_ref().is_none_or(|list| list.is_valid(world, item))
            && split(world, item, at)
        {
            continue;
        }
        let offset = at.position - here.position;
        if offset.length_squared() > 0.0 {
            throwing::try_throw(
                world,
                item,
                offset.normalize() * config.throw_force,
                config.throw_force,
                None,
                true,
            );
        }
    }
    let _ = world.spawn_on_map(&config.impact_effect, here);
}

fn split(world: &mut World, item: Entity, at: MapCoordinates) -> bool {
    let (Some(container), Some(prototypes)) = (
        world.get::<EssenceContainer>(item),
        world.get_resource::<Prototypes>(),
    ) else {
        return false;
    };
    let stack = world.get::<Stack>(item).map_or(1, |stack| stack.count);
    let mut particles = Vec::new();
    for (kind, amount) in &container.essences {
        let total = i64::from(*amount) * i64::from(stack);
        if total <= 0 {
            continue;
        }
        let Some(prototype) = prototypes.resolved_node("magicType", kind)
            .and_then(|node| node.get("essenceProto"))
            .and_then(|node| node.as_str())
        else {
            return false;
        };
        particles.push((prototype.to_owned(), total));
    }
    if particles.is_empty() {
        return false;
    }

    let mut spawned = Vec::new();
    for (prototype, total) in particles {
        for _ in 0..total {
            match world.spawn_on_map(&prototype, at) {
                Ok(particle) => spawned.push(particle),
                Err(_) => {
                    for particle in spawned {
                        world.delete_entity(particle);
                    }
                    return false;
                }
            }
        }
    }
    // Не допускаем повторного расщепления до сброса очереди удаления.
    if let Ok(mut item_data) = world.get_entity_mut(item) {
        item_data.remove::<EssenceContainer>();
    }
    world.queue_delete(item);
    true
}
