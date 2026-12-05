//! Content.Shared/_KD/Wounds/{KDWoundsComponent,KDZoneWounds,KDWoundType,KDWoundsCVars,
//! KDWoundEvents,SharedKDWoundsSystem}.cs, KingdomDream @ bb84097c31a1bab3c6d1712fb9aab865ca1e56c4.
//! Модель игрового ранения по уже определённой зоне: расчёт, флаги и события.
//! Сервер применяет выбор зоны и броню после общих сопротивлений.
//! Нет пока: распределения взрыва по реальным частям тела, эффектов крови при попадании, отделения частей тела и интерфейса.

mod armor;
mod blast;
mod bleeding;
mod impact;
mod healing;
mod state;
mod targeting;
mod health_damage;

use astrocore_console::{CVarDef, CVarFlags, ConfigWorldExt};
use astrocore_ecs::{EventWorldExt, RegistryWorldExt};
use astrocore_math::Vec2;
use bevy_ecs::{entity::Entity, world::World};

use crate::damage::DamageSpecifier;

pub(crate) use blast::apply_blast_health;
pub(crate) use health_damage::modify_health_damage;
pub use bleeding::{WoundsSutured, has_bleeding_wounds, try_suture_bleeding};
pub use healing::{WoundsHealed, heal_from_item, heal_wounds_over_time, healable_wound_types, has_healable_wounds};
pub use armor::{ArmorByKind, ArmorByZone, equipped_zone_protection};
pub use impact::{Impact, RemovalAssessment, ZoneProtection, record};
pub use targeting::{HitOutcome, HitRoll, Targeting, choose_hit, choose_target_for_damage, manual_zone};
pub use state::{BodyZone, Integrity, WoundKind, WoundTypes, Wounds, ZoneWounds};

const SEVERITY_PER_DAMAGE: CVarDef<f32> = CVarDef::new(
    "kd.wounds.severity_per_damage",
    0.02 / 1.5,
    CVarFlags::SERVER.union(CVarFlags::REPLICATED),
    "Прирост тяжести игровой раны на единицу урона.",
);

pub(crate) fn install(world: &mut World, side: crate::Side) {
    world.register_data_component_as::<Wounds>("KDWounds");
    world.register_cvar(&SEVERITY_PER_DAMAGE);
    targeting::install(world);
    if side.is_server() {
        health_damage::install_server(world);
    }
}

/// Удар уже привязан внешней системой к конкретной зоне. Не меняет запас здоровья:
/// вызывающая система отдельно применяет урон и решает, удалось ли отделить часть тела.
pub fn apply_zoned_impact(
    world: &mut World, target: Entity, zone: BodyZone, damage: &DamageSpecifier,
    armor: ZoneProtection, direction: Option<Vec2>, blast: bool,
) -> Option<Impact> {
    let scale = world.cvar(&SEVERITY_PER_DAMAGE);
    let event = {
        let mut wounds = world.get_mut::<Wounds>(target)?;
        record(&mut wounds, zone, damage, armor, scale, direction, blast)?
    };
    let mut delivered = event;
    world.raise(target, &mut delivered);
    if event.types.has(WoundKind::Slash) || event.types.has(WoundKind::Puncture) {
        bleeding::refresh(world, target);
    }
    Some(event)
}
