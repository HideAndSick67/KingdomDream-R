//! Content.{Server,Shared}/_CE/IronGateRepair @ bb84097c31a1bab3c6d1712fb9aab865ca1e56c4.
//! Ремонт ворот штатным действием с задержкой: молот и один железный слиток.
//! Нет пока: клиентского предсказания всплывающих подсказок.

use astrocore_audio::{AudioParams, AudioWorldExt, SoundSpecifier};
use astrocore_ecs::{EventWorldExt, LifecycleWorldExt, RegistryWorldExt};
use astrocore_loc::EntityNameWorldExt;
use bevy_ecs::{component::Component, entity::Entity, world::World};
use serde::{Deserialize, Serialize};

use crate::{Side, damage::{Damageable, DamageableWorldExt},
    do_after::{DoAfterArgs, DoAfterDone, DoAfterWorldExt}, examine::{Examined, loc},
    fixed_point::FixedPoint2, hands::HandsWorldExt, interaction::InteractUsing,
    inventory::{Inventory, InventoryWorldExt}, popups::{PopupType, PopupWorldExt},
    stack::{Stack, StackWorldExt}, tools::ToolWorldExt};

const HAMMERING: &str = "CEHammering";
const IRON_BAR: &str = "CEIronBar";
const SOUND: &str = "/Audio/_CE/Effects/nailing1.ogg";
const REPAIR_TIME: f64 = 10.0;
const MAX_HEALTH: i32 = 1500;
const REPAIR_AMOUNT: FixedPoint2 = FixedPoint2::new(100);

#[derive(Component, Debug, Default, Deserialize, Serialize)]
struct CEIronGateRepair;

#[derive(Debug, Clone)]
struct Repair;

fn is_bar(stack: &Stack) -> bool { stack.stack_type == IRON_BAR && stack.count > 0 }

fn iron_bar(world: &World, user: Entity) -> Option<Entity> {
    let held = world.held_items(user);
    let equipped = world.get::<Inventory>(user).into_iter()
        .flat_map(|inv| &inv.slots).filter_map(|slot| world.slot_entity(user, &slot.name));
    held.into_iter().chain(equipped).find(|&item| world.get::<Stack>(item).is_some_and(is_bar))
}

fn notice(world: &mut World, user: Entity, gate: Entity, key: &str) {
    let name = world.entity_arg(gate);
    let text = loc(world, key, &[("gate", name.into())]);
    world.popup_entity_for(&text, user, user, PopupType::Small);
}

fn begin(world: &mut World, gate: Entity, ev: &mut InteractUsing) {
    if ev.handled || !world.has_quality(ev.used, HAMMERING) { return; }
    if iron_bar(world, ev.user).is_none() {
        notice(world, ev.user, gate, "ce-iron-gate-repair-no-bars");
        return;
    }
    let Some(data) = world.get::<Damageable>(gate) else { return; };
    if data.damage.total() <= FixedPoint2::ZERO {
        notice(world, ev.user, gate, "ce-iron-gate-repair-not-damaged");
        return;
    }
    ev.handled = true;
    world.play_entity(&SoundSpecifier::path(SOUND), gate, None);
    // В Robust ent в конструкторе — получатель события, не целевой аргумент DoAfter.
    let mut args = DoAfterArgs::new(ev.user, REPAIR_TIME, None, Some(ev.used), Some(gate));
    args.break_on_move = true;
    args.break_on_damage = true;
    args.need_hand = true;
    args.block_duplicate = true;
    world.try_start_do_after(args, Repair);
    notice(world, ev.user, gate, "ce-iron-gate-repair-start-user");
}

fn finish(world: &mut World, gate: Entity, ev: &mut DoAfterDone<Repair>) {
    if ev.cancelled || ev.handled || !world.is_alive(gate) || !world.is_alive(ev.user) { return; }
    let Some(bar) = iron_bar(world, ev.user) else { return; };
    let remaining = world.stack_count(bar) - 1;
    world.set_stack_count(bar, remaining);
    world.heal_evenly(gate, -REPAIR_AMOUNT, None, Some(ev.user));
    let sound = SoundSpecifier::path(SOUND).with_params(AudioParams {
        variation: Some(0.9), ..Default::default()
    });
    world.play_entity(&sound, gate, None);
    ev.handled = true;
    notice(world, ev.user, gate, "ce-iron-gate-repair-finish-user");
}

fn examined(world: &mut World, gate: Entity, ev: &mut Examined) {
    let Some(data) = world.get::<Damageable>(gate) else { return; };
    let health = FixedPoint2::new(MAX_HEALTH) - data.damage.total();
    ev.push_markup(loc(world, "ce-iron-gate-repair-health",
        &[("health", health.float().into()), ("maxHealth", MAX_HEALTH.into())]), -99);
}

pub(crate) fn install(world: &mut World, side: Side) {
    world.register_data_component::<CEIronGateRepair>();
    if side.is_server() {
        world.subscribe::<CEIronGateRepair, InteractUsing>(begin);
        world.subscribe::<CEIronGateRepair, DoAfterDone<Repair>>(finish);
        world.subscribe::<CEIronGateRepair, Examined>(examined);
    }
}

#[cfg(test)]
#[path = "iron_gate_repair_tests.rs"]
mod tests;
