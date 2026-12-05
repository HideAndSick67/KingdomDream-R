//! Визуализация SmesSystem.cs (клиент KingdomDream @ bb84097c31a1bab3c6d1712fb9aab865ca1e56c4).
//! Заряд и направление берём из реплицированных показаний, не из клиентской батареи.

use astrocore_client::Sprite;
use astrocore_ecs::EventWorldExt;
use astrocore_net::{AppearanceChange, AppearanceValue, AppearanceWorldExt};
use bevy_ecs::{entity::Entity, world::World};

use super::{CESmesVisuals, FLOW, LEVEL};

fn apply(world: &mut World, entity: Entity) {
    let Some(display) = world.get::<CESmesVisuals>(entity) else { return; };
    let read = |key| match world.appearance(entity, key) {
        Some(AppearanceValue::Int(value)) => *value,
        _ => 0,
    };
    let level = read(LEVEL);
    let flow = read(FLOW);
    let mut sprite = match world.get::<Sprite>(entity) {
        Some(sprite) => sprite.clone(),
        None => return,
    };
    if let Some(index) = sprite.layer_index("enum.SmesVisualLayers.Charge") {
        sprite.layers[index].visible = level > 0;
        if level > 0 {
            sprite.layers[index].state = Some(format!("{}{level}", display.charge_overlay_prefix));
        }
    }
    for (key, prefix, index) in [
        ("enum.SmesVisualLayers.Input", &display.input_overlay_prefix, if flow == 1 { 1 } else { 0 }),
        ("enum.SmesVisualLayers.Output", &display.output_overlay_prefix, if flow == 2 { 2 } else { 1 }),
    ] {
        if let Some(layer) = sprite.layer_index(key) {
            sprite.layers[layer].state = Some(format!("{prefix}{index}"));
        }
    }
    if let Some(mut current) = world.get_mut::<Sprite>(entity) && *current != sprite {
        *current = sprite;
    }
}

pub(super) fn install(world: &mut World) {
    world.subscribe::<CESmesVisuals, AppearanceChange>(|world, entity, _| apply(world, entity));
}
