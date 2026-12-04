//! Базовый CEZFlyer: цель по высоте, невесомость, включение и отмена полёта.
//! Референс: Content.Shared/_CE/ZLevels/Flight/{CESharedZFlightSystem,Components/CEZFlyerComponent}.cs,
//! KingdomDream @ bb84097c31a1bab3c6d1712fb9aab865ca1e56c4.
//! Нет пока: панель управления, запуск с задержкой, визуальный след и предсказание.

use astrocore_ecs::{EventWorldExt, RegistryWorldExt};
use astrocore_map::TransformWorldExt;
use astrocore_net::{AppearanceWorldExt, NetRegistryWorldExt};
use bevy_ecs::{component::Component, entity::Entity, world::World};
use serde::{Deserialize, Serialize};

use super::{components::CeZPhysics, flight_trail};
use crate::{
    Side,
    ambient_sound::set_ambience,
    damage::DamageChanged,
    gravity::refresh_weightless,
    mobs::MobStateChanged,
    stun::{KnockedDownEvent, StunnedEvent},
};

#[derive(Component, Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub(super) struct CeZFlyer {
    active: bool,
    target_map_height: i32,
    flight_speed: f32,
    flight_vfx: Option<String>,
}

impl Default for CeZFlyer {
    fn default() -> Self {
        Self {
            active: false,
            target_map_height: 0,
            flight_speed: 1.5,
            flight_vfx: None,
        }
    }
}

#[derive(Debug, Default)]
pub struct StartFlightAttempt {
    pub cancelled: bool,
}

#[derive(Debug)]
pub struct FlightStarted;

#[derive(Debug)]
pub struct FlightStopped;

pub(super) fn has_flyer(world: &World, entity: Entity) -> bool {
    world.get::<CeZFlyer>(entity).is_some()
}

pub(super) fn active_trace(world: &World, entity: Entity) -> Option<&str> {
    world.get::<CeZFlyer>(entity).filter(|flyer| flyer.active)?.flight_vfx.as_deref()
}

pub fn is_active(world: &World, entity: Entity) -> bool {
    world.get::<CeZFlyer>(entity).is_some_and(|flight| flight.active)
}

pub fn set_target_height(world: &mut World, entity: Entity, level: i16) {
    if let Some(mut flight) = world.get_mut::<CeZFlyer>(entity)
        && flight.target_map_height != i32::from(level)
    {
        flight.target_map_height = i32::from(level);
    }
}

pub fn try_activate(world: &mut World, entity: Entity) -> bool {
    if world.get::<CeZPhysics>(entity).is_none()
        || !world.get::<CeZFlyer>(entity).is_some_and(|flight| !flight.active)
    {
        return false;
    }
    let mut attempt = StartFlightAttempt::default();
    world.raise(entity, &mut attempt);
    if attempt.cancelled || world.get::<CeZPhysics>(entity).is_none() {
        return false;
    }
    let actual_level = world.map_coordinates(entity).map(|position| position.z);
    let Some(mut flight) = world.get_mut::<CeZFlyer>(entity) else {
        return false;
    };
    if flight.active {
        return false;
    }
    flight.active = true;
    if let Some(level) = actual_level {
        set_target_height(world, entity, level);
    }
    refresh_weightless(world, entity);
    set_visuals(world, entity, true);
    if let Some(physics) = world.get::<CeZPhysics>(entity) {
        flight_trail::sample(world, entity, physics.local_position);
    }
    world.raise(entity, &mut FlightStarted);
    true
}

pub fn deactivate(world: &mut World, entity: Entity) {
    if world.get::<CeZPhysics>(entity).is_none() {
        return;
    }
    let Some(mut flight) = world.get_mut::<CeZFlyer>(entity) else {
        return;
    };
    if !flight.active {
        return;
    }
    flight.active = false;
    refresh_weightless(world, entity);
    set_visuals(world, entity, false);
    world.raise(entity, &mut FlightStopped);
}

pub(super) fn set_visuals(world: &mut World, entity: Entity, active: bool) {
    world.set_appearance(entity, "enum.CEFlightVisuals.Active", active);
    set_ambience(world, entity, active);
}

pub(super) fn velocity_delta(
    world: &World,
    entity: Entity,
    level: i16,
    position: f32,
    velocity: f32,
) -> Option<f32> {
    let flight = world.get::<CeZFlyer>(entity).filter(|flight| flight.active)?;
    let speed = if flight.flight_speed.is_finite() {
        flight.flight_speed.max(0.0)
    } else {
        0.0
    };
    let target = flight.target_map_height as f32;
    let current = f32::from(level) + position;
    let desired = ((target + 0.2 - current) * speed).clamp(-speed, speed);
    let next = current + desired;
    Some(next.clamp(target + 0.1, target + 0.9) - current - velocity)
}

pub(crate) fn install(world: &mut World, side: Side) {
    world.register_data_component_as::<CeZFlyer>("CEZFlyer");
    world.register_net_serde::<CeZFlyer>();
    if !side.is_server() {
        return;
    }
    world.subscribe::<CeZFlyer, StunnedEvent>(|world, entity, _| deactivate(world, entity));
    world.subscribe::<CeZFlyer, KnockedDownEvent>(|world, entity, _| deactivate(world, entity));
    world.subscribe::<CeZFlyer, MobStateChanged>(|world, entity, _| deactivate(world, entity));
    world.subscribe::<CeZFlyer, DamageChanged>(|world, entity, event| {
        if event.damage_increased && event.interrupts_do_afters {
            deactivate(world, entity);
        }
    });
}
