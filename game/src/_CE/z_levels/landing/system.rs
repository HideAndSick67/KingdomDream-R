//! Урон и сбивание с ног из CEZLevelDamageSystem.cs и CCvars.CEZLevels.cs,
//! KingdomDream @ bb84097c31a1bab3c6d1712fb9aab865ca1e56c4.
//! Нет пока: клиентского эффекта красной вспышки и пыли.

use std::time::Duration;

use astrocore_console::{CVarDef, CVarFlags, ConfigWorldExt};
use astrocore_ecs::EventWorldExt;
use astrocore_physics::Physics;
use bevy_ecs::{entity::Entity, world::World};

use crate::{
    Side,
    damage::{DamageSpecifier, DamageableWorldExt},
    fixed_point::FixedPoint2,
    stun::try_knockdown,
};

use super::{
    super::movement::LevelHit,
    modifiers::{self, FallingDamage, FallingOnTargets, FellOn, TargetsUnderFaller},
    nearby,
};

const FLAGS: CVarFlags = CVarFlags::SERVER.union(CVarFlags::REPLICATED);
const DAMAGE: CVarDef<f32> =
    CVarDef::new("zlevels.ce_base_falling_damage", 1.5, FLAGS, "Урон при падении.");
const OTHER_DAMAGE: CVarDef<f32> =
    CVarDef::new("zlevels.ce_base_falling_other_damage", 0.1, FLAGS, "Урон цели под падающим.");
const STUN: CVarDef<f32> =
    CVarDef::new("zlevels.ce_base_falling_stun_time", 0.1, FLAGS, "Сбивание с ног при падении.");
const OTHER_STUN: CVarDef<f32> =
    CVarDef::new("zlevels.ce_base_falling_other_stun_time", 0.01, FLAGS, "Сбивание с ног цели.");

pub(crate) fn install(world: &mut World, side: Side) {
    modifiers::install(world, side);
    for cvar in [&DAMAGE, &OTHER_DAMAGE, &STUN, &OTHER_STUN] {
        world.register_cvar(cvar);
    }
    if side.is_server() {
        world.subscribe::<Physics, LevelHit>(on_hit);
    }
}

fn apply_blunt(world: &mut World, target: Entity, amount: f32) {
    if amount.is_finite() && amount > 0.0 {
        let damage = DamageSpecifier::new([("Blunt", FixedPoint2::from_f32(amount))]);
        world.change_damage(target, &damage, false, true, None);
    }
}

fn apply_knockdown(world: &mut World, target: Entity, seconds: f32) {
    if seconds > 0.0
        && let Ok(duration) = Duration::try_from_secs_f32(seconds)
    {
        try_knockdown(world, target, Some(duration), true, true, true, false);
    }
}

fn modifiers_at(world: &mut World, entity: Entity, faller: Entity, speed: f32) -> FallingDamage {
    let mut event = FallingDamage {
        faller,
        speed,
        damage_multiplier: 1.0,
        stun_multiplier: 1.0,
    };
    world.raise(entity, &mut event);
    event
}

fn on_hit(world: &mut World, faller: Entity, event: &mut LevelHit) {
    let speed = event.impact_speed;
    let Some(physics) = world.get::<Physics>(faller) else {
        return;
    };
    let mass = physics.mass;
    let mut output = FallingOnTargets { speed, damage_multiplier: 1.0, stun_multiplier: 1.0 };
    world.raise(faller, &mut output);
    let other_damage = output.damage_multiplier * world.cvar(&OTHER_DAMAGE) * speed * mass;
    let other_stun = output.stun_multiplier * world.cvar(&OTHER_STUN) * speed * mass;
    let mut input = modifiers_at(world, faller, faller, speed);
    let mut victims = TargetsUnderFaller { speed, targets: nearby::around(world, faller) };
    world.raise(faller, &mut victims);
    for target in victims.targets {
        if target == faller {
            continue;
        }
        let surface = modifiers_at(world, target, faller, speed);
        input.damage_multiplier *= surface.damage_multiplier;
        input.stun_multiplier *= surface.stun_multiplier;
        world.raise(target, &mut FellOn { faller, speed });
        apply_knockdown(world, target, other_stun);
        apply_blunt(world, target, other_damage);
    }

    let damage = speed * speed * world.cvar(&DAMAGE) * input.damage_multiplier;
    let stun = (speed * speed * world.cvar(&STUN) * input.stun_multiplier).min(5.0);
    apply_blunt(world, faller, damage);
    apply_knockdown(world, faller, stun);
}
