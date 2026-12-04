//! Множители скорости предметов в руках и надетой экипировки.
//! Источник: Content.Shared/Item/HeldSpeedModifier{Component,System}.cs,
//! Content.Shared/Clothing/ClothingSpeedModifier{Component,System}.cs и
//! Content.Shared/Movement/Systems/MovementSpeedModifierSystem.cs,
//! KingdomDream @ bb84097c31a1bab3c6d1712fb9aab865ca1e56c4.
//! Нет пока: отдельного глагола осмотра. Клиент получает результирующую скорость
//! через штатный сетевой MovementSpeedModifier.

use astrocore_ecs::{EventWorldExt, RegistryWorldExt};
use astrocore_map::ContainerWorldExt;
use bevy_ecs::{component::Component, entity::Entity, world::World};
use serde::{Deserialize, Serialize};

use crate::Side;
use crate::hands::{GotEquippedHand, GotUnequippedHand, Hands, HandsWorldExt};
use crate::inventory::{Equipped, Inventory, SlotFlags, Unequipped, worn_items};
use crate::item_toggle::{ItemToggled, is_activated};
use crate::movement_speed::{RefreshMovementSpeedModifiers, refresh_movement_speed_modifiers};
use crate::standing::{Downed, StandingState, StandingWorldExt, Stood};

fn one() -> f32 {
    1.0
}

fn yes() -> bool {
    true
}

#[derive(Component, Debug, Clone, Copy, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
struct HeldSpeedModifier {
    #[serde(default = "one")]
    walk_modifier: f32,
    #[serde(default = "one")]
    sprint_modifier: f32,
    #[serde(default = "yes")]
    mirror_clothing_modifier: bool,
}

#[derive(Component, Debug, Clone, Copy, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
struct ClothingSpeedModifier {
    #[serde(default = "one")]
    walk_modifier: f32,
    #[serde(default = "one")]
    sprint_modifier: f32,
    #[serde(default = "yes")]
    require_activated: bool,
    #[serde(default)]
    standing: Option<bool>,
}

fn held_speed(world: &World, wearer: Entity, event: &mut RefreshMovementSpeedModifiers) {
    for item in world.held_items(wearer) {
        let Some(held) = world.get::<HeldSpeedModifier>(item) else {
            continue;
        };
        if held.mirror_clothing_modifier
            && let Some(clothing) = world.get::<ClothingSpeedModifier>(item)
        {
            // В руке берём только числа, не условия активации/позы для одежды.
            event.modify_speed(clothing.walk_modifier, clothing.sprint_modifier);
        } else {
            event.modify_speed(held.walk_modifier, held.sprint_modifier);
        }
    }
}

fn clothing_speed(world: &World, wearer: Entity, event: &mut RefreshMovementSpeedModifiers) {
    for item in worn_items(world, wearer, SlotFlags::WITHOUT_POCKET) {
        let Some(clothing) = world.get::<ClothingSpeedModifier>(item) else {
            continue;
        };
        if clothing.require_activated && !is_activated(world, item) {
            continue;
        }
        if clothing
            .standing
            .is_some_and(|standing| standing == world.is_down(wearer))
        {
            continue;
        }
        event.modify_speed(clothing.walk_modifier, clothing.sprint_modifier);
    }
}

pub(crate) fn install(world: &mut World, side: Side) {
    world.register_data_component::<HeldSpeedModifier>();
    world.register_data_component::<ClothingSpeedModifier>();
    if !side.is_server() {
        return;
    }

    world.subscribe::<Hands, RefreshMovementSpeedModifiers>(|world, wearer, event| {
        held_speed(world, wearer, event);
    });
    world.subscribe::<Inventory, RefreshMovementSpeedModifiers>(|world, wearer, event| {
        clothing_speed(world, wearer, event);
    });
    world.subscribe::<HeldSpeedModifier, GotEquippedHand>(|world, _, event| {
        refresh_movement_speed_modifiers(world, event.user);
    });
    world.subscribe::<HeldSpeedModifier, GotUnequippedHand>(|world, _, event| {
        refresh_movement_speed_modifiers(world, event.user);
    });
    world.subscribe::<ClothingSpeedModifier, Equipped>(|world, item, event| {
        if item == event.item && event.slot_flags.intersects(SlotFlags::WITHOUT_POCKET) {
            refresh_movement_speed_modifiers(world, event.wearer);
        }
    });
    world.subscribe::<ClothingSpeedModifier, Unequipped>(|world, item, event| {
        if item == event.item && event.slot_flags.intersects(SlotFlags::WITHOUT_POCKET) {
            refresh_movement_speed_modifiers(world, event.wearer);
        }
    });
    world.subscribe::<ClothingSpeedModifier, ItemToggled>(|world, item, _| {
        if !world
            .get::<ClothingSpeedModifier>(item)
            .is_some_and(|modifier| modifier.require_activated)
        {
            return;
        }
        refresh_movement_speed_modifiers(world, item);
        if let Some(wearer) = world.containing_container(item).map(|container| container.owner) {
            refresh_movement_speed_modifiers(world, wearer);
        }
    });
    world.subscribe::<StandingState, Downed>(|world, wearer, _| {
        refresh_movement_speed_modifiers(world, wearer);
    });
    world.subscribe::<StandingState, Stood>(|world, wearer, _| {
        refresh_movement_speed_modifiers(world, wearer);
    });
}
