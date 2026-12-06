//! Замедление при накопленном уроне из KingdomDream @ bb84097c31a1bab3c6d1712fb9aab865ca1e56c4.
//! Content.Shared/Damage/{Systems/SlowOnDamageSystem,Components/SlowOnDamageComponent,
//! Components/ClothingSlowOnDamageModifierComponent,Components/IgnoreSlowOnDamageComponent}.cs.
//! Нет пока переноса прототипов вещей и статусов, которые меняют замедление.

use std::collections::BTreeMap;

use astrocore_ecs::{ComponentShutdown, ComponentStartup, EventWorldExt, LifeStage, RegistryWorldExt};
use astrocore_loc::LocArg;
use bevy_ecs::{component::Component, entity::Entity, world::World};
use serde::{Deserialize, Serialize};

use crate::{
    Side,
    damage::{DamageChanged, Damageable},
    examine::{Examined, loc},
    fixed_point::FixedPoint2,
    inventory::{Equipped, SlotFlags, Unequipped, worn_items},
    movement_speed::{RefreshMovementSpeedModifiers, refresh_movement_speed_modifiers},
};

#[derive(Component, Debug, Default, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
struct SlowOnDamage {
    speed_modifier_thresholds: BTreeMap<FixedPoint2, f32>,
}

#[derive(Component, Debug, Deserialize, Serialize)]
struct ClothingModifier {
    #[serde(default = "one")]
    modifier: f32,
}

#[derive(Component, Debug, Default, Deserialize, Serialize)]
struct IgnoreSlowOnDamage {
    #[serde(skip)]
    shutting_down: bool,
}

fn one() -> f32 {
    1.0
}

fn threshold_speed(total: FixedPoint2, thresholds: &BTreeMap<FixedPoint2, f32>) -> Option<f32> {
    if total <= FixedPoint2::ZERO {
        return None;
    }
    thresholds.range(..=total).next_back()
        .filter(|(threshold, _)| **threshold > FixedPoint2::ZERO)
        .map(|(_, speed)| *speed)
}

fn clothing_speed(speed: f32, modifier: f32) -> f32 {
    let difference = 1.0 - speed;
    if difference > 0.0 { speed + difference * modifier } else { speed }
}

fn on_refresh(world: &mut World, entity: Entity, event: &mut RefreshMovementSpeedModifiers) {
    let Some(damage) = world.get::<Damageable>(entity) else { return; };
    let Some(slowdown) = world.get::<SlowOnDamage>(entity) else { return; };
    let Some(mut speed) = threshold_speed(damage.total_damage, &slowdown.speed_modifier_thresholds) else { return; };
    if world.get::<IgnoreSlowOnDamage>(entity).is_some_and(|ignore| !ignore.shutting_down) {
        return;
    }
    for item in worn_items(world, entity, SlotFlags::WITHOUT_POCKET) {
        if let Some(clothing) = world.get::<ClothingModifier>(item) {
            speed = clothing_speed(speed, clothing.modifier);
        }
    }
    event.modify_speed(speed, speed);
}

pub(super) fn install(world: &mut World, side: Side) {
    // Отдельный ключ, чтобы исходные прототипы SS14 не меняли поведение.
    world.register_data_component_as::<SlowOnDamage>("KDSlowOnDamage");
    world.register_data_component_as::<ClothingModifier>("KDClothingSlowOnDamageModifier");
    world.register_data_component_as::<IgnoreSlowOnDamage>("KDIgnoreSlowOnDamage");
    if !side.is_server() {
        return;
    }
    world.subscribe::<SlowOnDamage, RefreshMovementSpeedModifiers>(on_refresh);
    world.subscribe::<SlowOnDamage, DamageChanged>(|world, entity, _| {
        refresh_movement_speed_modifiers(world, entity);
    });
    world.subscribe::<ClothingModifier, Equipped>(|world, _, event| {
        refresh_movement_speed_modifiers(world, event.wearer);
    });
    world.subscribe::<ClothingModifier, Unequipped>(|world, _, event| {
        refresh_movement_speed_modifiers(world, event.wearer);
    });
    world.subscribe::<ClothingModifier, Examined>(|world, item, event| {
        if let Some(clothing) = world.get::<ClothingModifier>(item) {
            let percentage = f64::from((1.0 - clothing.modifier) * 100.0);
            event.push_markup(loc(world, "slow-on-damage-modifier-examine", &[("mod", LocArg::Number(percentage))]), 0);
        }
    });
    world.subscribe::<IgnoreSlowOnDamage, ComponentStartup>(|world, entity, _| {
        refresh_movement_speed_modifiers(world, entity);
    });
    world.subscribe::<IgnoreSlowOnDamage, ComponentShutdown>(|world, entity, event| {
        if event.entity_stage == LifeStage::Terminating {
            return;
        }
        if let Some(mut ignore) = world.get_mut::<IgnoreSlowOnDamage>(entity) {
            // ComponentShutdown приходит непосредственно перед физическим удалением.
            ignore.shutting_down = true;
        }
        refresh_movement_speed_modifiers(world, entity);
    });
}

#[cfg(test)]
mod tests;
