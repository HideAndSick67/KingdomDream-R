//! Хранилище очков навыков и TryAddSkillPoints из Content.Shared/_CE/Skill,
//! KingdomDream @ fc9a79882a4050fec931a8d8aa64a19ed3889eda.
//! Нет пока: деревьев навыков, обучения, списания, интерфейса и других источников опыта.

pub(super) mod experience;

use std::collections::{BTreeMap, BTreeSet};

use astrocore_ecs::RegistryWorldExt;
use astrocore_net::NetRegistryWorldExt;
use astrocore_prototypes::Prototypes;
use bevy_ecs::{component::Component, entity::Entity, world::World};
use serde::{Deserialize, Serialize};

use crate::{
    examine::loc,
    fixed_point::FixedPoint2,
    popups::{PopupType, PopupWorldExt},
};

#[derive(Clone, Copy, Debug, Default, Deserialize, Serialize)]
#[serde(default)]
pub(crate) struct SkillPointTotals {
    pub sum: FixedPoint2,
    pub max: FixedPoint2,
}

#[derive(Component, Clone, Debug, Default, Deserialize, Serialize)]
#[serde(default, rename_all = "camelCase")]
pub(crate) struct CeSkillStorage {
    pub available_skill_trees: BTreeSet<String>,
    pub free_learned_skills: Vec<String>,
    pub learned_skills: Vec<String>,
    pub skill_points: BTreeMap<String, SkillPointTotals>,
    pub experience_points: BTreeMap<String, FixedPoint2>,
}

pub(crate) fn install(world: &mut World) {
    world.register_data_component_as::<CeSkillStorage>("CESkillStorage");
    world.register_net_serde::<CeSkillStorage>();
}

pub(crate) fn try_add(world: &mut World, user: Entity, kind: &str, points: FixedPoint2) -> bool {
    let Some(prototype) = world.get_resource::<Prototypes>()
        .and_then(|prototypes| prototypes.resolved_node("skillPoint", kind))
    else {
        return false;
    };
    let popup = prototype.get("getPointPopup").and_then(|node| node.as_str()).map(str::to_owned);
    let Some(mut skills) = world.get_mut::<CeSkillStorage>(user) else {
        return false;
    };
    skills.skill_points.entry(kind.to_owned()).or_default().max += points;
    if points > FixedPoint2::ZERO
        && let Some(popup) = popup
    {
        let message = loc(world, &popup, &[("count", points.to_string().into())]);
        world.popup_entity_for(&message, user, user, PopupType::Small);
    }
    true
}
