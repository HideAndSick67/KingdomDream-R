//! Режим Away из Content.Server/NPC/Systems/NPCJukeSystem.cs,
//! KingdomDream @ bb84097c31a1bab3c6d1712fb9aab865ca1e56c4. Направление, границы
//! атаки и время восстановления исходные; Astrocore подаёт одно направление вместо
//! смешивания направлений с Danger. Нет поддержки дальнобойного NPC.

use astrocore_ecs::GameRng;
use astrocore_map::{Transform, TransformWorldExt};
use astrocore_math::Vec2;
use astrocore_physics::Physics;
use bevy_ecs::{entity::Entity, world::World};

use crate::combat::{MeleeWeapon, attack_rate};

use super::tiles;

const CHASE_AT: f64 = 0.45;
const FLEEING_CHASE_AT: f64 = 0.90;
const IDEAL_RANGE_FACTOR: f32 = 4.0;
const STEERING_RADIUS: f32 = 0.35;

#[derive(Debug, Clone, Copy)]
pub(super) struct Sample {
    toward: Vec2,
    target_velocity: Vec2,
    range: f32,
    remaining: f64,
    period: f64,
}

pub(super) fn sample(world: &mut World, actor: Entity, target: Entity, weapon: Entity, now: f64) -> Option<Sample> {
    let from = world.map_coordinates(actor)?;
    let to = world.map_coordinates(target)?;
    if from.map != to.map || from.z != to.z { return None; }
    let (range, remaining) = world.get::<MeleeWeapon>(weapon).map(|weapon| (weapon.range, weapon.next_attack - now))?;
    if remaining <= 0.0 || !remaining.is_finite() || !range.is_finite() || range <= 0.0 { return None; }
    let rate = attack_rate(world, weapon, actor);
    if !rate.is_finite() || rate <= 0.0 { return None; }
    let mut toward = to.position - from.position;
    if !toward.is_finite() { return None; }
    if toward == Vec2::ZERO {
        let phase = world.get_resource_mut::<GameRng>()
            .map_or(0.0, |mut rng| rng.range_f32(0.0, std::f32::consts::TAU));
        toward = Vec2::new(phase.cos(), phase.sin());
    }
    let velocity = world.get::<Physics>(target).map_or(Vec2::ZERO, |physics| physics.linear_velocity);
    let root = world.get::<Transform>(target).and_then(|transform| transform.grid().or(transform.map()));
    let target_velocity = root.and_then(|root| world.world_transform(root))
        .map_or(velocity, |pose| pose.rotation.rotate(velocity));
    Some(Sample { toward, target_velocity, range, remaining, period: 1.0 / f64::from(rate) })
}

fn direction(sample: Sample) -> Option<Vec2> {
    if sample.remaining < sample.period * CHASE_AT
        || (sample.remaining < sample.period * FLEEING_CHASE_AT
            && sample.target_velocity.dot(sample.toward) > 0.0)
    {
        return None;
    }
    let distance = sample.toward.length();
    let ideal = sample.range * IDEAL_RANGE_FACTOR;
    if distance == 0.0 || distance > ideal { return None; }
    let weight = if distance <= STEERING_RADIUS { 1.0 } else { (ideal - distance) / ideal };
    Some(-sample.toward.normalize() * weight)
}

pub(super) fn offset(world: &World, grid: Entity, level: i16, local: Vec2, sample: Sample) -> Option<Vec2> {
    let world_delta = direction(sample)?;
    let rotation = world.world_transform(grid)?.rotation;
    let delta = (-rotation).rotate(world_delta);
    tiles::has_floor_ahead(world, grid, level, local, delta).then_some(delta)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn retreats_early_but_chases_fleeing_targets_later() {
        let mut data = Sample { toward: Vec2::X, target_velocity: Vec2::X, range: 1.0, remaining: 0.95, period: 1.0 };
        assert_eq!(direction(data), Some(Vec2::new(-0.75, 0.0)));
        data.remaining = 0.8;
        assert_eq!(direction(data), None);
        data.target_velocity = Vec2::ZERO;
        assert_eq!(direction(data), Some(Vec2::new(-0.75, 0.0)));
        data.remaining = 0.44;
        assert_eq!(direction(data), None);
    }

    #[test]
    fn does_not_retreat_beyond_four_weapon_ranges() {
        let data = Sample { toward: Vec2::X * 4.1, target_velocity: Vec2::ZERO, range: 1.0, remaining: 1.0, period: 1.0 };
        assert_eq!(direction(data), None);
    }
}
