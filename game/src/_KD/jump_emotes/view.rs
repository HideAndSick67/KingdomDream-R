//! Content.Client/_KD/Animation/KDJumpAnimationSystem.cs, KingdomDream @
//! bb84097c31a1bab3c6d1712fb9aab865ca1e56c4. Меняется только смещение Sprite.

use astrocore_client::Sprite;
use astrocore_ecs::{EventWorldExt, GameTime, GameWorldExt, PostUpdate};
use astrocore_net::{AppearanceChange, AppearanceValue, AppearanceWorldExt, Detached};
use bevy_ecs::{component::Component, entity::Entity, query::Has, world::World};

use super::{KDJumpAnimation, KEY, motion};

#[derive(Component)]
struct Seen(i64);

#[derive(Clone, Copy, Component)]
struct Track {
    start: f64,
    hop: bool,
    applied: f32,
}

fn time(world: &World) -> f64 {
    world.resource::<GameTime>().cur_time().as_secs_f64()
}

fn state_changed(world: &mut World, entity: Entity, _: &mut AppearanceChange) {
    let Some(AppearanceValue::Int(sequence)) = world.appearance(entity, KEY) else {
        return;
    };
    let sequence = *sequence;
    if world.get::<Seen>(entity).is_some_and(|previous| previous.0 == sequence) {
        return;
    }
    let track = Track {
        start: time(world),
        hop: sequence & 1 != 0,
        applied: world.get::<Track>(entity).map_or(0.0, |old| old.applied),
    };
    world.entity_mut(entity).insert((Seen(sequence), track));
}

fn animate(world: &mut World) {
    let now = time(world);
    let mut query = world.query::<(Entity, &Track, Has<KDJumpAnimation>, Has<Detached>)>();
    let active: Vec<_> = query.iter(world).map(|(entity, track, marked, detached)| {
        let next = (marked && !detached)
            .then(|| motion::height(now - track.start, track.hop))
            .flatten();
        (entity, track.applied, next)
    }).collect();
    for (entity, previous, next) in active {
        let offset = next.unwrap_or(0.0);
        if let Some(mut sprite) = world.get_mut::<Sprite>(entity) {
            if previous != offset {
                sprite.offset.y += offset - previous;
            }
            if let Some(mut track) = world.get_mut::<Track>(entity) {
                track.applied = offset;
            }
        } else if let Some(mut track) = world.get_mut::<Track>(entity) {
            track.applied = 0.0;
        }
        if next.is_none() {
            world.entity_mut(entity).remove::<Track>();
        }
    }
}

pub(super) fn install(world: &mut World) {
    world.subscribe::<KDJumpAnimation, AppearanceChange>(state_changed);
    world.add_game_systems(PostUpdate, animate);
}
