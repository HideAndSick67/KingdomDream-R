//! Репликация только высоты, необходимой для визуального следа CEZFlyer.
//! Референс: Content.Client/_CE/ZLevels/Flight/CEClientZFlightSystem.cs и
//! Content.Client/_CE/ZLevels/Core/CEClientZLevelsSystem.cs,
//! KingdomDream @ bb84097c31a1bab3c6d1712fb9aab865ca1e56c4.
//! Нет пока: предсказания вертикальной физики и общего смещения спрайтов на высоте.

use astrocore_net::NetRegistryWorldExt;
use bevy_ecs::{component::Component, entity::Entity, world::World};
use serde::{Deserialize, Serialize};

use super::flight;
use crate::Side;

#[derive(Component, Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
struct FlightTraceHeight(f32);

pub(super) fn sample(world: &mut World, entity: Entity, local_height: f32) {
    if !local_height.is_finite() || flight::active_trace(world, entity).is_none() {
        return;
    }
    if let Some(mut height) = world.get_mut::<FlightTraceHeight>(entity) {
        if (height.0 - local_height).abs() > 0.001 {
            height.0 = local_height;
        }
    } else {
        world.entity_mut(entity).insert(FlightTraceHeight(local_height));
    }
}

pub(super) fn install(world: &mut World, side: Side) {
    world.register_net_serde::<FlightTraceHeight>();
    if !side.is_server() {
        #[cfg(feature = "client")]
        client::install(world);
    }
}

#[cfg(feature = "client")]
mod client {
    use astrocore_client::Sprite;
    use astrocore_ecs::{
        ComponentStartup, EventWorldExt, GameTime, GameWorldExt, LifecycleWorldExt, Paused, Update,
    };
    use astrocore_map::{SpawnWorldExt, TransformWorldExt};
    use astrocore_math::Vec2;
    use astrocore_prototypes::Prototypes;
    use bevy_ecs::query::Without;

    use super::{Component, Entity, FlightTraceHeight, World, flight};

    const EMIT_INTERVAL: f64 = 0.2;
    const HEIGHT_TO_OFFSET: f32 = 0.7;

    #[derive(Component)]
    struct LocalClock {
        offset: Vec2,
        next_emit: f64,
    }

    #[derive(Component)]
    struct LocalTrail {
        expires: f64,
    }

    fn lifetime(world: &World, prototype: &str) -> f64 {
        world
            .get_resource::<Prototypes>()
            .and_then(|all| all.entity(prototype))
            .and_then(|proto| proto.component("TimedDespawn"))
            .and_then(|timed| timed.node.get("lifetime"))
            .and_then(|lifetime| astrocore_data::from_node::<f64>(lifetime).ok())
            .filter(|seconds| seconds.is_finite() && *seconds > 0.0)
            .unwrap_or(1.0)
    }

    fn update(world: &mut World) {
        let now = world.resource::<GameTime>().cur_time().as_secs_f64();
        let expired: Vec<_> = world
            .query::<(Entity, &LocalTrail)>()
            .iter(world)
            .filter(|(_, trail)| trail.expires <= now)
            .map(|(effect, _)| effect)
            .collect();
        for effect in expired {
            world.delete_entity(effect);
        }

        let mut query = world.query_filtered::<
            (Entity, &Sprite, &FlightTraceHeight, Option<&LocalClock>),
            Without<Paused>,
        >();
        let due: Vec<_> = query
            .iter(world)
            .filter(|(_, _, _, clock)| clock.is_none_or(|clock| clock.next_emit <= now))
            .filter_map(|(entity, sprite, height, clock)| {
                let prototype = flight::active_trace(world, entity)?.to_owned();
                let at = world.coordinates(entity)?;
                let base = clock.map_or(sprite.offset, |clock| clock.offset);
                Some((entity, prototype, at, base, height.0))
            })
            .collect();

        for (entity, prototype, at, base, height) in due {
            world.entity_mut(entity).insert(LocalClock {
                offset: base,
                next_emit: now + EMIT_INTERVAL,
            });
            let expires = now + lifetime(world, &prototype);
            let Ok(effect) = world.spawn_attached(&prototype, at) else {
                continue;
            };
            if let Some(mut sprite) = world.get_mut::<Sprite>(effect) {
                sprite.offset = base + Vec2::new(0.0, height * HEIGHT_TO_OFFSET);
            }
            world.entity_mut(effect).insert(LocalTrail { expires });
        }
    }

    pub(super) fn install(world: &mut World) {
        world.subscribe::<flight::CeZFlyer, ComponentStartup>(|world, entity, _| {
            if let Some(offset) = world.get::<Sprite>(entity).map(|sprite| sprite.offset) {
                world.entity_mut(entity).insert(LocalClock { offset, next_emit: 0.0 });
            }
        });
        world.add_game_systems(Update, update);
    }
}
