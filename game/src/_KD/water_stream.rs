//! Течение: Content.Server/_KD/Water/WaterStreamSystem.cs и
//! Content.Shared/_KD/Water/Components/WaterStreamComponent.cs,
//! KingdomDream @ bb84097c31a1bab3c6d1712fb9aab865ca1e56c4.
//! Нет пока: стрелок маппинга и предсказания течения на клиенте.

use std::collections::HashMap;

use astrocore_ecs::{GameTime, GameWorldExt, Paused, RegistryWorldExt, Update};
use astrocore_map::{InContainer, MapGrid, Transform, TransformWorldExt};
use astrocore_math::{Angle, Vec2};
use astrocore_movement::{InputMover, MovementSystems};
use astrocore_physics::{BodyType, Physics, PhysicsWorldExt};
use bevy_ecs::{
    component::Component, entity::Entity, query::Without, schedule::IntoScheduleConfigs, world::World,
};
use serde::{Deserialize, Serialize};

use crate::{Side, ghost::Ghost, mobs::MobStateComponent, pulling::Pullable, standing::StandingState};

#[derive(Clone, Copy, Debug, Component, Deserialize, Serialize)]
#[serde(default, rename_all = "camelCase")]
struct WaterStream {
    stream_speed: f32,
    range: f32,
    standing_character_multiplier: f32,
    lying_character_multiplier: f32,
}

impl Default for WaterStream {
    fn default() -> Self {
        Self {
            stream_speed: 1.0,
            range: 1.0,
            standing_character_multiplier: 0.5,
            lying_character_multiplier: 1.0,
        }
    }
}

impl WaterStream {
    fn target_speed(self, standing: Option<bool>) -> f32 {
        let multiplier = match standing {
            None => 1.0,
            Some(true) => self.standing_character_multiplier,
            Some(false) => self.lying_character_multiplier,
        };
        if multiplier > 0.0 {
            self.stream_speed * multiplier
        } else {
            0.0
        }
    }
}

#[derive(Clone, Copy)]
struct Body {
    entity: Entity,
    position: Vec2,
    axes: Angle,
    standing: Option<bool>,
}

fn cell(position: Vec2, size: f32) -> (i32, i32) {
    let cell = (position / size).floor().as_ivec2();
    (cell.x, cell.y)
}

fn direction(local: Angle, parent: Angle) -> Vec2 {
    // В исходнике нулевой поворот направляет поток вниз; направление задано
    // локальным углом. Переводим его из системы грида в мировую.
    parent.rotate(Vec2::new(-local.0.sin(), -local.0.cos()))
}

fn apply_streams(world: &mut World, dt: f32) {
    let mut emitters = world.query_filtered::<(Entity, &WaterStream, &Transform), Without<Paused>>();
    let streams: Vec<_> = emitters
        .iter(world)
        .filter(|(_, stream, _)| stream.range > 0.0 && stream.range.is_finite()
            && stream.stream_speed.is_finite() && stream.stream_speed != 0.0)
        .filter_map(|(entity, stream, transform)| {
            let map = transform.map()?;
            let at = world.world_transform(entity)?;
            let local = transform.local_rotation();
            Some((entity, *stream, map, at, direction(local, at.rotation - local)))
        })
        .filter(|(_, _, _, at, direction)| at.position.is_finite() && direction.is_finite())
        .collect();
    if streams.is_empty() {
        return;
    }

    // Один индекс ближайших тел за такт. Размер ячейки не меньше наибольшего
    // радиуса: даже для широкого потока хватает соседней ячейки в каждом направлении.
    let size = streams.iter().map(|(_, stream, ..)| stream.range).fold(1.0, f32::max);
    let mut nearby = HashMap::<(Entity, i16, i32, i32), Vec<Body>>::new();
    let mut bodies =
        world.query_filtered::<(Entity, &Physics, &Transform), (Without<Ghost>, Without<InContainer>, Without<MapGrid>)>();
    for (entity, physics, transform) in bodies.iter(world) {
        if physics.body_type == BodyType::Static
            || (world.get::<Paused>(entity).is_some() && !physics.ignore_paused)
        {
            continue;
        }
        let is_mob = world.get::<MobStateComponent>(entity).is_some();
        if is_mob
            && world.get::<InputMover>(entity).is_some_and(|mover| mover.can_move)
            && !world.get::<Pullable>(entity).is_some_and(|pull| pull.puller.is_some())
        {
            // В Astrocore активный мувер сам управляет скоростью даже без нажатых клавиш.
            continue;
        }
        let Some(map) = transform.map() else { continue };
        let root = transform.grid().unwrap_or(map);
        if world.parent(entity) != Some(root) {
            continue;
        }
        let (Some(at), Some(axes)) = (world.world_transform(entity), world.world_transform(root))
        else {
            continue;
        };
        if !at.position.is_finite() {
            continue;
        }
        let (x, y) = cell(at.position, size);
        let standing = is_mob.then(|| world.get::<StandingState>(entity).is_none_or(|state| state.standing));
        nearby.entry((map, at.level, x, y)).or_default().push(Body {
            entity, position: at.position, axes: axes.rotation, standing,
        });
    }

    for (entity, stream, map, at, flow) in streams {
        let (x, y) = cell(at.position, size);
        for i in x.saturating_sub(1)..=x.saturating_add(1) {
            for j in y.saturating_sub(1)..=y.saturating_add(1) {
                let Some(bodies) = nearby.get(&(map, at.level, i, j)) else { continue };
                for body in bodies {
                    if body.entity == entity || body.position.distance(at.position) > stream.range {
                        continue;
                    }
                    let speed = stream.target_speed(body.standing);
                    if speed == 0.0 || !speed.is_finite() {
                        continue;
                    }
                    let Some(physics) = world.get::<Physics>(body.entity) else { continue };
                    let target = (-body.axes).rotate(flow * speed);
                    let acceleration = if body.standing.is_some() { 5.0 } else { 15.0 };
                    let velocity = crate::conveyor::accelerate(
                        physics.linear_velocity, target, acceleration, dt,
                    );
                    world.set_linear_velocity(body.entity, velocity);
                }
            }
        }
    }
}

fn update(world: &mut World) {
    let dt = world.resource::<GameTime>().frame_time();
    apply_streams(world, dt);
}

pub(super) fn install(world: &mut World, side: Side) {
    world.register_data_component::<WaterStream>();
    if side.is_server() {
        world.add_game_systems(Update, update.after(MovementSystems));
    }
}

#[cfg(test)]
#[path = "water_stream_tests.rs"]
mod tests;
