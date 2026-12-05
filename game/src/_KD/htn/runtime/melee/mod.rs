//! Content.Server/NPC/HTN/PrimitiveTasks/Operators/Combat/Melee/MeleeOperator.cs и
//! Content.Server/NPC/Systems/NPCCombatSystem.Melee.cs, KingdomDream @
//! bb84097c31a1bab3c6d1712fb9aab865ca1e56c4. Использует лёгкие удары и движение Astrocore.
//! Нет пока: KD Intent, Juke и UtilityService.

mod chase;

use astrocore_ecs::{GameRng, GameTime, Paused};
use astrocore_map::TransformWorldExt;
use astrocore_net::Actor;
use astrocore_physics::Physics;
use bevy_ecs::{component::Component, entity::Entity, world::World};

use crate::{
    combat::{CombatMode, CombatWorldExt, MeleeWeapon}, entity_effects::text,
    htn::{Htn, Primitive, steering::{self, juke}}, mobs::{MobState, MobStateWorldExt},
};

use super::{Blackboard, State, Value};

const LOST_RANGE: f32 = 14.0;
const MISS_CHANCE: f32 = 0.30;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum CombatStatus { Normal, OutOfRange, Unreachable, NoWeapon }

#[derive(Clone, Copy, Component)]
struct Order {
    target: Entity,
    threshold: MobState,
    miss_chance: f32,
    status: CombatStatus,
    next_route: f64,
}

struct Config {
    key: String,
    threshold: MobState,
    finish_while_attacking: bool,
}

impl Config {
    fn read(primitive: &Primitive) -> Option<Self> {
        let key = text(&primitive.operator, "targetKey")?;
        let threshold = match text(&primitive.operator, "targetState").as_deref() {
            None | Some("Alive") => MobState::Alive,
            Some("Critical") => MobState::Critical,
            Some("Dead") => MobState::Dead,
            Some("Invalid") => MobState::Invalid,
            _ => return None,
        };
        Some(Self {
            key, threshold,
            finish_while_attacking: text(&primitive.operator, "shutdownState").as_deref() == Some("PlanFinished"),
        })
    }

    fn target(&self, board: &Blackboard) -> Option<Entity> {
        match board.values.get(&self.key) {
            Some(Value::Entity(entity)) => Some(*entity),
            _ => None,
        }
    }
}

fn passed_threshold(world: &World, target: Entity, threshold: MobState) -> bool {
    world.mob_state(target).is_some_and(|state| state > threshold)
}

pub(super) fn plan(world: &World, primitive: &Primitive, board: &Blackboard) -> Option<Blackboard> {
    let config = Config::read(primitive)?;
    let target = config.target(board)?;
    if world.get_entity(target).is_err() || passed_threshold(world, target, config.threshold) {
        return None;
    }
    Some(board.clone())
}

pub(super) fn startup(world: &mut World, actor: Entity, primitive: &Primitive, board: &Blackboard) -> bool {
    let Some(config) = Config::read(primitive) else { return false };
    let Some(target) = config.target(board) else { return false };
    begin(world, actor, target, config.threshold, board)
}

pub(super) fn begin(world: &mut World, actor: Entity, target: Entity, threshold: MobState, board: &Blackboard) -> bool {
    if actor == target || world.get::<Actor>(actor).is_some() || world.get::<CombatMode>(actor).is_none() {
        return false;
    }
    let miss_chance = board.number("MeleeMissChance").filter(|value| value.is_finite())
        .unwrap_or(MISS_CHANCE).clamp(0.0, 1.0);
    world.entity_mut(actor).insert(Order {
        target, threshold, miss_chance, status: CombatStatus::Normal, next_route: 0.0,
    });
    world.set_in_combat_mode(actor, true);
    true
}

pub(super) fn update_step(
    world: &mut World, actor: Entity, primitive: &Primitive, board: &Blackboard,
) -> State {
    let Some(config) = Config::read(primitive) else { return State::Failed };
    let Some(target) = config.target(board) else { return State::Failed };
    if target == actor || world.get_entity(target).is_err() { return State::Failed; }
    if passed_threshold(world, target, config.threshold) { return State::Finished; }
    let Some(mut order) = world.get_mut::<Order>(actor) else { return State::Failed };
    if order.target != target {
        order.target = target;
        order.status = CombatStatus::Normal;
        order.next_route = 0.0;
    }
    match order.status {
        CombatStatus::Normal | CombatStatus::OutOfRange if config.finish_while_attacking => State::Finished,
        CombatStatus::Normal | CombatStatus::OutOfRange => State::Moving,
        CombatStatus::Unreachable | CombatStatus::NoWeapon => State::Failed,
    }
}

pub(super) fn shutdown(world: &mut World, actor: Entity, primitive: &Primitive, board: &mut Blackboard) {
    if let Some(config) = Config::read(primitive) {
        board.values.remove(&config.key);
    }
    clear(world, actor);
}

pub(super) fn can_continue(world: &World, actor: Entity) -> bool {
    world.get::<Order>(actor).is_some_and(|order| matches!(order.status, CombatStatus::Normal | CombatStatus::OutOfRange))
}

pub(super) fn clear(world: &mut World, actor: Entity) {
    if world.get::<Order>(actor).is_none() { return; }
    world.entity_mut(actor).remove::<Order>();
    world.set_in_combat_mode(actor, false);
    steering::cancel(world, actor);
}

pub(super) fn tick(world: &mut World) {
    let now = world.resource::<GameTime>().cur_time().as_secs_f64();
    let actors: Vec<_> = world.query::<(Entity, &Order)>().iter(world).map(|(actor, order)| (actor, *order)).collect();
    for (actor, mut order) in actors {
        if !world.get::<Htn>(actor).is_some_and(|htn| htn.enabled)
            || world.get::<Actor>(actor).is_some() || world.is_incapacitated(actor)
        {
            clear(world, actor);
            continue;
        }
        if world.get::<Paused>(actor).is_some() { continue; }
        juke::forget_melee(world, actor);
        order.status = attack(world, actor, &mut order, now);
        if let Some(mut current) = world.get_mut::<Order>(actor) {
            *current = order;
        }
    }
}

fn attack(world: &mut World, actor: Entity, order: &mut Order, now: f64) -> CombatStatus {
    if passed_threshold(world, order.target, order.threshold) { return CombatStatus::Normal; }
    let Some(weapon) = world.melee_weapon_of(actor) else { return CombatStatus::NoWeapon };
    let Some((range, ready)) = world.get::<MeleeWeapon>(weapon).map(|weapon| (weapon.range, weapon.next_attack <= now))
    else { return CombatStatus::NoWeapon };
    let Some((from, target)) = world.map_coordinates(actor).zip(world.map_coordinates(order.target))
    else { return CombatStatus::Unreachable };
    if !from.in_range(&target, LOST_RANGE) || !range.is_finite() || range < 0.0 {
        return CombatStatus::Unreachable;
    }
    if !from.in_range(&target, range) {
        return if chase::pursue(world, actor, target, range, &mut order.next_route, now) {
            juke::sample_melee(world, actor, order.target, weapon, now);
            CombatStatus::OutOfRange
        } else {
            CombatStatus::Unreachable
        };
    }
    if !ready {
        juke::sample_melee(world, actor, order.target, weapon, now);
        return CombatStatus::Normal;
    }
    let target_moving = world.get::<Physics>(order.target)
        .is_some_and(|physics| physics.linear_velocity.length_squared() > 0.0);
    let miss = target_moving && world.get_resource_mut::<GameRng>()
        .is_some_and(|mut rng| rng.prob(order.miss_chance));
    let victim = (!miss).then_some(order.target);
    world.attempt_light_attack(actor, weapon, victim, target);
    juke::sample_melee(world, actor, order.target, weapon, now);
    CombatStatus::Normal
}

#[cfg(test)]
mod tests;
