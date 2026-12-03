//! Оптическая прозрачность тайлов по KDZLevelOpeningCache.IsOpeningTile и
//! CESharedZLevelsSystem.View.cs, KingdomDream @ bb84097c31a1bab3c6d1712fb9aab865ca1e56c4.
//! Нет пока: окклюдеров пола, взгляда вверх, видимости глубже одной палубы сверху,
//! а также отдельного расчёта света и слышимости.

use std::collections::BTreeSet;

use astrocore_map::{LevelApertures, TileDefinitions};
use astrocore_prototypes::Prototypes;
use bevy_ecs::world::World;

pub(super) fn apertures(world: &World, levels: BTreeSet<i16>) -> LevelApertures {
    let transparent_tiles = world
        .get_resource::<TileDefinitions>()
        .zip(world.get_resource::<Prototypes>())
        .map_or_else(BTreeSet::new, |(definitions, prototypes)| {
            definitions
                .iter()
                .filter(|tile| {
                    prototypes
                        .resolved_node("tile", &tile.id)
                        .and_then(|node| node.get("transparent"))
                        .and_then(|value| value.as_str())
                        .is_some_and(|value| value.eq_ignore_ascii_case("true"))
                })
                .map(|tile| tile.type_id)
                .collect()
        });
    LevelApertures { levels, transparent_tiles }
}
