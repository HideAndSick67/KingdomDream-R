//! Подсказки требований рамы: Conditions/MachineFrameComplete.cs и EntityAnchored.cs,
//! KingdomDream @ bb84097c31a1bab3c6d1712fb9aab865ca1e56c4. Показываются при осмотре, без отдельного окна чертежа.

use astrocore_data::DataNode;
use astrocore_loc::Loc;
use astrocore_prototypes::Prototypes;
use bevy_ecs::{entity::Entity, world::World};

use crate::examine::{Examined, loc};
use crate::stack::stack_spawn_prototype;
use crate::tag::TagWorldExt;
use crate::whitelist::has_component_named;

use super::machine_board::{MachineBoard, PartRequirement};
use super::machine_frame::{MachineFrame, PARTS, contained, installed_board, part_missing, stack_missing};
use super::{Construction, flag};

pub(super) fn default_target(world: &World, frame: Entity, state: &Construction) -> Option<&'static str> {
    (state.graph == "CEMachine" && state.node == "machineFrame" && world.get::<MachineFrame>(frame).is_some())
        .then_some("machine")
}

fn prototype_name(world: &World, prototype: &str) -> String {
    world.get_resource::<Loc>().and_then(|localizer| localizer.entity_name(prototype))
        .or_else(|| {
            world.get_resource::<Prototypes>()?.resolved_node("entity", prototype)?
                .get("name")?.as_str().map(str::to_owned)
        })
        .unwrap_or_else(|| prototype.to_owned())
}

fn part_name(world: &World, requirement: &PartRequirement) -> String {
    requirement.examine_name.as_deref()
        .map_or_else(|| prototype_name(world, &requirement.default_prototype), |key| loc(world, key, &[]))
}

fn add_part(world: &World, event: &mut Examined, name: String, missing: i32) {
    let amount = missing.to_string();
    event.push_markup(loc(world, "construction-condition-machine-frame-required-element-entry", &[
        ("amount", amount.as_str().into()),
        ("elementName", name.as_str().into()),
    ]), 0);
}

fn add_requirements(world: &World, frame: Entity, event: &mut Examined) {
    if world.get::<MachineFrame>(frame).is_none() {
        return;
    }
    let Some(board) = installed_board(world, frame).and_then(|id| world.get::<MachineBoard>(id)) else {
        event.push_markup(loc(world, "construction-condition-machine-frame-insert-circuit-board-message", &[]), 0);
        return;
    };
    event.push_markup(loc(world, "construction-condition-machine-frame-requirement-label", &[]), 0);
    let parts = contained(world, frame, PARTS);
    for (kind, &amount) in &board.stack_requirements {
        let missing = stack_missing(world, parts, kind, amount);
        if missing > 0 {
            let name = stack_spawn_prototype(world, kind)
                .map_or_else(|| kind.clone(), |id| prototype_name(world, &id));
            add_part(world, event, name, missing);
        }
    }
    for (component, requirement) in &board.component_requirements {
        let missing = part_missing(world, parts, requirement.amount, |part| has_component_named(world, part, component));
        if missing > 0 {
            add_part(world, event, part_name(world, requirement), missing);
        }
    }
    for (tag, requirement) in &board.tag_requirements {
        let missing = part_missing(world, parts, requirement.amount, |part| world.has_tag(part, tag));
        if missing > 0 {
            add_part(world, event, part_name(world, requirement), missing);
        }
    }
}

pub(super) fn show_condition(world: &World, frame: Entity, condition: &DataNode, event: &mut Examined) {
    match condition.type_tag() {
        Some("MachineFrameComplete") => add_requirements(world, frame, event),
        Some("EntityAnchored") => {
            let key = if flag(condition, "anchored", true) {
                "construction-examine-condition-entity-anchored"
            } else {
                "construction-examine-condition-entity-unanchored"
            };
            event.push_markup(loc(world, key, &[]), 0);
        }
        _ => {}
    }
}
