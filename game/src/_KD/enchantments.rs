//! Чары регенерации маны на надетой вещи.
//! Источник: `Content.Shared/_KD/Enchantment/{KDEnchantmentEntry.cs,Effects/KDEnchantManaRegenEffect.cs,Systems/KDEnchantmentSystem.cs}`
//! @ bb84097c31a1bab3c6d1712fb9aab865ca1e56c4. Маска из Vicho0 использует OnEquip по умолчанию.
//! Нет пока: процентные и остальные эффекты, другие триггеры, синхронизация и стол чар.

use astrocore_data::DataNode;
use astrocore_ecs::{EventWorldExt, MetaData, RegistryWorldExt};
use astrocore_map::ContainerWorldExt;
use bevy_ecs::{component::Component, entity::Entity, world::World};
use serde::{Deserialize, Serialize};

use crate::{
    Side,
    examine::{Examined, loc},
    inventory::{Inventory, InventoryWorldExt},
    power::Battery,
};

#[derive(Component, Clone, Debug, Default, Serialize, Deserialize)]
struct Enchantments {
    #[serde(default)]
    enchantments: Vec<Entry>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
struct Entry {
    // Сохраняем оригинальный YAML-тег и параметры даже у ещё не перенесённых чар.
    effect: DataNode,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    trigger: Option<String>,
}

impl Entry {
    fn equipped_mana(&self) -> Option<f32> {
        if self.trigger.as_deref().unwrap_or("OnEquip") != "OnEquip"
            || self.effect.tag.as_deref() != Some("type:KDEnchantManaRegenEffect")
            || self.effect.get("isPercentage").and_then(DataNode::as_str)
                .is_some_and(|value| value.eq_ignore_ascii_case("true"))
        {
            return None;
        }
        let value: f32 = match self.effect.get("value") {
            Some(node) => node.as_str()?.parse().ok()?,
            None => 5.0,
        };
        value.is_finite().then_some(value)
    }
}

pub(super) fn equipped_mana(world: &mut World) -> Vec<(Entity, f32)> {
    let mut items = world.query::<(Entity, &Enchantments)>();
    items.iter(world).filter_map(|(item, component)| {
        if world.get::<MetaData>(item).is_some_and(MetaData::terminating) {
            return None;
        }
        let wearer = world.containing_container(item)?.owner;
        if world.get::<MetaData>(wearer).is_some_and(MetaData::terminating)
            || world.get::<Battery>(wearer).is_none()
            || !world.get::<Inventory>(wearer)?.slots.iter()
                .any(|slot| world.slot_entity(wearer, &slot.name) == Some(item))
        {
            return None;
        }
        let mana = component.enchantments.iter().filter_map(Entry::equipped_mana)
            .sum::<f32>();
        (mana.is_finite() && mana != 0.0).then_some((wearer, mana))
    }).collect()
}

fn on_examined(world: &mut World, item: Entity, event: &mut Examined) {
    let Some(component) = world.get::<Enchantments>(item) else {
        return;
    };
    let values: Vec<_> = component.enchantments.iter().filter_map(Entry::equipped_mana).collect();
    if values.is_empty() {
        return;
    }
    event.push_markup(loc(world, "kd-enchant-examine-header", &[]), 0);
    let trigger = loc(world, "kd-enchant-trigger-onequip", &[]);
    for value in values {
        let text = loc(world, "kd-enchant-mana-regen-desc", &[("value", value.to_string().into())]);
        event.push_markup(format!("[color=cyan]•[/color] {text} [color=gray]({trigger})[/color]"), 0);
    }
}

pub(super) fn install(world: &mut World, side: Side) {
    world.register_data_component_as::<Enchantments>("KDEnchantment");
    if side.is_server() {
        world.subscribe::<Enchantments, Examined>(on_examined);
    }
}

#[cfg(test)]
#[path = "enchantment_tests.rs"]
mod tests;
