//! ClientSpriteMovementSystem.cs, KingdomDream @ bb84097c31a1bab3c6d1712fb9aab865ca1e56c4.
//! Не перезаписываем слои, выбранные для мёртвого или лежащего в критическом состоянии моба.

use astrocore_client::Sprite;
use astrocore_ecs::{GameWorldExt, PostUpdate};
use astrocore_net::{AppearanceValue, AppearanceWorldExt};
use bevy_ecs::{entity::Entity, world::World};

use super::{MOVING, SpriteMovement};
use crate::mobs::VISUALS_STATE;

fn animate(world: &mut World) {
    let mut query = world.query::<(Entity, &SpriteMovement, &Sprite)>();
    let mut changes = Vec::new();
    for (entity, animation, sprite) in query.iter(world) {
        if matches!(world.appearance(entity, VISUALS_STATE), Some(AppearanceValue::Text(state)) if state == "Dead" || state == "Critical") {
            continue;
        }
        let moving = matches!(world.appearance(entity, MOVING), Some(AppearanceValue::Bool(true)));
        let states = if moving { &animation.movement_layers } else { &animation.no_movement_layers };
        for (layer, data) in states {
            let Some(index) = sprite.layer_index(layer) else { continue };
            let Some(state) = data.state.as_deref() else { continue };
            if sprite.layers[index].state.as_deref() != Some(state) {
                changes.push((entity, index, state.to_owned()));
            }
        }
    }
    for (entity, index, state) in changes {
        if let Some(mut sprite) = world.get_mut::<Sprite>(entity)
            && let Some(layer) = sprite.layers.get_mut(index)
        {
            layer.state = Some(state);
        }
    }
}

pub(super) fn install(world: &mut World) {
    world.add_game_systems(PostUpdate, animate);
}
