//! Вертикальная физика по CESharedZLevelsSystem.Movement.cs и .Activation.cs,
//! KingdomDream @ bb84097c31a1bab3c6d1712fb9aab865ca1e56c4.
//! Нет пока: клиентское предсказание.

use astrocore_ecs::{EventWorldExt, GameTime, GameWorldExt, MetaData, Paused, RegistryWorldExt, Update};
use astrocore_map::{MapWorldExt, Transform, TransformWorldExt};
use astrocore_physics::{BodyStatus, BodyType, Physics};
use bevy_ecs::{
    entity::Entity,
    query::{With, Without},
    world::World,
};

use super::{air_caught, chasm, components::{CeZLevelHighGround, CeZPhysics}, flight, flight_trail, ground, network};
use crate::Side;

const GRAVITY: f32 = 9.8;
const SPEED_LIMIT: f32 = 20.0;
const IMPACT_SPEED: f32 = 3.0;

#[derive(Clone, Copy, Debug)]
pub struct LevelHit {
    pub impact_speed: f32,
}

#[derive(Clone, Copy, Debug)]
pub struct LevelFell;

pub(crate) fn install(world: &mut World, side: Side) {
    world.register_data_component_as::<CeZPhysics>("CEZPhysics");
    world.register_data_component_as::<CeZLevelHighGround>("CEZLevelHighGround");
    if side.is_server() {
        world.add_game_systems(Update, update);
    }
}

fn world_body(world: &World, entity: Entity) -> Option<BodyStatus> {
    if world.get::<MetaData>(entity).is_some_and(MetaData::terminating) {
        return None;
    }
    let transform = world.get::<Transform>(entity)?;
    let parent = world.parent(entity);
    if transform.anchored()
        || parent.is_none()
        || (parent != transform.map() && parent != transform.grid())
    {
        return None;
    }
    let physics = world.get::<Physics>(entity)?;
    (physics.body_type != BodyType::Static).then_some(physics.body_status)
}

fn update(world: &mut World) {
    let Some(time) = world.get_resource::<GameTime>() else {
        return;
    };
    let dt = time.frame_time();
    let mut active = world.query_filtered::<Entity, (With<CeZPhysics>, Without<Paused>)>();
    let entities: Vec<_> = active.iter(world).collect();
    for entity in entities {
        step(world, entity, dt);
    }
}

fn step(world: &mut World, entity: Entity, dt: f32) {
    if chasm::in_progress(world, entity) {
        return;
    }
    let Some(status) = world_body(world, entity) else {
        return;
    };
    let Some(position) = world.map_coordinates(entity) else {
        return;
    };
    if !network::contains(world, position) {
        return;
    }
    let Some(mut state) = world.get::<CeZPhysics>(entity).cloned() else {
        return;
    };

    let ground = ground::below(world, position, state.velocity);
    state.current_ground_height = ground.map_or(-1.0, |floor| floor.height);
    state.current_sticky_ground = ground.is_some_and(|floor| floor.sticky);
    state.current_z_level = i32::from(position.z);
    if air_caught::is_active(world, entity) {
        state.velocity = air_caught::correction(state.local_position);
    } else if status == BodyStatus::OnGround {
        let delta = flight::velocity_delta(
            world, entity, position.z, state.local_position, state.velocity,
        ).unwrap_or(-GRAVITY * state.gravity_multiplier);
        state.velocity += delta * dt;
    }
    state.local_position += state.velocity * dt;

    let mut hit = None;
    if let Some(floor) = ground {
        let distance = state.local_position - floor.height;
        if (state.auto_step && distance < 0.0) || floor.sticky {
            state.local_position = floor.height;
        }
        if state.velocity < 0.0 && distance <= 0.05 {
            if -state.velocity >= IMPACT_SPEED {
                hit = Some(-state.velocity);
            }
            state.velocity = -state.velocity * state.bounciness;
        }
    }

    let mut fell = false;
    if state.local_position < 0.0 {
        if network::move_by(world, entity, -1) {
            state.local_position += 1.0;
            fell = !state.current_sticky_ground;
        } else {
            if network::offset(world, position, -1).is_none()
                && ground.is_none()
                && chasm::begin_below_network(world, entity)
            {
                return;
            }
            // Статус, наложенный обработчиком провала, уже записал собственную высоту.
            if air_caught::is_active(world, entity) {
                return;
            }
            // При отмене попытки или при неудаче перехода остаёмся на этом этаже.
            state.local_position = 0.0;
            state.velocity = 0.0;
        }
    } else if state.local_position >= 1.0 {
        let ceiling = network::offset(world, position, 1)
            .is_some_and(|above| world.tile_at(above).is_some());
        if ceiling {
            if state.velocity.abs() >= IMPACT_SPEED {
                hit = Some(state.velocity.abs());
            }
            state.local_position = 1.0;
            state.velocity = -state.velocity * state.bounciness;
        } else if network::move_by(world, entity, 1) {
            state.local_position -= 1.0;
        }
    }
    state.velocity = state.velocity.clamp(-SPEED_LIMIT, SPEED_LIMIT);
    if let Some(position) = world.map_coordinates(entity) {
        state.current_z_level = i32::from(position.z);
    }
    let trace_height = state.local_position;
    if let Some(mut component) = world.get_mut::<CeZPhysics>(entity) {
        *component = state;
    }
    flight_trail::sample(world, entity, trace_height);
    if let Some(impact_speed) = hit {
        world.raise(entity, &mut LevelHit { impact_speed });
    }
    if fell {
        world.raise(entity, &mut LevelFell);
    }
}
