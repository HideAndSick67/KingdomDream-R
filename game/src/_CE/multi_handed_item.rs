//! Предметы, занимающие несколько рук. Источник: Content.Shared/Item/
//! MultiHandedItem{Component,System}.cs, KingdomDream @ bb84097c31a1bab3c6d1712fb9aab865ca1e56c4.
//! Нет пока: подсказки при неудачном подборе (событие Astrocore не передаёт ShowPopup).

use astrocore_ecs::{EventWorldExt, RegistryWorldExt};
use astrocore_map::ContainerWorldExt;
use bevy_ecs::{component::Component, world::World};
use serde::{Deserialize, Serialize};

use crate::Side;
use crate::hands::{BeforeGettingEquippedHand, GotEquippedHand, GotUnequippedHand, HandsWorldExt};
use crate::virtual_item::{VirtualItemDeleted, VirtualItemWorldExt};

fn two() -> usize {
    2
}

#[derive(Component, Debug, Clone, Copy, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
struct MultiHandedItem {
    #[serde(default = "two")]
    hands_needed: usize,
}

pub(crate) fn install(world: &mut World, side: Side) {
    world.register_data_component::<MultiHandedItem>();
    if !side.is_server() {
        return;
    }

    world.subscribe::<MultiHandedItem, BeforeGettingEquippedHand>(|world, item, event| {
        if event.cancelled {
            return;
        }
        let Some(required) = world.get::<MultiHandedItem>(item).map(|c| c.hands_needed) else {
            return;
        };
        let free = world
            .hands_in_order(event.user)
            .iter()
            .filter(|hand| {
                world.container(event.user, hand).is_some()
                    && world.held_item(event.user, hand).is_none()
            })
            .count();
        event.cancelled = free < required;
    });
    world.subscribe::<MultiHandedItem, GotEquippedHand>(|world, item, event| {
        let Some(required) = world.get::<MultiHandedItem>(item).map(|c| c.hands_needed) else {
            return;
        };
        for _ in 1..required {
            world.try_spawn_virtual_item_in_hand(item, event.user);
        }
    });
    world.subscribe::<MultiHandedItem, GotUnequippedHand>(|world, item, event| {
        world.delete_in_hands_matching(event.user, item);
    });
    world.subscribe::<MultiHandedItem, VirtualItemDeleted>(|world, item, event| {
        if event.blocking_entity == item
            && let Some(hand) = world.hand_holding(event.user, item)
        {
            world.try_drop(event.user, &hand, None, true);
        }
    });
}

#[cfg(test)]
mod tests;
