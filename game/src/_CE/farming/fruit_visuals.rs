//! Слои Produce-<key> из Content.Client/_CE/Farming/CEClientFarmingSystem.cs
//! @ bb84097c31a1bab3c6d1712fb9aab865ca1e56c4. Нет пока: сбора с растения.

use astrocore_client::Sprite;
use bevy_ecs::{entity::Entity, world::World};

use super::produce::Producing;

pub(super) fn update(world: &mut World, entity: Entity, mature_variant: Option<i32>) {
    let Some(producing) = world.get::<Producing>(entity) else { return; };
    let Some(sprite) = world.get::<Sprite>(entity) else { return; };
    let changed: Vec<_> = producing.gather_keys.iter().filter_map(|(key, entry)| {
        let layer = sprite.layer_index(&format!("Produce-{key}"))?;
        let state = match mature_variant {
            None => None,
            Some(variant) => {
                let count = entry.visual_state_count?;
                let step = (f64::from(entry.growth.clamp(0.0, 1.0)) * f64::from(count))
                    .round() as i32;
                (step > 0).then(|| format!("produce-{key}-var{variant}-state{step}"))
            }
        };
        let current = &sprite.layers[layer];
        if current.visible != state.is_some()
            || state.as_deref().is_some_and(|state| current.state.as_deref() != Some(state))
        {
            Some((layer, state))
        } else {
            None
        }
    }).collect();
    if !changed.is_empty() && let Some(mut sprite) = world.get_mut::<Sprite>(entity) {
        for (index, state) in changed {
            let layer = &mut sprite.layers[index];
            layer.visible = state.is_some();
            if let Some(state) = state {
                layer.state = Some(state);
            }
        }
    }
}
