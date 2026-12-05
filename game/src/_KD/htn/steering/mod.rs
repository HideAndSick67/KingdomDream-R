//! Серверная часть MoveTo: Content.Server/NPC/HTN/PrimitiveTasks/Operators/MoveToOperator.cs
//! и Content.Server/NPC/Systems/NPCSteeringSystem{,.Context,.Obstacles}.cs,
//! KingdomDream @ bb84097c31a1bab3c6d1712fb9aab865ca1e56c4.
//! Как в референсе: начало, движение, достижение дистанции/нет пути и явная отмена.
//! Здесь Astrocore следует к центрам тайлов штатным вводом движения. Нет пока:
//! движущейся цели, LOS, обхода динамики и перепланирования.

mod follow;
pub(super) mod juke;

use astrocore_ecs::{EventWorldExt, GameTime, GameWorldExt, Paused, Update};
use astrocore_map::{InContainer, MapCoordinates, TileCoord, Transform, TransformWorldExt};
use astrocore_math::Vec2;
use astrocore_movement::{InputMover, MobMover, MoveButtons, MovementSystems};
use astrocore_net::{Actor, PlayerAttached};
use bevy_ecs::{
    component::Component, entity::Entity, schedule::IntoScheduleConfigs, world::World,
};

use crate::mobs::{MobState, MobStateComponent};
use super::{Htn, nav::{Options, Route, SearchError, route_for_actor}};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Status {
    Moving,
    InRange,
    NoPath,
}

/// Только локальное состояние выполнения операции, не прототип и не сетевой компонент.
#[derive(Component)]
struct Steering {
    grid: Entity,
    origin: MapCoordinates,
    local_goal: Vec2,
    range: f32,
    steps: Vec<TileCoord>,
    index: usize,
    progress: follow::Progress,
    status: Status,
    owned_input: MoveButtons,
}

fn npc(world: &World, actor: Entity) -> bool {
    world.get::<Actor>(actor).is_none()
        && world.get::<MobMover>(actor).is_some()
        && world.get::<Htn>(actor).is_some_and(|htn| htn.enabled)
        && world.get::<MobStateComponent>(actor).is_some_and(|state| state.current_state == MobState::Alive)
        && world.get::<InContainer>(actor).is_none()
}

pub(super) fn moving_to(world: &World, actor: Entity, goal: MapCoordinates, tolerance: f32) -> bool {
    world.get::<Steering>(actor).is_some_and(|order| {
        order.status == Status::Moving && order.origin.map == goal.map && order.origin.z == goal.z
            && world.world_transform(order.grid).is_some_and(|frame| {
                frame.to_world(order.local_goal).distance(goal.position) <= tolerance
            })
    })
}

pub fn status(world: &World, actor: Entity) -> Option<Status> {
    world.get::<Steering>(actor).map(|state| state.status)
}

pub fn start(world: &mut World, actor: Entity, goal: MapCoordinates, options: Options) -> Result<Status, SearchError> {
    start_with_route(world, actor, goal, options, None)
}

pub(super) fn start_with_route(
    world: &mut World, actor: Entity, goal: MapCoordinates, options: Options, route: Option<Route>,
) -> Result<Status, SearchError> {
    cancel(world, actor);
    if !npc(world, actor) || !world.get::<InputMover>(actor).is_some_and(|mover| mover.held == MoveButtons::NONE)
        || !goal.position.is_finite() || !options.arrival_radius.is_finite() || options.arrival_radius < 0.0
    {
        return Err(SearchError::InvalidEndpoint);
    }

    let origin = world.map_coordinates(actor).ok_or(SearchError::InvalidEndpoint)?;
    if origin.map != goal.map || origin.z != goal.z {
        return Err(SearchError::DifferentLevel);
    }
    let grid = world.get::<Transform>(actor).and_then(Transform::grid).ok_or(SearchError::InvalidEndpoint)?;
    let at = world.world_transform(grid).ok_or(SearchError::InvalidEndpoint)?;
    let local_goal = at.to_local(goal.position);
    let in_range = follow::in_range(at.to_local(origin.position), local_goal, options.arrival_radius);
    let steps = match (in_range, route) {
        (true, _) => Vec::new(),
        (false, Some(route)) => route.steps,
        (false, None) => route_for_actor(world, actor, goal, options)?.steps,
    };
    let status = if in_range { Status::InRange } else { Status::Moving };
    world.entity_mut(actor).insert(Steering {
        grid, origin, local_goal, range: options.arrival_radius, steps, index: 0,
        progress: follow::Progress::default(), status, owned_input: MoveButtons::NONE,
    });
    Ok(status)
}

fn release(world: &mut World, actor: Entity, held: MoveButtons) {
    if held != MoveButtons::NONE
        && let Some(mut mover) = world.get_mut::<InputMover>(actor)
        && mover.held == held
    {
        mover.held = MoveButtons::NONE;
    }
}

pub fn cancel(world: &mut World, actor: Entity) {
    // Не затираем ввод игрока при поздней отмене оператором.
    if world.get::<Actor>(actor).is_none() {
        clear_order(world, actor);
    } else if let Ok(mut entity) = world.get_entity_mut(actor) {
        entity.remove::<Steering>();
    }
}

fn clear_order(world: &mut World, actor: Entity) {
    if let Some(held) = world.get::<Steering>(actor).map(|state| state.owned_input) {
        release(world, actor, held);
        world.entity_mut(actor).remove::<Steering>();
    }
}

pub(super) fn update(world: &mut World) {
    let dt = world.resource::<GameTime>().frame_time();
    let actors: Vec<_> = world.query::<(Entity, &Steering)>().iter(world)
        .filter_map(|(entity, state)| (state.status == Status::Moving || (state.status == Status::InRange && juke::is_active(world, entity))).then_some(entity))
        .collect();
    for actor in actors {
        if world.get::<Actor>(actor).is_some() {
            cancel(world, actor);
            continue;
        }
        let buttons = follow::step(world, actor, dt);
        let Some(old) = world.get::<Steering>(actor).map(|state| state.owned_input) else { continue };
        if let Some(next) = buttons {
            if let Some(mut mover) = world.get_mut::<InputMover>(actor)
                && mover.held == old
            {
                mover.held = next;
                world.get_mut::<Steering>(actor).expect("приказ существует").owned_input = next;
            } else {
                cancel(world, actor);
            }
        } else {
            release(world, actor, old);
            world.get_mut::<Steering>(actor).expect("приказ существует").owned_input = MoveButtons::NONE;
        }
    }
}

pub(super) fn install(world: &mut World) {
    world.subscribe_broadcast::<PlayerAttached>(|world, event| {
        clear_order(world, event.entity);
        juke::clear(world, event.entity);
    });
    world.add_game_systems(Update, update.before(MovementSystems));
}
