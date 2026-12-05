//! Content.Server/NPC/{HTN/PrimitiveTasks/Operators/Combat/JukeOperator,Components/NPCJukeComponent,
//! Systems/NPCJukeSystem}.cs, KingdomDream @ bb84097c31a1bab3c6d1712fb9aab865ca1e56c4.
//! AdjacentTile и Away временно подменяют направление, не отменяя маршрут. Нет пока
//! контекстной смеси danger/interest и поддержки дальнего боя.

mod away;
mod tiles;

use astrocore_data::DataNode;
use astrocore_ecs::{GameRng, GameTime};
use astrocore_map::TileCoord;
use astrocore_math::Vec2;
use astrocore_net::Actor;
use bevy_ecs::{component::Component, entity::Entity, world::World};

use crate::entity_effects::text;

const DURATION: f32 = 0.5;

#[derive(Clone, Copy)]
enum Mode { AdjacentTile, Away }

#[derive(Clone, Copy)]
pub(in crate::htn) struct Config { mode: Mode, task_end: bool, plan_end: bool }

#[derive(Clone, Copy, Component)]
struct Juke {
    mode: Mode,
    melee: Option<away::Sample>,
    elapsed: f32,
    delay: f32,
    target: Option<TileCoord>,
}

pub(in crate::htn) fn config(node: &DataNode) -> Option<Config> {
    let mode = match text(node, "jukeType").as_deref() {
        None | Some("AdjacentTile") => Mode::AdjacentTile,
        Some("Away") => Mode::Away,
        _ => return None,
    };
    let modes = text(node, "shutdownState").unwrap_or_else(|| "PlanFinished".to_owned());
    let mut result = Config { mode, task_end: false, plan_end: false };
    for mode in modes.split(',').map(str::trim) {
        match mode {
            "TaskFinished" => result.task_end = true,
            "PlanFinished" => result.plan_end = true,
            _ => return None,
        }
    }
    Some(result)
}

pub(in crate::htn) fn start(world: &mut World, actor: Entity, node: &DataNode) -> bool {
    let Some(config) = config(node) else { return false };
    if world.get::<Actor>(actor).is_some() { return false; }
    if let Some(mut juke) = world.get_mut::<Juke>(actor) {
        juke.mode = config.mode;
        juke.melee = None;
        return true;
    }
    let elapsed = world.resource::<GameTime>().cur_time().as_secs_f32();
    let Ok(mut entity) = world.get_entity_mut(actor) else { return false };
    // В Robust NextJuke изначально равен нулю, а не текущему времени.
    entity.insert(Juke { mode: config.mode, melee: None, elapsed, delay: 0.0, target: None });
    true
}

pub(in crate::htn) fn shutdown(world: &mut World, actor: Entity, node: &DataNode, at_plan_end: bool) {
    if config(node).is_some_and(|config| if at_plan_end { config.plan_end } else { config.task_end }) {
        clear(world, actor);
    }
}

pub(super) fn clear(world: &mut World, actor: Entity) {
    if let Ok(mut entity) = world.get_entity_mut(actor) {
        entity.remove::<Juke>();
    }
}

pub(super) fn is_active(world: &World, actor: Entity) -> bool { world.get::<Juke>(actor).is_some() }

pub(in crate::htn) fn forget_melee(world: &mut World, actor: Entity) {
    if let Some(mut juke) = world.get_mut::<Juke>(actor) {
        juke.melee = None;
    }
}

pub(in crate::htn) fn sample_melee(world: &mut World, actor: Entity, target: Entity, weapon: Entity, now: f64) {
    if !world.get::<Juke>(actor).is_some_and(|juke| matches!(juke.mode, Mode::Away)) {
        return;
    }
    let sample = away::sample(world, actor, target, weapon, now);
    if let Some(mut juke) = world.get_mut::<Juke>(actor) {
        juke.melee = sample;
    }
}

fn pause(juke: &mut Juke) {
    juke.elapsed = 0.0;
    juke.delay = DURATION;
    juke.target = None;
}

fn direction(local: Vec2, target: TileCoord) -> Vec2 {
    // В NPCJukeSystem именно -Dot: из выбранного соседства вычисляется направление ОТ тайла.
    local - target.center()
}

pub(super) fn offset(
    world: &mut World, actor: Entity, grid: Entity, level: i16, local: Vec2, dt: f32,
) -> Option<Vec2> {
    let mut juke = *world.get::<Juke>(actor)?;
    if matches!(juke.mode, Mode::Away) {
        let slice = juke.melee.take();
        *world.get_mut::<Juke>(actor)? = juke;
        return away::offset(world, grid, level, local, slice?);
    }
    let tile = TileCoord::containing(local, level);
    let delta = if juke.delay > dt {
        juke.delay -= dt;
        None
    } else {
        juke.elapsed += (dt - juke.delay).max(0.0);
        juke.delay = 0.0;
        if juke.elapsed > DURATION || juke.target == Some(tile) {
            pause(&mut juke);
            None
        } else {
            if juke.target.is_none() {
                let start = world.get_resource_mut::<GameRng>().map_or(0, |mut rng| rng.below(8) as usize);
                juke.target = tiles::pick(world, actor, grid, tile, start);
            }
            let result = juke.target.and_then(|target| {
                let delta = direction(local, target);
                tiles::has_floor_ahead(world, grid, level, local, delta).then_some(delta)
            });
            if result.is_none() { pause(&mut juke); }
            result
        }
    };
    *world.get_mut::<Juke>(actor)? = juke;
    delta
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn original_negative_interest_points_away_from_sampled_tile() {
        assert_eq!(direction(Vec2::new(2.5, 2.5), TileCoord::new(3, 2, -1)), -Vec2::X);
    }
}
