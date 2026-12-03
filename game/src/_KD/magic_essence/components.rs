//! CP14MagicEssenceContainerComponent.cs и CP14MagicEssenceScannerComponent.cs,
//! KingdomDream @ bb84097c31a1bab3c6d1712fb9aab865ca1e56c4.

use std::collections::BTreeMap;

use bevy_ecs::component::Component;
use serde::{Deserialize, Serialize};

/// Количество частиц каждого вида в одном экземпляре или единице стопки.
#[derive(Component, Clone, Debug, Default, Deserialize, Serialize)]
#[serde(default)]
pub(super) struct EssenceContainer {
    pub(super) essences: BTreeMap<String, i32>,
}

/// Исходный сканер раскрывает содержимое предмета, когда надет на глаза.
#[derive(Component, Clone, Debug, Default, Deserialize, Serialize)]
pub(super) struct EssenceScanner {}
