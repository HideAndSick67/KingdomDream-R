//! Content.Server/NPC/{Systems/NPCUtilitySystem,HTN/PrimitiveTasks/Operators/UtilityOperator}.cs,
//! KingdomDream @ bb84097c31a1bab3c6d1712fb9aab865ca1e56c4. Исполняет исходные YAML
//! запросы NearbyHostilesQuery, в том числе NearbyMeleeTargets. Нет пока UtilityService,
//! прочих источников/фильтров и исключений фракций (привязанность, временная вражда).

mod curve;
mod hostiles;

use astrocore_data::DataNode;
use astrocore_map::{EntityCoordinates, TransformWorldExt};
use astrocore_math::Vec2;
use astrocore_prototypes::Prototypes;
use bevy_ecs::{entity::Entity, world::World};

use crate::entity_effects::{tag, text};
use crate::htn::Primitive;

use super::{Blackboard, Value};

pub(super) use hostiles::Candidates;

pub(super) fn plan(
    world: &World, candidates: &Candidates, actor: Entity, primitive: &Primitive, board: &Blackboard,
) -> Option<Blackboard> {
    let node = &primitive.operator;
    let query = text(node, "proto")?;
    let target = choose(world, candidates, actor, board, &query)?;
    let key = text(node, "key").unwrap_or_else(|| "Target".to_owned());
    let key_at = text(node, "keyCoordinates").unwrap_or_else(|| "TargetCoordinates".to_owned());
    let mut after = board.clone();
    after.values.insert(key, Value::Entity(target));
    after.values.insert(key_at, Value::ParentCoordinates(EntityCoordinates::new(target, Vec2::ZERO)));
    Some(after)
}

pub(super) fn choose(
    world: &World, candidates: &Candidates, actor: Entity, board: &Blackboard, id: &str,
) -> Option<Entity> {
    let prototypes = world.get_resource::<Prototypes>()?;
    let query = prototypes.resolved_node("utilityQuery", id)?;
    // NearbyHostilesQuery допустимо повторить: в референсе объединяется множество.
    let sources = query.get("query")?.as_seq()?;
    if sources.is_empty() || !sources.iter().all(|node| tag(node) == "NearbyHostilesQuery") {
        return None;
    }
    let nodes = query.get("considerations").and_then(DataNode::as_seq).unwrap_or_default();
    let considerations: Vec<_> = nodes.iter().map(|node| {
        let rule = hostiles::Rule::read(node, board)?;
        let curve = curve::Curve::read(node.get("curve")?, prototypes, 8)?;
        Some((rule, curve))
    }).collect::<Option<_>>()?;
    let limit = query.get("limit").and_then(DataNode::as_str)
        .and_then(|v| v.parse::<usize>().ok()).unwrap_or(128);
    let current = match board.values.get("Target") {
        Some(Value::Entity(target)) => Some(*target),
        _ => None,
    };
    let vision = board.number(if current.is_some() { "AggroVisionRadius" } else { "VisionRadius" }).unwrap_or(10.0);
    let context = hostiles::Context::new(world, actor, current, vision)?;
    let power = 1.0 / considerations.len().max(1) as f32;

    let mut best = None;
    let mut highest = 0.0;
    let mut accepted = 0;
    for &entity in candidates.on_level(context.origin) {
        if accepted > limit { break; }
        let Some(target) = context.hostile(world, entity) else { continue };
        let mut score = 1.0;
        for (rule, curve) in &considerations {
            let input = rule.score(world, &context, &target);
            score *= curve.eval(input).powf(power);
            if score <= highest { break; }
        }
        if score > 0.0 {
            accepted += 1;
            if score > highest {
                highest = score;
                best = Some(entity);
            }
        }
    }
    best.filter(|entity| world.map_coordinates(*entity).is_some())
}
