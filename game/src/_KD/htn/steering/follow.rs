//! Выбор направления для штатного InputMover и остановка при отсутствии прогресса.

use astrocore_console::ConfigWorldExt;
use astrocore_map::{Transform, TransformWorldExt};
use astrocore_math::Vec2;
use astrocore_movement::{InputMover, MoveButtons, RELATIVE_MOVEMENT, relative};
use bevy_ecs::{entity::Entity, world::World};

use super::{Paused, Status, Steering, juke, npc};

const POINT_RADIUS: f32 = 0.18;
const STALL_TIME: f32 = 1.5;
const PROGRESS_EPSILON: f32 = 0.025;

pub(super) struct Progress {
    best: f32,
    idle: f32,
}

impl Default for Progress {
    fn default() -> Self { Self { best: f32::INFINITY, idle: 0.0 } }
}

impl Progress {
    fn stalled(&mut self, distance: f32, dt: f32) -> bool {
        if distance + PROGRESS_EPSILON < self.best {
            self.best = distance;
            self.idle = 0.0;
        } else {
            self.idle += dt;
        }
        self.idle >= STALL_TIME
    }
}

pub(super) fn in_range(position: Vec2, goal: Vec2, range: f32) -> bool {
    position.distance(goal) <= if range > 0.0 { range } else { POINT_RADIUS }
}

fn buttons(delta: Vec2, walk: bool) -> MoveButtons {
    let x = delta.x.abs();
    let y = delta.y.abs();
    let diagonal_threshold = 0.414_213_57;
    let mut result = MoveButtons::NONE;
    if x > y * diagonal_threshold {
        result = result.union(if delta.x > 0.0 { MoveButtons::RIGHT } else { MoveButtons::LEFT });
    }
    if y > x * diagonal_threshold {
        result = result.union(if delta.y > 0.0 { MoveButtons::UP } else { MoveButtons::DOWN });
    }
    if walk && result != MoveButtons::NONE {
        result = result.union(MoveButtons::WALK);
    }
    result
}

fn finish(world: &mut World, actor: Entity, status: Status) -> Option<MoveButtons> {
    world.get_mut::<Steering>(actor)?.status = status;
    None
}

pub(super) fn step(world: &mut World, actor: Entity, dt: f32) -> Option<MoveButtons> {
    if !npc(world, actor) {
        return finish(world, actor, Status::NoPath);
    }
    let Some(mover) = world.get::<InputMover>(actor) else {
        return finish(world, actor, Status::NoPath);
    };
    if !mover.can_move || world.get::<Paused>(actor).is_some() || dt <= 0.0 || !dt.is_finite() {
        return None;
    }
    let grid = world.get::<Steering>(actor)?.grid;
    let Some((position, grid_pose)) = world.map_coordinates(actor).zip(world.world_transform(grid)) else {
        return finish(world, actor, Status::NoPath);
    };
    let input_angle = if world.cvar(&RELATIVE_MOVEMENT) {
        relative::get_parent_grid_angle(world, mover)
    } else {
        astrocore_math::Angle::ZERO
    };
    let same_grid = world.get::<Transform>(actor).and_then(Transform::grid) == Some(grid);
    let local = grid_pose.to_local(position.position);
    let origin = world.get::<Steering>(actor)?.origin;
    if !same_grid || !local.is_finite() || position.map != origin.map || position.z != origin.z {
        return finish(world, actor, Status::NoPath);
    }
    if let Some(level) = position.z.checked_sub(grid_pose.level)
        && let Some(offset) = juke::offset(world, actor, grid, level, local, dt)
    {
        let mut order = world.get_mut::<Steering>(actor)?;
        order.progress = Progress::default();
        return Some(buttons((-input_angle).rotate(grid_pose.rotation.rotate(offset)), false));
    }
    let mut order = world.get_mut::<Steering>(actor)?;
    if in_range(local, order.local_goal, order.range) {
        order.status = Status::InRange;
        return None;
    }
    order.status = Status::Moving;
    while order.steps.get(order.index).is_some_and(|tile| local.distance(tile.center()) <= POINT_RADIUS) {
        order.index += 1;
        order.progress = Progress::default();
    }
    let next = order.steps.get(order.index).map_or(order.local_goal, |tile| tile.center());
    let distance = local.distance(next);
    if order.progress.stalled(distance, dt) {
        order.status = Status::NoPath;
        return None;
    }
    let delta = (-input_angle).rotate(grid_pose.rotation.rotate(next - local));
    Some(buttons(delta, distance < 0.5))
}

#[cfg(test)]
#[path = "tests.rs"]
mod tests;
