//! Стрижка животных и отрастание шерсти КД.
//! Источник: `Content.Shared/_KD/Shearing/KDShearingComponent.cs` и
//! `Content.Server/_KD/Shearing/KDShearingSystem.cs` @ bb84097c31a1bab3c6d1712fb9aab865ca1e56c4.
//! Нет пока: сохранение остатка текущего таймера при экспорте карты.

use astrocore_ecs::{
    EventWorldExt, GameTime, GameWorldExt, MapInit, MetaData, Paused, RegistryWorldExt, Update,
};
use astrocore_loc::EntityNameWorldExt;
use astrocore_map::{SpawnWorldExt, TransformWorldExt};
use astrocore_net::NetRegistryWorldExt;
use bevy_ecs::{component::Component, entity::Entity, world::World};
use serde::{Deserialize, Serialize};

use crate::{
    Side,
    do_after::{DoAfterArgs, DoAfterDone, DoAfterWorldExt},
    examine::{Examined, loc},
    interaction::InteractUsing,
    mobs::{MobState, MobStateComponent},
    popups::{PopupType, PopupWorldExt},
    tools::ToolWorldExt,
};

#[derive(Component, Debug, Clone, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
struct KdShearing {
    is_sheared: bool,
    do_after_delay: f64,
    shearing_interval: f64,
    product_type: String,
    product_amount: i32,
    regrow_at: Option<f64>,
}

impl Default for KdShearing {
    fn default() -> Self {
        Self {
            is_sheared: false,
            do_after_delay: 3.0,
            shearing_interval: 300.0,
            product_type: String::new(),
            product_amount: 1,
            regrow_at: None,
        }
    }
}

// На сервере отдельно, чтобы оставшееся время не отправлялось клиенту каждый кадр.
#[derive(Component)]
struct Regrow(f64);

#[derive(Clone)]
struct Shear {
    product: String,
    amount: i32,
}

fn on_init(world: &mut World, entity: Entity) {
    let remaining = world.get::<KdShearing>(entity).and_then(|shearing| {
        shearing.is_sheared.then_some(shearing.regrow_at).flatten()
    });
    if let Some(remaining) = remaining.filter(|duration| duration.is_finite()) {
        world.entity_mut(entity).insert(Regrow(remaining));
    }
}

fn on_interact(world: &mut World, entity: Entity, event: &mut InteractUsing) {
    if event.handled || !world.has_quality(event.used, "Slicing") {
        return;
    }
    let Some(shearing) = world.get::<KdShearing>(entity) else {
        return;
    };
    if shearing.is_sheared {
        world.popup_entity_for(
            "Это существо уже пострижено.",
            entity,
            event.user,
            PopupType::Small,
        );
        return;
    }
    if !shearing.do_after_delay.is_finite() || shearing.do_after_delay < 0.0
        || shearing.product_type.is_empty() || shearing.product_amount <= 0
    {
        return;
    }
    let mut args = DoAfterArgs::new(
        event.user, shearing.do_after_delay, Some(entity), Some(event.used), Some(entity),
    );
    args.break_on_damage = true;
    args.break_on_move = true;
    args.need_hand = true;
    let action = Shear { product: shearing.product_type.clone(), amount: shearing.product_amount };
    world.try_start_do_after(args, action);
}

fn on_done(world: &mut World, entity: Entity, event: &mut DoAfterDone<Shear>) {
    if event.handled || event.cancelled
        || world.get::<MetaData>(entity).is_some_and(MetaData::terminating)
    {
        return;
    }
    let Some(at) = world.coordinates(entity) else { return; };
    let Some(mut shearing) = world.get_mut::<KdShearing>(entity) else { return; };
    // Два игрока могут закончить стрижку одновременно. Награду получает только первый.
    if shearing.is_sheared {
        return;
    }
    shearing.is_sheared = true;
    let interval = shearing.shearing_interval;
    if interval.is_finite() {
        world.entity_mut(entity).insert(Regrow(interval.max(0.0)));
    }
    for _ in 0..event.event.amount {
        let _ = world.spawn_attached(&event.event.product, at);
    }
    let name = world.entity_name(entity);
    world.popup_entity_for(&format!("Вы постригли {name}."), entity, event.user, PopupType::Small);
    event.handled = true;
}

fn examined(world: &mut World, entity: Entity, event: &mut Examined) {
    let Some(shearing) = world.get::<KdShearing>(entity) else { return; };
    let key = if shearing.is_sheared {
        "shearing-sheared-examine"
    } else {
        "shearing-grown-examine"
    };
    let name = world.entity_name(entity);
    event.push_markup(loc(world, key, &[("entity", name.into())]), 0);
}

fn dead(world: &World, entity: Entity) -> bool {
    world.get::<MobStateComponent>(entity).is_some_and(|mob| mob.current_state == MobState::Dead)
}

fn tick(world: &mut World) {
    let Some(dt) = world.get_resource::<GameTime>().map(GameTime::frame_time)
        .filter(|dt| dt.is_finite() && *dt > 0.0) else { return; };
    advance_regrowth(world, f64::from(dt));
}

fn advance_regrowth(world: &mut World, dt: f64) {
    let mut query = world.query::<(Entity, &KdShearing)>();
    let shorn: Vec<_> = query.iter(world).filter_map(|(entity, shearing)| {
        (shearing.is_sheared && world.get::<Paused>(entity).is_none()
            && !world.get::<MetaData>(entity).is_some_and(MetaData::terminating)).then_some(entity)
    }).collect();
    for entity in shorn {
        if dead(world, entity) {
            world.entity_mut(entity).remove::<(KdShearing, Regrow)>();
            continue;
        }
        let ready = if let Some(mut timer) = world.get_mut::<Regrow>(entity) {
            timer.0 -= dt;
            timer.0 <= 0.0
        } else {
            false
        };
        if ready {
            if let Some(mut shearing) = world.get_mut::<KdShearing>(entity) {
                shearing.is_sheared = false;
                shearing.regrow_at = None;
            }
            world.entity_mut(entity).remove::<Regrow>();
        }
    }
}

pub(super) fn install(world: &mut World, side: Side) {
    world.register_data_component_as::<KdShearing>("KDShearing");
    world.register_net_serde::<KdShearing>();
    if side.is_server() {
        world.subscribe::<KdShearing, MapInit>(|world, entity, _| on_init(world, entity));
        world.subscribe::<KdShearing, InteractUsing>(on_interact);
        world.subscribe::<KdShearing, DoAfterDone<Shear>>(on_done);
        world.subscribe::<KdShearing, Examined>(examined);
        world.add_game_systems(Update, tick);
    }
}

#[cfg(test)]
#[path = "shearing_tests.rs"]
mod tests;
