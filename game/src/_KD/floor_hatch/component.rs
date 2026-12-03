//! Данные KDFloorDoorComponent.cs и KDStoredTile.cs из KingdomDream
//! @ bb84097c31a1bab3c6d1712fb9aab865ca1e56c4. Исходный тайл сохраняется по ID
//! прототипа, а не по числовому ID, который меняется между запусками.
//! Нет пока: собственного сетевого состояния люка (дверь и тайлы уже сетевые).

use std::collections::BTreeMap;

use astrocore_map::{EntityCoordinates, Tile, TileDefinitions};
use bevy_ecs::component::Component;
use serde::{Deserialize, Deserializer, Serialize, de};

use super::policy::HatchPolicy;

#[derive(Clone, Debug, Default, Deserialize, Serialize)]
#[serde(default, rename_all = "camelCase")]
pub(super) struct StoredTile {
    pub(super) prototype: String,
    pub(super) flags: u8,
    pub(super) variant: u8,
    pub(super) rotation_mirroring: u8,
}

impl StoredTile {
    pub(super) fn from_tile(tile: Tile, definitions: &TileDefinitions) -> Option<Self> {
        Some(Self {
            prototype: definitions.get(tile.type_id)?.id.clone(),
            flags: tile.flags,
            variant: tile.variant,
            rotation_mirroring: tile.rotation,
        })
    }

    pub(super) fn resolve(&self, definitions: &TileDefinitions) -> Option<Tile> {
        Some(Tile {
            type_id: definitions.by_id(&self.prototype)?.type_id,
            flags: self.flags,
            variant: self.variant,
            rotation: self.rotation_mirroring,
        })
    }
}

#[derive(Component, Debug, Clone, Deserialize, Serialize)]
#[serde(default, rename_all = "camelCase")]
pub(super) struct KdFloorDoor {
    #[serde(flatten)]
    pub(super) policy: HatchPolicy,
    #[serde(deserialize_with = "deserialize_size")]
    pub(super) tile_size: [i32; 2],
    pub(super) hidden_tile_prototype: String,
    pub(super) stored_tiles: BTreeMap<String, StoredTile>,
    #[serde(skip)]
    pub(super) last_grid_position: Option<EntityCoordinates>,
}

impl Default for KdFloorDoor {
    fn default() -> Self {
        Self {
            policy: HatchPolicy::default(),
            tile_size: [3, 3],
            hidden_tile_prototype: "KDTransparent".into(),
            stored_tiles: BTreeMap::new(),
            last_grid_position: None,
        }
    }
}

fn deserialize_size<'de, D: Deserializer<'de>>(deserializer: D) -> Result<[i32; 2], D::Error> {
    #[derive(Deserialize)]
    #[serde(untagged)]
    enum Size {
        Text(String),
        Pair([i32; 2]),
    }
    match Size::deserialize(deserializer)? {
        Size::Pair(pair) => Ok(pair),
        Size::Text(text) => {
            let (x, y) = text
                .split_once(',')
                .ok_or_else(|| de::Error::custom("ожидался размер тайлов x,y"))?;
            Ok([
                x.trim().parse().map_err(de::Error::custom)?,
                y.trim().parse().map_err(de::Error::custom)?,
            ])
        }
    }
}

#[cfg(test)]
#[path = "component_tests.rs"]
mod tests;
