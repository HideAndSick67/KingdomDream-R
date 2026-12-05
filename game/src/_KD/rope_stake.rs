//! KDRopeStake{Component,System}.cs и KDRopeStakeInteractionSystem.cs,
//! Content.{Shared,Server}/_KD/Firepit, KingdomDream @ bb84097c31a1bab3c6d1712fb9aab865ca1e56c4.
//! Игровое удержание на столбе через стандартные Buckle и DoAfter.
//! Нет пока: отдельного кострища/огня; здесь только столб.

use astrocore_ecs::{EventWorldExt, LifecycleWorldExt, RegistryWorldExt};
use astrocore_map::{SpawnWorldExt, TransformWorldExt};
use astrocore_physics::PreventCollide;
use bevy_ecs::{component::Component, entity::Entity, world::World};
use serde::{Deserialize, Serialize};

use crate::{
    Side,
    buckle::{self, Buckle, BuckleAttempt, BuckleChanged, Strap},
    do_after::{DoAfterArgs, DoAfterDone, DoAfterWorldExt},
    examine::loc,
    hands::HandsWorldExt,
    interaction::{InteractUsing, InteractionWorldExt},
    popups::{PopupType, PopupWorldExt},
    pulling::Puller,
    stack::{Stack, StackWorldExt},
    verbs::{GetVerbs, Verb, VerbKind},
};

const RANGE: f32 = 1.5;

#[derive(Component, Debug, Deserialize, Serialize)]
#[serde(default, rename_all = "camelCase")]
struct KDRopeStake {
    tie_time: f64,
    untie_time: f64,
    escape_time: f64,
    rope_stack: String,
    rope_prototype: String,
    #[serde(skip)]
    binding: bool,
    #[serde(skip)]
    releasing: bool,
    #[serde(skip)]
    rope_used: bool,
}

impl Default for KDRopeStake {
    fn default() -> Self {
        Self {
            tie_time: 4.0, untie_time: 3.0, escape_time: 20.0,
            rope_stack: "CERope".to_owned(), rope_prototype: "CERope".to_owned(),
            binding: false, releasing: false, rope_used: false,
        }
    }
}

#[derive(Clone, Debug)]
struct Tie;

#[derive(Clone, Debug)]
struct Release;

fn is_rope(world: &World, stake: Entity, rope: Entity) -> bool {
    world.get::<KDRopeStake>(stake).zip(world.get::<Stack>(rope)).is_some_and(|(data, stack)| {
        stack.stack_type == data.rope_stack && stack.count > 0
    })
}

fn pulling(world: &World, user: Entity) -> Option<Entity> {
    world.get::<Puller>(user).and_then(|puller| puller.pulling)
}

fn reach(world: &mut World, user: Entity, target: Entity) -> bool {
    let same_floor = world.map_coordinates(user).zip(world.map_coordinates(target))
        .is_some_and(|(a, b)| a.map == b.map && a.z == b.z);
    same_floor && world.in_range_unobstructed(user, target, RANGE)
}

fn can_tie(world: &mut World, stake: Entity, user: Entity, target: Entity, rope: Entity) -> bool {
    world.is_alive(stake) && world.is_alive(target)
        && world.get::<Strap>(stake).is_some_and(|s| s.enabled && s.buckled_entities.is_empty())
        && world.get::<Buckle>(target).is_some_and(|b| !b.buckled())
        && pulling(world, user) == Some(target)
        && world.active_hand(user).and_then(|hand| world.held_item(user, &hand)) == Some(rope)
        && is_rope(world, stake, rope) && reach(world, user, stake) && reach(world, user, target)
}

fn tied_to(world: &World, target: Entity, stake: Entity) -> bool {
    world.get::<Buckle>(target).and_then(|data| data.buckled_to) == Some(stake)
}

fn begin_tie(world: &mut World, stake: Entity, event: &mut InteractUsing) {
    if event.handled || !is_rope(world, stake, event.used) {
        return;
    }
    event.handled = true;
    let (user, rope) = (event.user, event.used);
    let target = pulling(world, user).filter(|&target| can_tie(world, stake, user, target, rope));
    let Some(target) = target else {
        let text = loc(world, "kd-stake-pull-target", &[]);
        world.popup_entity_for(&text, stake, user, PopupType::Small);
        return;
    };
    let Some(data) = world.get::<KDRopeStake>(stake) else { return };
    let mut args = DoAfterArgs::new(user, data.tie_time, Some(target), Some(rope), Some(stake));
    args.need_hand = true;
    args.break_on_move = true;
    args.break_on_damage = true;
    args.distance_threshold = None;
    world.try_start_do_after(args, Tie);
}

fn finish_tie(world: &mut World, stake: Entity, event: &mut DoAfterDone<Tie>) {
    let (Some(target), Some(rope)) = (event.target, event.used) else { return };
    if event.cancelled || event.handled || !can_tie(world, stake, event.user, target, rope) {
        return;
    }
    event.handled = true;
    let Some(mut data) = world.get_mut::<KDRopeStake>(stake) else { return };
    data.binding = true;
    let success = buckle::try_buckle(world, target, Some(event.user), stake, false);
    if let Some(mut data) = world.get_mut::<KDRopeStake>(stake) {
        data.binding = false;
    }
    if !success {
        return;
    }
    if !world.try_use_stack(rope, 1) {
        buckle::unbuckle(world, target, None);
        return;
    }
    if let Some(mut data) = world.get_mut::<KDRopeStake>(stake) {
        data.rope_used = true;
    }
}

fn start_release(world: &mut World, stake: Entity, user: Entity, target: Entity) {
    if !tied_to(world, target, stake) || !reach(world, user, stake) {
        return;
    }
    let Some(data) = world.get::<KDRopeStake>(stake) else { return };
    let self_release = user == target;
    let delay = if self_release { data.escape_time } else { data.untie_time };
    let mut args = DoAfterArgs::new(user, delay, Some(target), None, Some(stake));
    args.need_hand = !self_release;
    args.break_on_move = true;
    args.break_on_damage = !self_release;
    args.distance_threshold = None;
    world.try_start_do_after(args, Release);
}

fn finish_release(world: &mut World, stake: Entity, event: &mut DoAfterDone<Release>) {
    let Some(target) = event.target else { return };
    if event.cancelled || event.handled || !tied_to(world, target, stake)
        || !reach(world, event.user, stake)
    {
        return;
    }
    event.handled = true;
    let Some(mut data) = world.get_mut::<KDRopeStake>(stake) else { return };
    data.releasing = true;
    buckle::try_unbuckle(world, target, Some(event.user), false);
    if let Some(mut data) = world.get_mut::<KDRopeStake>(stake) {
        data.releasing = false;
    }
}

fn add_verb(world: &mut World, stake: Entity, event: &mut GetVerbs) {
    if event.kind != VerbKind::Interaction || !event.can_access || !event.can_interact {
        return;
    }
    let Some(target) = world.get::<Strap>(stake)
        .and_then(|strap| strap.buckled_entities.first().copied()) else { return };
    let user = event.user;
    let key = if user == target { "kd-stake-escape" } else { "kd-stake-untie" };
    event.verbs.push(Verb::new(VerbKind::Interaction, loc(world, key, &[]),
        move |w| start_release(w, stake, user, target)));
}

fn on_change(world: &mut World, stake: Entity, event: &mut BuckleChanged) {
    if event.buckled {
        return;
    }
    let Some(mut data) = world.get_mut::<KDRopeStake>(stake) else { return };
    if !std::mem::take(&mut data.rope_used) {
        return;
    }
    let id = data.rope_prototype.clone();
    if let Some(at) = world.map_coordinates(event.buckle) {
        let _ = world.spawn_on_map(&id, at);
    }
}

fn permitted(data: &KDRopeStake, unbuckle: bool, empty: bool) -> bool {
    if unbuckle { data.releasing } else { data.binding && empty }
}

pub(super) fn install(world: &mut World, side: Side) {
    world.register_data_component::<KDRopeStake>();
    if !side.is_server() {
        return;
    }
    world.subscribe::<KDRopeStake, BuckleAttempt>(|world, stake, event| {
        if let Some(data) = world.get::<KDRopeStake>(stake) {
            let empty = world.get::<Strap>(stake).is_some_and(|strap| strap.buckled_entities.is_empty());
            event.cancelled |= !permitted(data, event.unbuckle, empty);
        }
    });
    world.subscribe::<KDRopeStake, PreventCollide>(|world, stake, event| {
        event.cancelled |= tied_to(world, event.other_entity, stake);
    });
    world.subscribe::<KDRopeStake, BuckleChanged>(on_change);
    world.subscribe::<KDRopeStake, InteractUsing>(begin_tie);
    world.subscribe::<KDRopeStake, DoAfterDone<Tie>>(finish_tie);
    world.subscribe::<KDRopeStake, DoAfterDone<Release>>(finish_release);
    world.subscribe::<KDRopeStake, GetVerbs>(add_verb);
}

#[cfg(test)]
#[path = "rope_stake_tests.rs"]
mod tests;
