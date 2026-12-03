//! Опыт от отмычки: Content.Shared/_CE/Thief/CEThiefLockpickEvent.cs,
//! Content.Shared/_CE/Roles/CEThiefRoleComponent.cs и Content.Server/_CE/Thief/CEThiefPointSystem.cs,
//! KingdomDream @ bb84097c31a1bab3c6d1712fb9aab865ca1e56c4.
//! Нет пока: начислений за кражу и назначения роли при старте раунда.

mod objectives;
mod rule;

use astrocore_ecs::RegistryWorldExt;
use astrocore_net::NetRegistryWorldExt;
use bevy_ecs::{component::Component, entity::Entity, world::World};
use serde::{Deserialize, Serialize};

use crate::{
    Side,
    fixed_point::FixedPoint2,
    mind::{self, Mind},
    roles,
};

use super::skill_points::{CeSkillStorage, experience};

#[derive(Component, Clone, Debug, Deserialize, Serialize)]
#[serde(default, rename_all = "camelCase")]
struct CeThiefRole {
    max_skill_points_from_stealing: f32,
    skill_point_type: String,
    max_score: f32,
    previous_best_score: f32,
}

impl Default for CeThiefRole {
    fn default() -> Self {
        Self {
            max_skill_points_from_stealing: 5.0,
            skill_point_type: "Thief".into(),
            max_score: 0.0,
            previous_best_score: 0.0,
        }
    }
}

#[derive(Clone, Copy)]
pub(super) enum PickResult {
    OpenedProfile,
    CorrectPin,
    FailedPin,
}

pub(super) struct ThiefLockpick {
    pub user: Entity,
    pub result: PickResult,
}

pub(crate) fn install(world: &mut World, side: Side) {
    world.register_data_component_as::<CeThiefRole>("CEThiefRole");
    world.register_net_serde::<CeThiefRole>();
    rule::install(world, side.is_server());
    if side.is_server() {
        objectives::install(world);
    }
}

pub(super) fn award_lockpick(world: &mut World, _: Entity, event: &mut ThiefLockpick) {
    let Some(mind) = mind::mind_of(world, event.user) else {
        return;
    };
    if roles::mind_has_role::<CeThiefRole>(world, mind).is_none() {
        return;
    }
    let Some(thief) = world.get::<Mind>(mind).and_then(|mind| mind.owned_entity) else {
        return;
    };
    if !world.get::<CeSkillStorage>(thief).is_some_and(|profile| {
        profile.learned_skills.iter().any(|skill| skill == "Pickpocketing")
    }) {
        return;
    }
    let xp = match event.result {
        PickResult::OpenedProfile => 25,
        PickResult::CorrectPin => 10,
        PickResult::FailedPin => 3,
    };
    experience::try_add(world, thief, "Thief", FixedPoint2::new(xp));
}
