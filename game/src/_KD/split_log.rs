//! Колка брёвен: Content.Server/Botany/{Systems/LogSystem,Components/LogComponent}.cs,
//! KingdomDream @ bb84097c31a1bab3c6d1712fb9aab865ca1e56c4.

use astrocore_ecs::{EventWorldExt, LifecycleWorldExt, RegistryWorldExt};
use astrocore_map::{ContainerWorldExt, EntityCoordinates, SpawnWorldExt, TransformWorldExt};
use astrocore_math::{Angle, Vec2};
use bevy_ecs::{component::Component, entity::Entity, world::World};
use serde::{Deserialize, Serialize};

use crate::{Side, hands::HandsWorldExt, interaction::InteractUsing, random::random, whitelist::has_component_named};

#[derive(Component, Debug, Clone, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
struct Log {
    spawned_prototype: String,
    spawn_count: u32,
}

impl Default for Log {
    fn default() -> Self {
        Self { spawned_prototype: "MaterialWoodPlank1".into(), spawn_count: 2 }
    }
}

fn interact(world: &mut World, log: Entity, event: &mut InteractUsing) {
    if event.handled || !has_component_named(world, event.used, "Sharp") {
        return;
    }
    let Some(data) = world.get::<Log>(log).cloned() else { return; };
    let Some(coords) = world.coordinates(log) else { return; };
    let in_container = world.containing_container(log).is_some();
    let mut spawned = false;
    for _ in 0..data.spawn_count {
        let at = if in_container {
            coords
        } else {
            let mut rng = random(world);
            let direction = rng.next_angle();
            let distance = rng.next_f32_range(0.0, 0.25);
            let offset = Vec2::new(direction.cos(), direction.sin()) * distance;
            EntityCoordinates { position: coords.position + offset, ..coords }
        };
        if let Ok(plank) = world.spawn_attached(&data.spawned_prototype, at) {
            spawned = true;
            if in_container {
                world.pickup_or_drop(Some(event.user), plank);
            } else {
                let _ = world.set_coordinates(plank, at, Some(Angle::ZERO));
            }
        }
    }
    if spawned {
        world.entity_mut(log).remove::<Log>();
        world.queue_delete(log);
        event.handled = true;
    }
}

pub(super) fn install(world: &mut World, side: Side) {
    world.register_data_component::<Log>();
    if side.is_server() {
        world.subscribe::<Log, InteractUsing>(interact);
    }
}
