//! Content.Server/NPC/HTN/PrimitiveTasks/Operators/{PickAccessibleOperator,RandomOperator}.cs,
//! KingdomDream @ bb84097c31a1bab3c6d1712fb9aab865ca1e56c4. Поддерживает обход IdleCompound;
//! нет пока IdleSpinCompound (операторы поворота), флагов навмеша и маршрутов между этажами.

use astrocore_ecs::GameRng;
use bevy_ecs::{entity::Entity, world::World};

use crate::{entity_effects::text, htn::{Primitive, nav::random_route}};

use super::{Blackboard, PreparedRoute, Value};

pub(super) fn pick(world: &World, actor: Entity, op: &Primitive, board: &Blackboard, rng: &mut GameRng) -> Option<Blackboard> {
    let key = text(&op.operator, "rangeKey")?;
    let explicit = board.number(&key).unwrap_or(0.0);
    let range = if explicit == 0.0 { 7.0 } else { explicit };
    let (origin, goal, grid, route) = random_route(world, actor, range, rng).ok()?;
    let key_target = text(&op.operator, "targetCoordinates").unwrap_or_else(|| "TargetCoordinates".to_owned());
    let key_path = text(&op.operator, "pathfindKey").unwrap_or_else(|| "MovementPathfind".to_owned());
    let mut after = board.clone();
    after.values.insert(key_target, Value::Coordinates(goal));
    after.values.insert(key_path, Value::Route(PreparedRoute { origin, goal, grid, range: 0.0, route }));
    Some(after)
}

pub(super) fn random(op: &Primitive, board: &Blackboard, rng: &mut GameRng) -> Option<Blackboard> {
    let destination = text(&op.operator, "targetKey")?;
    let min = text(&op.operator, "minKey")?;
    let max = text(&op.operator, "maxKey")?;
    let min = board.number(&min).unwrap_or(if min == "MinimumIdleTime" { 2.0 } else { 0.0 });
    let max = board.number(&max).unwrap_or(if max == "MaximumIdleTime" { 7.0 } else { 0.0 });
    if !min.is_finite() || !max.is_finite() { return None; }
    let mut after = board.clone();
    after.values.insert(destination, Value::Range(rng.range_f32(min, max)));
    Some(after)
}
