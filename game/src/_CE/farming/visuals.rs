//! Клиентские стадии роста из исходных RSI.
//! Источник: Content.Client/_CE/Farming/{CEClientFarmingSystem,CEPlantVisualsComponent}.cs
//! @ bb84097c31a1bab3c6d1712fb9aab865ca1e56c4. Плоды рисуются отдельными слоями.

use astrocore_client::Sprite;
use astrocore_ecs::{ComponentInit, EventWorldExt, GameRng, RegistryWorldExt};
use astrocore_net::{StateApplied, StateApplying};
use indexmap::IndexSet;
use bevy_ecs::{component::Component, entity::Entity, resource::Resource, world::World};
use serde::{Deserialize, Serialize};

use super::growth::Plant;

const BASE: &str = "enum.PlantVisualLayers.Base";
const UNSHADED: &str = "enum.PlantVisualLayers.BaseUnshaded";

#[derive(Component, Clone, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
struct PlantVisuals {
    grow_state: String,
    grow_unshaded_state: Option<String>,
    growth_steps: i32,
    ready_state: String,
    ready_unshaded_state: Option<String>,
    ready_variations: i32,
    selected_variation: Option<i32>,
}

impl Default for PlantVisuals {
    fn default() -> Self {
        Self {
            grow_state: "grow-".into(),
            grow_unshaded_state: None,
            growth_steps: 3,
            ready_state: "grown-".into(),
            ready_unshaded_state: None,
            ready_variations: 1,
            selected_variation: None,
        }
    }
}

#[derive(Component, Clone, Copy)]
enum DrawStage {
    Growing(i32),
    Mature(i32),
}

fn growing_stage(growth: f32, steps: i32) -> i32 {
    (f64::from(growth.clamp(0.0, 1.0)) * f64::from(steps.max(1)))
        .round()
        .max(1.0) as i32
}

fn stage(world: &mut World, entity: Entity, growth: f32) -> Option<DrawStage> {
    let visuals = world.get::<PlantVisuals>(entity)?;
    if growth < 1.0 {
        return Some(DrawStage::Growing(growing_stage(growth, visuals.growth_steps)));
    }
    if let Some(DrawStage::Mature(variant)) = world.get::<DrawStage>(entity).copied() {
        return Some(DrawStage::Mature(variant));
    }

    let count = visuals.ready_variations.max(1);
    let configured = world.get::<DrawStage>(entity).is_none()
        .then_some(visuals.selected_variation).flatten();
    let variant = configured.filter(|value| (1..=count).contains(value)).unwrap_or_else(|| {
        world.get_resource_mut::<GameRng>().map_or_else(
            || (entity.to_bits() % count as u64) as i32 + 1,
            |mut rng| rng.range(0, count) + 1,
        )
    });
    Some(DrawStage::Mature(variant))
}

fn update(world: &mut World, entity: Entity) {
    let Some(growth) = world.get::<Plant>(entity).map(|plant| plant.growth_level)
        .filter(|value| value.is_finite()) else { return; };
    let Some(current) = stage(world, entity, growth) else { return; };
    let same = match (world.get::<DrawStage>(entity), current) {
        (Some(DrawStage::Growing(a)), DrawStage::Growing(b))
        | (Some(DrawStage::Mature(a)), DrawStage::Mature(b)) => *a == b,
        _ => false,
    };
    super::fruit_visuals::update(world, entity, match current {
        DrawStage::Growing(_) => None,
        DrawStage::Mature(variant) => Some(variant),
    });
    if same {
        return;
    }
    let Some(visuals) = world.get::<PlantVisuals>(entity) else { return; };
    let (base, unshaded, index) = match current {
        DrawStage::Growing(index) =>
            (&visuals.grow_state, visuals.grow_unshaded_state.as_ref(), index),
        DrawStage::Mature(index) =>
            (&visuals.ready_state, visuals.ready_unshaded_state.as_ref(), index),
    };
    let base = format!("{base}{index}");
    let unshaded = unshaded.map(|prefix| format!("{prefix}{index}"));
    let Some(mut sprite) = world.get_mut::<Sprite>(entity) else { return; };
    if let Some(layer) = sprite.layer_index(BASE)
        && sprite.layers[layer].state.as_deref() != Some(base.as_str())
    {
        sprite.layers[layer].state = Some(base);
    }
    if let Some(layer) = sprite.layer_index(UNSHADED)
        && let Some(unshaded) = unshaded
        && sprite.layers[layer].state.as_deref() != Some(unshaded.as_str())
    {
        sprite.layers[layer].state = Some(unshaded);
    }
    world.entity_mut(entity).insert(current);
}

#[derive(Resource, Default)]
struct PendingVisuals(IndexSet<Entity>);

pub(super) fn queue_update(world: &mut World, entity: Entity) {
    if let Some(mut pending) = world.get_resource_mut::<PendingVisuals>() {
        pending.0.insert(entity);
    }
}

pub(super) fn install(world: &mut World) {
    world.init_resource::<PendingVisuals>();
    world.register_data_component_as::<PlantVisuals>("CEPlantVisuals");
    world.subscribe::<PlantVisuals, ComponentInit>(|world, entity, _| update(world, entity));
    world.subscribe_broadcast::<StateApplying>(|world, _| {
        // Не оставляем записи после неудачно применённого пакета.
        world.resource_mut::<PendingVisuals>().0.clear();
    });
    world.subscribe_broadcast::<StateApplied>(|world, _| {
        let mut pending = std::mem::take(&mut world.resource_mut::<PendingVisuals>().0);
        for entity in pending.drain(..) {
            update(world, entity);
        }
        world.resource_mut::<PendingVisuals>().0 = pending;
    });
}

#[cfg(test)]
#[path = "visuals_tests.rs"]
mod tests;
