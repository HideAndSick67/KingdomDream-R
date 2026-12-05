//! Content.{Shared,Client}/Movement/{Components/SpriteMovementComponent,
//! Systems/SharedSpriteMovementSystem,Systems/ClientSpriteMovementSystem}.cs,
//! KingdomDream @ bb84097c31a1bab3c6d1712fb9aab865ca1e56c4.
//! Состояние спрайта следует вводу направления, а не толчкам или смене позиции.
//! Нет пока: клиентского предсказания и остальных свойств слоя из PrototypeLayerData.

use std::collections::BTreeMap;

use astrocore_ecs::{EventWorldExt, GameWorldExt, LifecycleWorldExt, MapInit, PostUpdate, RegistryWorldExt};
use astrocore_movement::{InputMover, MoveButtons};
use astrocore_net::{Appearance, AppearanceValue, AppearanceWorldExt};
use bevy_ecs::{component::Component, entity::Entity, world::World};
use serde::{Deserialize, Serialize};

use crate::Side;

const MOVING: &str = "spriteMovement.isMoving";

#[cfg_attr(not(feature = "client"), allow(dead_code))]
#[derive(Debug, Deserialize, Serialize)]
struct LayerState {
    state: Option<String>,
}

#[cfg_attr(not(feature = "client"), allow(dead_code))]
#[derive(Component, Default, Debug, Deserialize, Serialize)]
#[serde(default, rename_all = "camelCase")]
struct SpriteMovement {
    movement_layers: BTreeMap<String, LayerState>,
    no_movement_layers: BTreeMap<String, LayerState>,
}

fn moving(held: MoveButtons) -> bool {
    held.difference(MoveButtons::WALK) != MoveButtons::NONE
}

fn replicate(world: &mut World) {
    let mut query = world.query::<(Entity, &SpriteMovement, &InputMover)>();
    let updates: Vec<_> = query.iter(world).filter_map(|(entity, _, mover)| {
        let active = moving(mover.held);
        (!matches!(world.appearance(entity, MOVING), Some(AppearanceValue::Bool(old)) if *old == active))
            .then_some((entity, active))
    }).collect();
    for (entity, active) in updates {
        world.set_appearance(entity, MOVING, active);
    }
}

pub(super) fn install(world: &mut World, side: Side) {
    world.register_data_component::<SpriteMovement>();
    if side.is_server() {
        world.subscribe::<SpriteMovement, MapInit>(|world, entity, _| {
            if world.get::<Appearance>(entity).is_none() {
                world.add_comp(entity, Appearance::default());
            }
        });
        world.add_game_systems(PostUpdate, replicate);
    }
    #[cfg(feature = "client")]
    if !side.is_server() {
        view::install(world);
    }
}

#[cfg(feature = "client")]
mod view;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn walk_button_by_itself_does_not_start_movement_animation() {
        assert!(!moving(MoveButtons::NONE));
        assert!(!moving(MoveButtons::WALK));
        assert!(moving(MoveButtons::UP.union(MoveButtons::WALK)));
    }
}
