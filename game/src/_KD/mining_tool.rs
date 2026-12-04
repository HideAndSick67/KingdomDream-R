//! Ограничение урона по руде и камню инструментом из активной руки.
//! Источник: `Content.Shared/_KD/Mining/KDMiningToolRequired{Component,System}.cs`
//! KingdomDream @ bb84097c31a1bab3c6d1712fb9aab865ca1e56c4.
//! Нет пока: клиентского предсказания подсказки; правило исполняется сервером.

use astrocore_ecs::{EventWorldExt, RegistryWorldExt};
use bevy_ecs::{component::Component, entity::Entity, world::World};
use serde::{Deserialize, Serialize};

use crate::{
    Side,
    damage::BeforeDamageChanged,
    examine::loc,
    hands::{Hands, HandsWorldExt},
    popups::{PopupType, PopupWorldExt},
    whitelist::EntityWhitelist,
};

#[derive(Component, Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct MiningToolRequired {
    #[serde(default = "default_tools")]
    tool_whitelist: EntityWhitelist,
}

fn default_tools() -> EntityWhitelist {
    EntityWhitelist {
        tags: Some(vec!["Pickaxe".to_owned()]),
        ..EntityWhitelist::default()
    }
}

fn before_damage(world: &mut World, rock: Entity, event: &mut BeforeDamageChanged) {
    if event.cancelled || !event.damage.any_positive() {
        return;
    }
    let Some(origin) = event.origin.filter(|origin| world.get::<Hands>(*origin).is_some()) else {
        return;
    };
    let Some(rule) = world.get::<MiningToolRequired>(rock) else {
        return;
    };
    if world.active_item(origin).is_some_and(|item| rule.tool_whitelist.is_valid(world, item)) {
        return;
    }

    event.cancelled = true;
    let message = loc(world, "kd-mining-tool-required", &[]);
    world.popup_entity_for(&message, origin, origin, PopupType::Small);
}

pub(super) fn install(world: &mut World, side: Side) {
    world.register_data_component_as::<MiningToolRequired>("KDMiningToolRequired");
    if side.is_server() {
        world.subscribe::<MiningToolRequired, BeforeDamageChanged>(before_damage);
    }
}
