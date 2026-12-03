//! Одноразовое чтение тома по KDEnchantmentSystem.OnUseInHand и
//! KDEnchantSkillPointsEffect, KingdomDream @ fc9a79882a4050fec931a8d8aa64a19ed3889eda.
//! Нет пока: общих чар и стола зачарования. Предмет после применения не исчезает.

use astrocore_ecs::{EventWorldExt, RegistryWorldExt};
use bevy_ecs::{component::Component, entity::Entity, world::World};
use serde::{Deserialize, Serialize};

use crate::{
    Side, ce::skill_points,
    examine::loc,
    fixed_point::FixedPoint2,
    interaction::UseInHand,
    popups::{PopupType, PopupWorldExt},
};

#[derive(Component, Clone, Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
struct KdSkillTome {
    point_type: String,
    value: FixedPoint2,
    #[serde(default)]
    fired_once: bool,
}

pub(super) fn install(world: &mut World, side: Side) {
    world.register_data_component_as::<KdSkillTome>("KDSkillTome");
    if side.is_server() {
        world.subscribe::<KdSkillTome, UseInHand>(on_use);
    }
}

fn on_use(world: &mut World, tome: Entity, event: &mut UseInHand) {
    let Some(effect) = world.get::<KdSkillTome>(tome).filter(|tome| !tome.fired_once).cloned()
    else {
        return;
    };
    // Отмечаем до вызова эффектов: синхронное событие не должно активировать том повторно.
    if let Some(mut state) = world.get_mut::<KdSkillTome>(tome) {
        state.fired_once = true;
    }
    skill_points::try_add(world, event.user, &effect.point_type, effect.value);
    let message = loc(world, "kd-enchant-activated-once", &[]);
    world.popup_entity(&message, event.user, PopupType::Small);
}
