//! Content.Server/NPC/{Queries/UtilityService,HTN/HTNSystem}.cs,
//! KingdomDream @ bb84097c31a1bab3c6d1712fb9aab865ca1e56c4.
//! Как в HTNSystem, текущая операция обновляет ключ по результатам Utility, когда
//! после перепланирования сохраняется старый план. minCooldown/maxCooldown есть
//! в схеме C#, но данный вызов HTN их не использует.

use astrocore_data::DataNode;
use bevy_ecs::{entity::Entity, world::World};

use crate::entity_effects::{tag, text};

use super::{Blackboard, Candidates, Value, evaluate};

fn write_outcome(board: &mut Blackboard, key: String, outcome: Option<Option<Entity>>) {
    // EntityUid.Invalid в C# остаётся значением существующего ключа.
    if let Some(target) = outcome {
        board.values.insert(key, Value::Entity(target.unwrap_or(Entity::PLACEHOLDER)));
    }
}

pub(in crate::htn::runtime) fn refresh(
    world: &World, candidates: &Candidates, actor: Entity, board: &mut Blackboard, nodes: &[DataNode],
) {
    for node in nodes {
        if tag(node) != "UtilityService" || text(node, "id").is_none() { continue; }
        let Some((proto, key)) = text(node, "proto").zip(text(node, "key")) else { continue };
        let outcome = evaluate(world, candidates, actor, board, &proto);
        write_outcome(board, key, outcome);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn supported_query_with_no_target_overwrites_key_and_unsupported_query_does_not() {
        let mut board = Blackboard::default();
        let mut world = World::new();
        let target = world.spawn_empty().id();
        write_outcome(&mut board, "Target".to_owned(), Some(Some(target)));
        write_outcome(&mut board, "Target".to_owned(), None);
        assert_eq!(board.values.get("Target"), Some(&Value::Entity(target)));
        write_outcome(&mut board, "Target".to_owned(), Some(None));
        assert_eq!(board.values.get("Target"), Some(&Value::Entity(Entity::PLACEHOLDER)));
    }
}
