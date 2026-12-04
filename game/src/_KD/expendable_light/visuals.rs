//! Внешний вид расходуемого света из исходных слоёв RSI.
//! Источник: `Content.Client/Light/EntitySystems/ExpendableLightSystem.cs`
//! @ bb84097c31a1bab3c6d1712fb9aab865ca1e56c4. Нет пока: зацикленный звук.

use astrocore_client::{Sprite, SpriteLayer};
use astrocore_ecs::EventWorldExt;
use astrocore_net::{AppearanceChange, AppearanceValue, AppearanceWorldExt};
use bevy_ecs::{component::Component, entity::Entity, world::World};

use super::{ExpendableLight, STATE};

const OVERLAY: &str = "enum.ExpendableLightVisualLayers.Overlay";
const GLOW: &str = "enum.ExpendableLightVisualLayers.Glow";

#[derive(Component)]
struct OriginalOverlay(SpriteLayer);

fn update(world: &mut World, entity: Entity) {
    let Some(AppearanceValue::Text(state)) = world.appearance(entity, STATE) else {
        return;
    };
    let state = state.clone();
    let Some(config) = world.get::<ExpendableLight>(entity).cloned() else {
        return;
    };
    let Some(mut sprite) = world.get::<Sprite>(entity).cloned() else {
        return;
    };
    let before = sprite.clone();
    let burning = matches!(state.as_str(), "Lit" | "Fading");
    if let Some(index) = sprite.layer_index(OVERLAY) {
        let original = world.get::<OriginalOverlay>(entity).map_or_else(
            || sprite.layers[index].clone(),
            |original| original.0.clone(),
        );
        if world.get::<OriginalOverlay>(entity).is_none() {
            world.entity_mut(entity).insert(OriginalOverlay(original.clone()));
        }
        let mut overlay = original;
        if burning {
            if let Some(state) = config.icon_state_lit {
                overlay.state = Some(state);
            }
            overlay.visible = true;
            overlay.shader = config.sprite_shader_lit;
        } else if state == "Dead" {
            if let Some(state) = config.icon_state_spent {
                overlay.state = Some(state);
            }
            overlay.shader = config.sprite_shader_spent;
        }
        if (burning || state == "Dead") && let Some(color) = config.glow_color_lit {
            overlay.color = color;
        }
        sprite.layers[index] = overlay;
    }
    if let Some(index) = sprite.layer_index(GLOW) {
        sprite.layers[index].visible = burning;
        if burning && let Some(color) = config.glow_color_lit {
            sprite.layers[index].color = color;
        }
    }
    if sprite != before && let Some(mut current) = world.get_mut::<Sprite>(entity) {
        *current = sprite;
    }
}

pub(super) fn install(world: &mut World) {
    world.subscribe::<ExpendableLight, AppearanceChange>(|world, entity, _| update(world, entity));
}
