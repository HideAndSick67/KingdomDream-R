//! Требования к раме и установка деталей по MachineFrameSystem.cs,
//! Components/MachineFrameComponent.cs и Conditions/MachineFrameComplete.cs,
//! KingdomDream @ bb84097c31a1bab3c6d1712fb9aab865ca1e56c4.
//! В Astrocore прогресс читается из контейнеров, а не хранится дублирующим счётчиком.
//! Подсказки осмотра и изображение вставленной платы вынесены в соседние модули.

use astrocore_ecs::{EventWorldExt, RegistryWorldExt};
use astrocore_loc::EntityNameWorldExt;
use astrocore_map::{ContainerKind, ContainerWorldExt};
use bevy_ecs::{component::Component, entity::Entity, world::World};
use serde::{Deserialize, Serialize};

use crate::Side;
use crate::examine::{Examined, loc};
use crate::interaction::InteractUsing;
use crate::popups::{PopupType, PopupWorldExt};
use crate::stack::{Stack, StackWorldExt};
use crate::tag::TagWorldExt;
use crate::whitelist::has_component_named;

use super::{Construction, machine_board::MachineBoard};

pub(super) const BOARD: &str = "machine_board";
pub(super) const PARTS: &str = "machine_parts";

#[derive(Component, Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub(super) struct MachineFrame {}

pub(super) fn contained<'a>(world: &'a World, frame: Entity, name: &str) -> &'a [Entity] {
    world.container(frame, name).map(|container| container.entities()).unwrap_or_default()
}

pub(super) fn installed_board(world: &World, frame: Entity) -> Option<Entity> {
    contained(world, frame, BOARD).first().copied()
}

pub(super) fn stack_missing(world: &World, parts: &[Entity], kind: &str, amount: i32) -> i32 {
    parts.iter().fold(amount, |left, &part| {
        let count = world.get::<Stack>(part)
            .filter(|stack| stack.stack_type == kind)
            .map_or(0, |stack| stack.count.max(0));
        left.saturating_sub(count)
    }).max(0)
}

pub(super) fn part_missing(
    world: &World,
    parts: &[Entity],
    required: i32,
    matches: impl Fn(Entity) -> bool,
) -> i32 {
    let required = required.max(0);
    let count = parts.iter().copied()
        .filter(|&part| world.get::<Stack>(part).is_none() && matches(part))
        .take(required as usize)
        .count() as i32;
    required - count
}

pub(super) fn complete(world: &World, frame: Entity) -> bool {
    if world.get::<MachineFrame>(frame).is_none() {
        return false;
    }
    let Some(board) = installed_board(world, frame).and_then(|id| world.get::<MachineBoard>(id)) else {
        return false;
    };
    let parts = contained(world, frame, PARTS);
    board.stack_requirements.iter()
        .all(|(kind, &amount)| stack_missing(world, parts, kind, amount) == 0)
        && board.component_requirements.iter().all(|(name, r)| {
            part_missing(world, parts, r.amount, |part| has_component_named(world, part, name)) == 0
        })
        && board.tag_requirements.iter().all(|(tag, r)| {
            part_missing(world, parts, r.amount, |part| world.has_tag(part, tag)) == 0
        })
}

fn move_in(world: &mut World, item: Entity, frame: Entity, name: &str) -> bool {
    world.ensure_container(frame, name, ContainerKind::List);
    if world.can_insert(item, frame, name).is_err() {
        return false;
    }
    if world.containing_container(item).is_some() && world.remove_from_container(item, None).is_err() {
        return false;
    }
    world.insert_into_container(item, frame, name).is_ok()
}

fn insert_item(world: &mut World, frame: Entity, item: Entity, user: Entity) -> bool {
    if [BOARD, PARTS].iter().any(|&name| contained(world, frame, name).contains(&item)) {
        return false;
    }
    let Some(board_id) = installed_board(world, frame) else {
        if world.get::<MachineBoard>(item).is_none() || !move_in(world, item, frame, BOARD) {
            return false;
        }
        if let Some(mut construction) = world.get_mut::<Construction>(frame) {
            construction.edge_index = None;
            construction.step_index = 0;
        }
        return true;
    };
    let Some(board) = world.get::<MachineBoard>(board_id) else {
        return false;
    };
    let parts = contained(world, frame, PARTS);
    let used = if let Some(stack) = world.get::<Stack>(item) {
        let Some(&amount) = board.stack_requirements.get(&stack.stack_type) else {
            return false;
        };
        let missing = stack_missing(world, parts, &stack.stack_type, amount);
        if missing == 0 || stack.count <= 0 {
            return false;
        }
        if stack.unlimited || stack.count > missing {
            let Some(split) = world.split_stack(item, missing, frame, Some(user)) else {
                return false;
            };
            split
        } else {
            item
        }
    } else {
        let component_match = board.component_requirements.iter().any(|(name, r)| {
            let matches = |part| has_component_named(world, part, name);
            matches(item) && part_missing(world, parts, r.amount, matches) > 0
        });
        let tag_match = board.tag_requirements.iter().any(|(tag, r)| {
            let matches = |part| world.has_tag(part, tag);
            matches(item) && part_missing(world, parts, r.amount, matches) > 0
        });
        if !component_match && !tag_match {
            return false;
        }
        item
    };
    if !move_in(world, used, frame, PARTS) {
        return false;
    }
    if complete(world, frame) {
        let text = loc(world, "machine-frame-component-on-complete", &[]);
        world.popup_entity(&text, frame, PopupType::Small);
    }
    true
}

pub(super) fn install(world: &mut World, side: Side) {
    world.register_data_component::<MachineFrame>();
    if !side.is_server() {
        return;
    }
    world.subscribe::<MachineFrame, InteractUsing>(|world, frame, event| {
        if !event.handled && insert_item(world, frame, event.used, event.user) {
            event.handled = true;
        }
    });
    world.subscribe::<MachineFrame, super::ConstructionBeforeDelete>(|world, frame, event| {
        if !event.cancelled {
            let _ = world.empty_container(frame, BOARD);
            let _ = world.empty_container(frame, PARTS);
        }
    });
    world.subscribe::<MachineFrame, Examined>(|world, frame, event| {
        if event.is_in_details_range && let Some(board) = installed_board(world, frame) {
            let name = world.entity_arg(board);
            let text = loc(world, "machine-frame-component-on-examine-label", &[("board", name.into())]);
            event.push_markup(text, 0);
        }
    });
}

#[cfg(test)]
#[path = "machine_frame_tests.rs"]
mod tests;
