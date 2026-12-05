//! Content.Server/_CE/Sliceable/CEAdditionalSliceableDropSystem.cs @ bb84097c31a1bab3c6d1712fb9aab865ca1e56c4.
//! Семена выходят отдельной добычей и объединяются со стопками рядом.

use std::collections::BTreeMap;
use astrocore_ecs::{EventWorldExt, RegistryWorldExt};
use astrocore_map::{SpawnWorldExt, TransformWorldExt};
use astrocore_math::Angle;
use bevy_ecs::{component::Component, entity::Entity, world::World};
use serde::{Deserialize, Serialize};

use crate::{Side, random::random, stack::try_merge_to_contacts};
use super::SliceFinished;

#[derive(Component, Debug, Deserialize, Serialize)]
struct CEAdditionalSliceableDrop { loot: BTreeMap<String, i32> }

fn drop_loot(world: &mut World, original: Entity, _: &mut SliceFinished) {
    let (Some(at), Some(data)) = (world.coordinates(original), world.get::<CEAdditionalSliceableDrop>(original))
        else { return; };
    let drops = data.loot.clone();
    for (id, count) in drops {
        for _ in 0..count {
            if let Ok(item) = world.spawn_attached(&id, at) {
                let rotation = Angle::radians(random(world).next_angle());
                let _ = world.set_coordinates(item, at, Some(rotation));
                try_merge_to_contacts(world, item);
            }
        }
    }
}

pub(super) fn install(world: &mut World, side: Side) {
    world.register_data_component::<CEAdditionalSliceableDrop>();
    if side.is_server() { world.subscribe::<CEAdditionalSliceableDrop, SliceFinished>(drop_loot); }
}
