//! Content.Server/NPC/HTN/{Preconditions/{Buckled,Pulled,InContainer}Precondition,
//! PrimitiveTasks/Operators/Combat/{Unbuckle,UnPull,Container,Escape}Operator}.cs,
//! KingdomDream @ bb84097c31a1bab3c6d1712fb9aab865ca1e56c4. Использует проверки и события
//! существующих систем. Нет пока KD Intent и ударов по владельцам контейнеров, не являющихся
//! EntityStorage. В отличие от исходного Plan, пробное открытие делаем только при исполнении.

use astrocore_data::DataNode;
use astrocore_map::InContainer;
use astrocore_net::Actor;
use bevy_ecs::{entity::Entity, world::World};

use crate::{
    action_blocker::ActionBlockerWorldExt, buckle::{is_buckled, try_unbuckle}, damage::Damageable,
    entity_effects::{flag, tag, text}, entity_storage::{EntityStorage, EntityStorageWorldExt},
    htn::Primitive, mobs::MobState, pulling::PullingWorldExt,
};

use super::{Blackboard, State, Value, melee};

pub(super) fn precondition(world: &World, actor: Entity, node: &DataNode) -> Option<bool> {
    Some(match tag(node) {
        "BuckledPrecondition" => is_buckled(world, actor) == flag(node, "isBuckled").unwrap_or(true),
        "PulledPrecondition" => world.is_pulled(actor) == flag(node, "isPulled").unwrap_or(true),
        "InContainerPrecondition" => world.get::<InContainer>(actor).is_some() == flag(node, "isInContainer").unwrap_or(true),
        _ => return None,
    })
}

fn owner(world: &World, actor: Entity) -> Option<Entity> {
    Some(world.get::<InContainer>(actor)?.owner)
}

fn key(primitive: &Primitive) -> Option<String> { text(&primitive.operator, "targetKey") }

fn target(primitive: &Primitive, board: &Blackboard) -> Option<Entity> {
    match board.values.get(&key(primitive)?) {
        Some(Value::Entity(entity)) => Some(*entity),
        _ => None,
    }
}

fn storage(world: &World, actor: Entity, intended: Entity) -> bool {
    owner(world, actor) == Some(intended) && world.get::<EntityStorage>(intended).is_some()
}

pub(super) fn plan(world: &World, actor: Entity, primitive: &Primitive, board: &Blackboard) -> Option<Blackboard> {
    let mut after = board.clone();
    match tag(&primitive.operator) {
        "UnbuckleOperator" | "UnPullOperator" => {}
        "ContainerOperator" => {
            // То же значение, что ContainerOperator записывает при Startup, нужно следующим
            // операциям уже при построении плана. ECS в фазе планирования не меняем.
            after.values.insert(key(primitive)?, Value::Entity(owner(world, actor)?));
        }
        "EscapeOperator" if storage(world, actor, target(primitive, board)?) => {}
        _ => return None,
    }
    Some(after)
}

pub(super) fn startup(world: &mut World, actor: Entity, primitive: &Primitive, board: &mut Blackboard) -> bool {
    if world.get::<Actor>(actor).is_some() { return false; }
    match tag(&primitive.operator) {
        "UnbuckleOperator" => {
            try_unbuckle(world, actor, Some(actor), false);
            true
        }
        "UnPullOperator" => {
            if world.can_interact(actor, Some(actor)) {
                world.try_stop_pull(actor, Some(actor));
            }
            true
        }
        "ContainerOperator" => {
            let Some((key, owner)) = key(primitive).zip(owner(world, actor)) else { return false };
            board.values.insert(key, Value::Entity(owner));
            true
        }
        "EscapeOperator" => {
            let Some(target) = target(primitive, board) else { return false };
            if !storage(world, actor, target) { return false; }
            if world.try_open_storage(actor, target, false) { return true; }
            world.get::<Damageable>(target).is_some()
                && melee::begin(world, actor, target, MobState::Dead, board)
        }
        _ => false,
    }
}

pub(super) fn update(world: &mut World, actor: Entity, primitive: &Primitive, board: &Blackboard) -> State {
    if owner(world, actor).is_none() { return State::Finished; }
    let Some(target) = target(primitive, board) else { return State::Failed };
    if !storage(world, actor, target) { return State::Failed; }
    if world.try_open_storage(actor, target, false) { return State::Finished; }
    if !melee::can_continue(world, actor) { return State::Failed; }
    if text(&primitive.operator, "shutdownState").as_deref() == Some("PlanFinished") {
        State::Finished
    } else {
        State::Moving
    }
}

pub(super) fn shutdown(world: &mut World, actor: Entity, primitive: &Primitive, board: &mut Blackboard) {
    if let Some(key) = key(primitive) { board.values.remove(&key); }
    melee::clear(world, actor);
}

#[cfg(test)]
#[path = "escape_tests.rs"]
mod tests;
