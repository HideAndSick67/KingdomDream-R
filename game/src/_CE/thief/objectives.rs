//! Награды за выполненные цели из Content.Server/_CE/Thief/CEThiefPointSystem.cs,
//! KingdomDream @ bb84097c31a1bab3c6d1712fb9aab865ca1e56c4.
//! Нет пока: выдачи целей CEMindRoleThief при создании раунда и опыта за снятие чужих предметов.

use std::{collections::BTreeMap, time::Duration};

use astrocore_ecs::{EventWorldExt, GameTime, GameWorldExt, Update};
use bevy_ecs::{entity::Entity, resource::Resource, world::World};

use crate::{
    fixed_point::FixedPoint2, game_ticker::RoundRestartCleanup, mind::Mind, roles,
};

use super::CeThiefRole;
use crate::ce::skill_points;

const INTERVAL: Duration = Duration::from_secs(5);

#[derive(Default, Resource)]
struct GoalProgress {
    next_scan: Duration,
    last_completed: BTreeMap<Entity, usize>,
}

pub(super) fn install(world: &mut World) {
    world.init_resource::<GoalProgress>();
    world.add_game_systems(Update, scan);
    world.subscribe_broadcast::<RoundRestartCleanup>(|world, _| {
        *world.resource_mut::<GoalProgress>() = GoalProgress::default();
    });
}

fn scan(world: &mut World) {
    let Some(now) = world.get_resource::<GameTime>().map(GameTime::cur_time) else {
        return;
    };
    {
        let mut progress = world.resource_mut::<GoalProgress>();
        if now < progress.next_scan {
            return;
        }
        progress.next_scan = now.saturating_add(INTERVAL);
    }

    let minds: Vec<_> = world
        .query::<(Entity, &Mind)>()
        .iter(world)
        .filter(|(mind, _)| roles::mind_has_role::<CeThiefRole>(world, *mind).is_some())
        .map(|(mind, data)| (mind, data.owned_entity, data.objectives.clone()))
        .collect();

    for (mind, thief, objectives) in minds {
        let completed = objectives
            .into_iter()
            .filter(|&objective| crate::objectives::is_completed(world, objective, mind))
            .count();
        let previous = world
            .resource_mut::<GoalProgress>()
            .last_completed
            .insert(mind, completed)
            .unwrap_or_default();
        let earned = completed.saturating_sub(previous);
        if earned > 0 && let Some(thief) = thief {
            let points = FixedPoint2::new(earned.min((i32::MAX / 100) as usize) as i32);
            skill_points::try_add(world, thief, "Thief", points);
        }
    }
}
