//! Адаптер слежения за подвижной целью: ограничивает перестроение маршрута. Сама
//! механика остаётся на штатном HTN steering, без прямого изменения позиции.

use astrocore_map::MapCoordinates;
use bevy_ecs::{entity::Entity, world::World};

use crate::htn::{nav::Options, steering};

const TARGET_DRIFT: f32 = 0.45;
const ROUTE_COOLDOWN: f64 = 0.45;

pub(super) fn pursue(
    world: &mut World, actor: Entity, goal: MapCoordinates, range: f32, next: &mut f64, now: f64,
) -> bool {
    if steering::status(world, actor) == Some(steering::Status::NoPath) {
        return false;
    }
    if now < *next || steering::moving_to(world, actor, goal, TARGET_DRIFT) {
        return true;
    }
    *next = now + ROUTE_COOLDOWN;
    steering::start(world, actor, goal, Options { arrival_radius: range, ..Options::default() }).is_ok()
}
