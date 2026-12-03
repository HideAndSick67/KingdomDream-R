//! Серверная механика ChasmSystem.cs и TryMoveDownOrChasm, KingdomDream
//! @ bb84097c31a1bab3c6d1712fb9aab865ca1e56c4.
//! Нет пока: крюка как подписчика попытки и предсказания клиентского звука.

use astrocore_audio::{AudioWorldExt, SoundSpecifier};
use astrocore_ecs::{
    ComponentStartup, EntityUnpaused, EventWorldExt, GameTime, GameWorldExt, LifecycleWorldExt,
    MetaData, Paused, RegistryWorldExt, Update,
};
use astrocore_net::NetRegistryWorldExt;
use bevy_ecs::{entity::Entity, query::Without, world::World};

use crate::{
    Side,
    action_blocker::{UpdateCanMove, update_can_move},
    inventory::{SlotFlags, worn_items},
    step_trigger::{StepTriggerAttempt, StepTriggeredOff},
};

use super::components::{Chasm, ChasmFalling, falling_sound};

/// Подписчики на падающей сущности или на её одежде могут предотвратить провал.
#[derive(Clone, Copy, Debug)]
pub struct ChasmAttempt {
    pub faller: Entity,
    pub source: Option<Entity>,
    pub cancelled: bool,
}

pub(in crate::ce::z_levels) fn install(world: &mut World, side: Side) {
    world.register_data_component::<Chasm>();
    world.register_data_component::<ChasmFalling>();
    world.register_net_serde::<ChasmFalling>();
    world.subscribe::<ChasmFalling, UpdateCanMove>(|_, _, event| event.cancelled = true);
    world.subscribe::<ChasmFalling, ComponentStartup>(|world, entity, _| {
        update_can_move(world, entity);
    });
    if !side.is_server() {
        return;
    }

    world.subscribe::<ChasmFalling, EntityUnpaused>(|world, entity, event| {
        if let Some(mut falling) = world.get_mut::<ChasmFalling>(entity)
            && let Some(deadline) = &mut falling.next_deletion_time
        {
            *deadline += event.paused_for.as_secs_f64();
        }
    });
    world.subscribe::<Chasm, StepTriggerAttempt>(|world, source, event| {
        if !event.cancelled {
            event.cancelled = !attempt(world, event.tripper, Some(source), false);
            event.continues = !event.cancelled;
        }
    });
    world.subscribe::<Chasm, StepTriggeredOff>(|world, source, event| {
        let Some(sound) = world.get::<Chasm>(source).map(|chasm| chasm.falling_sound.clone()) else {
            return;
        };
        begin(world, event.tripper, source, &sound);
    });
    world.add_game_systems(Update, remove_expired);
}

pub(in crate::ce::z_levels) fn in_progress(world: &World, entity: Entity) -> bool {
    world.get::<ChasmFalling>(entity).is_some()
}

fn attempt(world: &mut World, faller: Entity, source: Option<Entity>, relay: bool) -> bool {
    let mut event = ChasmAttempt { faller, source, cancelled: false };
    world.raise(faller, &mut event);
    if relay && !event.cancelled {
        for item in worn_items(world, faller, SlotFlags(u32::MAX)) {
            world.raise(item, &mut event);
            if event.cancelled {
                break;
            }
        }
    }
    !event.cancelled
}

pub(in crate::ce::z_levels) fn begin_below_network(world: &mut World, entity: Entity) -> bool {
    !in_progress(world, entity)
        && attempt(world, entity, None, true)
        && begin(world, entity, entity, &falling_sound())
}

fn begin(world: &mut World, faller: Entity, source: Entity, sound: &SoundSpecifier) -> bool {
    if in_progress(world, faller)
        || world.get::<MetaData>(faller).is_some_and(MetaData::terminating)
    {
        return false;
    }
    let Some(now) = world.get_resource::<GameTime>().map(|time| time.cur_time().as_secs_f64())
    else {
        return false;
    };
    let mut state = ChasmFalling::default();
    state.next_deletion_time = Some(now + state.deletion_time);
    if !world.add_comp(faller, state) {
        return false;
    }
    world.play_entity(sound, source, None);
    true
}

fn remove_expired(world: &mut World) {
    let Some(now) = world.get_resource::<GameTime>().map(|time| time.cur_time().as_secs_f64())
    else {
        return;
    };
    let mut falling = world.query_filtered::<(Entity, &ChasmFalling), Without<Paused>>();
    let expired: Vec<_> = falling
        .iter(world)
        .filter(|(_, state)| state.next_deletion_time.is_some_and(|deadline| deadline <= now))
        .map(|(entity, _)| entity)
        .collect();
    for entity in expired {
        world.queue_delete(entity);
    }
}
