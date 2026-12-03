//! CEZLevelPullingSystem.cs, KingdomDream @ bb84097c31a1bab3c6d1712fb9aab865ca1e56c4.
//! Вместо ссылки на отдельную карту этап назначения — пара MapId/z.
//! Нет пока: клиентского предсказания; объект пересекает этаж обычной вертикальной физикой.

use astrocore_ecs::{
    EntityUnpaused, EventWorldExt, GameTime, GameWorldExt, LifecycleWorldExt, Paused, Update,
};
use astrocore_map::TransformWorldExt;
use astrocore_physics::JointWorldExt;
use bevy_ecs::{entity::Entity, query::Without, world::World};

use crate::{
    Side,
    interaction::{INTERACTION_RANGE, InteractionWorldExt},
    pulling::{ActivePuller, Pullable, PullingWorldExt},
};

use super::{
    super::network::{BeforeLevelMove, LevelMoved},
    state::{PullTransition, SPEED},
};

pub(in crate::ce::z_levels) fn install(world: &mut World, side: Side) {
    if !side.is_server() {
        return;
    }
    world.subscribe::<ActivePuller, BeforeLevelMove>(on_departing);
    world.subscribe::<ActivePuller, LevelMoved>(on_puller_moved);
    world.subscribe::<PullTransition, LevelMoved>(on_pulled_moved);
    world.subscribe::<PullTransition, EntityUnpaused>(|world, entity, event| {
        if let Some(mut transition) = world.get_mut::<PullTransition>(entity) {
            transition.deadline += event.paused_for.as_secs_f64();
        }
    });
    world.add_game_systems(Update, update);
}

fn on_departing(world: &mut World, puller: Entity, event: &mut BeforeLevelMove) {
    let Some(pulled) = world.pulling_of(puller) else {
        return;
    };
    let (Some(from), Some(start), Some(time)) = (
        world.map_coordinates(puller),
        world.map_coordinates(pulled),
        world.get_resource::<GameTime>(),
    ) else {
        return;
    };
    if from.map != start.map || from.z != start.z || event.delta == 0 {
        return;
    }
    let travel = from.position.distance(start.position) / SPEED;
    let transition = PullTransition {
        puller,
        destination: event.destination,
        deadline: time.cur_time().as_secs_f64() + f64::from(travel),
        committed: false,
    };
    world.add_comp(pulled, transition);
}

fn on_puller_moved(world: &mut World, puller: Entity, event: &mut LevelMoved) {
    let Some(pulled) = world.pulling_of(puller) else {
        return;
    };
    let Some(mut transition) = world.get_mut::<PullTransition>(pulled) else {
        return;
    };
    if transition.puller != puller || transition.destination != event.destination {
        return;
    }
    transition.committed = true;
    if !world.try_stop_pull(pulled, Some(puller)) {
        // Обычная отмена отпускания не может сохранять физический сустав
        // между этажами. Нативный JointRemoved чистит оба конца тяги.
        let joint = world.get::<Pullable>(pulled).and_then(|p| p.pull_joint_id.clone());
        if let Some(joint) = joint {
            world.remove_joint(pulled, &joint);
        }
    }
}

fn on_pulled_moved(world: &mut World, pulled: Entity, event: &mut LevelMoved) {
    let Some(transition) = world.get::<PullTransition>(pulled).copied() else {
        return;
    };
    if transition.committed
        && transition.destination.map == event.destination.map
        && transition.destination.z == event.destination.z
    {
        finish(world, pulled, transition);
    }
}

fn finish(world: &mut World, pulled: Entity, transition: PullTransition) {
    world.remove_comp::<PullTransition>(pulled);
    let puller = transition.puller;
    let (Some(from), Some(to)) = (world.map_coordinates(puller), world.map_coordinates(pulled))
    else {
        return;
    };
    if transition.committed
        && from.map == transition.destination.map
        && to.map == from.map
        && from.z == transition.destination.z
        && to.z == from.z
        && world.pulling_of(puller).is_none_or(|other| other == pulled)
        && world.puller_of(pulled).is_none_or(|other| other == puller)
        && world.in_range_unobstructed(puller, pulled, INTERACTION_RANGE)
    {
        world.try_start_pull(puller, pulled);
    }
}

fn update(world: &mut World) {
    let Some(time) = world.get_resource::<GameTime>() else {
        return;
    };
    let now = time.cur_time().as_secs_f64();
    let step = SPEED * time.frame_time();
    let mut query = world.query_filtered::<(Entity, &PullTransition), Without<Paused>>();
    let pending: Vec<_> = query.iter(world).map(|(item, state)| (item, *state)).collect();
    for (pulled, transition) in pending {
        let (Some(puller_at), Some(current)) = (
            world.map_coordinates(transition.puller),
            world.map_coordinates(pulled),
        ) else {
            world.remove_comp::<PullTransition>(pulled);
            continue;
        };
        if !transition.committed
            || puller_at.map != transition.destination.map
            || puller_at.z != transition.destination.z
            || current.map != transition.destination.map
            || world.puller_of(pulled).is_some_and(|other| other != transition.puller)
        {
            world.remove_comp::<PullTransition>(pulled);
            continue;
        }
        if current.z == transition.destination.z || now > transition.deadline {
            finish(world, pulled, transition);
            continue;
        }
        let delta = transition.destination.position - current.position;
        let next = if delta.length_squared() <= step * step {
            transition.destination.position
        } else {
            current.position + delta.normalize_or_zero() * step
        };
        let _ = world.set_world_position(pulled, next);
    }
}
