//! Стартовый профиль вора из Content.Server/_CE/GameTicking/CEThiefRuleSystem.cs и
//! Components/CEThiefRuleComponent.cs, KingdomDream @ bb84097c31a1bab3c6d1712fb9aab865ca1e56c4.
//! Нет пока: назначения по исходному IntraPlayerSpawn, убежищ и дневных наград за добычу.

use astrocore_ecs::{EventWorldExt, RegistryWorldExt};
use bevy_ecs::{component::Component, entity::Entity, world::World};
use serde::{Deserialize, Serialize};

use crate::{
    antag_selection::AfterAntagEntitySelected,
    ce::skill_points::{self, CeSkillStorage},
    fixed_point::FixedPoint2,
};

#[derive(Component, Debug, Clone, Deserialize, Serialize)]
#[serde(default, rename_all = "camelCase")]
struct ThiefRule {
    thief_skill_tree: String,
    skill_point_type: String,
}

impl Default for ThiefRule {
    fn default() -> Self {
        Self { thief_skill_tree: "Thief".into(), skill_point_type: "Thief".into() }
    }
}

pub(super) fn install(world: &mut World, server: bool) {
    world.register_data_component_as::<ThiefRule>("CEThiefRule");
    if server {
        world.subscribe::<ThiefRule, AfterAntagEntitySelected>(selected);
    }
}

fn selected(world: &mut World, rule: Entity, event: &mut AfterAntagEntitySelected) {
    let Some(rule) = world.get::<ThiefRule>(rule).cloned() else {
        return;
    };
    let Some(mut profile) = world.get_mut::<CeSkillStorage>(event.entity) else {
        return;
    };
    profile.available_skill_trees.insert(rule.thief_skill_tree);
    skill_points::try_add(world, event.entity, &rule.skill_point_type, FixedPoint2::new(1));
}
