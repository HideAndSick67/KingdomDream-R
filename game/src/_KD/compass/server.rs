//! KDCompassSystem.cs, KingdomDream @ bb84097c31a1bab3c6d1712fb9aab865ca1e56c4.
//! Список доступен только сессии, которая держит использованный компас.
//! Стрелка обновляется раз в 0,1 с независимо от PVS цели, как в КД.

use std::collections::HashMap;

use astrocore_ecs::{EventWorldExt, GameTime, GameWorldExt, Update};
use astrocore_loc::EntityNameWorldExt;
use astrocore_map::TransformWorldExt;
use astrocore_net::{AppearanceWorldExt, NetEvent, NetEventWorldExt, NetTarget, PlayerDisconnected, Session};
use bevy_ecs::{entity::Entity, resource::Resource, world::World};

use crate::{
    damage::Damageable, fixed_point::FixedPoint2, hands::HandsWorldExt,
    interaction::UseInHand, inventory::{Inventory, InventoryWorldExt},
    mobs::{MobState, MobStateWorldExt},
};
use super::{ARROW, DOT, Choice, CompassChoice, CompassClose, CompassPage, KDCompass, KDCross, Needle, PAGE_SIZE, Row, Status, needle};

#[derive(Resource, Default)]
struct Windows {
    next: u64,
    elapsed: f32,
    open: HashMap<Entity, Window>,
}

struct Window {
    id: u64,
    actor: Entity,
    compass: Entity,
    page: u32,
    targets: Vec<Entity>,
}

fn worn_cross(world: &World, wearer: Entity) -> Option<&KDCross> {
    ["neck", "crause"].into_iter().find_map(|slot| {
        world.slot_entity(wearer, slot).and_then(|item| world.get::<KDCross>(item))
    })
}

fn status(world: &World, wearer: Entity) -> Status {
    match world.mob_state(wearer) {
        Some(MobState::Dead) => Status::Dead,
        Some(MobState::Critical) => Status::Critical,
        _ if world.get::<Damageable>(wearer).is_some_and(|d| d.total_damage > FixedPoint2::ZERO) => {
            Status::Wounded
        }
        _ => Status::Alive,
    }
}

fn allowed(world: &World, session: Entity, actor: Entity, compass: Entity) -> bool {
    world.get::<Session>(session).is_some_and(|state| state.attached == Some(actor))
        && world.get::<KDCompass>(compass).is_some()
        && world.hand_holding(actor, compass).is_some()
}

fn close(world: &mut World, session: Entity) {
    if let Some(window) = world.resource_mut::<Windows>().open.remove(&session) {
        world.send_net_event(NetTarget::Session(session), &CompassClose { id: window.id });
    }
}

fn send_page(world: &mut World, session: Entity) {
    let Some(window) = world.resource::<Windows>().open.get(&session) else { return };
    let (id, page, compass) = (window.id, window.page, window.compass);
    let target = world.get::<KDCompass>(compass).and_then(|component| component.target);
    let start = page as usize * PAGE_SIZE;
    let rows = window.targets.iter().skip(start).take(PAGE_SIZE).map(|wearer| {
        Row {
            // Пакет страницы ограничен; имена не могут раздувать надёжное сообщение.
            name: world.entity_name(*wearer).chars().take(64).collect(),
            status: status(world, *wearer),
            selected: target == Some(*wearer),
        }
    }).collect();
    let more = window.targets.len() > start + PAGE_SIZE;
    world.send_net_event(NetTarget::Session(session), &CompassPage { id, page, more, rows });
}

fn on_use(world: &mut World, compass: Entity, event: &mut UseInHand) {
    if event.handled || world.hand_holding(event.user, compass).is_none() {
        return;
    }
    let mut sessions = world.query::<(Entity, &Session)>();
    let Some(session) = sessions.iter(world).find_map(|(session, data)|
        (data.attached == Some(event.user)).then_some(session)
    ) else { return };
    let mut wearers = world.query_filtered::<Entity, bevy_ecs::query::With<Inventory>>();
    let mut rows: Vec<_> = wearers.iter(world).filter_map(|wearer| {
        let rich = worn_cross(world, wearer)?.prestigious;
        let name = world.entity_name(wearer);
        Some((wearer, rich, name.to_lowercase(), name))
    }).collect();
    rows.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.2.cmp(&b.2)).then_with(|| a.3.cmp(&b.3))
        .then_with(|| a.0.cmp(&b.0)));
    let mut windows = world.resource_mut::<Windows>();
    windows.next = windows.next.wrapping_add(1);
    let id = windows.next;
    windows.open.insert(session, Window {
        id, actor: event.user, compass, page: 0,
        targets: rows.into_iter().map(|(wearer, ..)| wearer).collect(),
    });
    event.handled = true;
    send_page(world, session);
}

fn choose(world: &mut World, event: &mut NetEvent<CompassChoice>) {
    let Some(session) = event.session else { return };
    let request = event.event;
    let Some(window) = world.resource::<Windows>().open.get(&session) else { return };
    if window.id != request.id || window.page != request.page {
        return;
    }
    let (actor, compass) = (window.actor, window.compass);
    if !allowed(world, session, actor, compass) {
        close(world, session);
        return;
    }
    match request.action {
        Choice::Close => {
            close(world, session);
            return;
        }
        Choice::Page(page) => {
            if page.abs_diff(window.page) != 1
                || (page as usize).saturating_mul(PAGE_SIZE) >= window.targets.len()
            {
                return;
            }
            if let Some(window) = world.resource_mut::<Windows>().open.get_mut(&session) {
                window.page = page;
            }
        }
        Choice::Select(row) => {
            if row as usize >= PAGE_SIZE {
                return;
            }
            let index = window.page as usize * PAGE_SIZE + row as usize;
            let Some(target) = window.targets.get(index).copied() else { return };
            if worn_cross(world, target).is_none() {
                return;
            }
            if let Some(mut component) = world.get_mut::<KDCompass>(compass) {
                component.target = Some(target);
            }
            update_needle(world, compass, target);
        }
        Choice::Clear => {
            if let Some(mut component) = world.get_mut::<KDCompass>(compass) {
                component.target = None;
            }
            show(world, compass, Needle::Hidden);
        }
    }
    send_page(world, session);
}

fn show(world: &mut World, compass: Entity, state: Needle) {
    world.set_appearance(compass, DOT, state == Needle::Dot);
    if let Needle::Arrow(angle) = state {
        world.set_appearance(compass, ARROW, angle.0);
    } else {
        world.remove_appearance(compass, ARROW);
    }
}

fn update_needle(world: &mut World, compass: Entity, target: Entity) {
    let target_at = world.map_coordinates(target).filter(|_| worn_cross(world, target).is_some());
    let Some(target_at) = target_at else {
        if let Some(mut component) = world.get_mut::<KDCompass>(compass) {
            component.target = None;
        }
        show(world, compass, Needle::Hidden);
        return;
    };
    let state = world.map_coordinates(compass).map_or(Needle::Hidden, |at| {
        needle(at.position, target_at.position, at.map == target_at.map && at.z == target_at.z)
    });
    show(world, compass, state);
}

fn update(world: &mut World) {
    let dt = world.resource::<GameTime>().frame_time();
    let mut windows = world.resource_mut::<Windows>();
    windows.elapsed += dt;
    if windows.elapsed < 0.1 {
        return;
    }
    windows.elapsed = 0.0;
    let expired: Vec<_> = world.resource::<Windows>().open.iter().filter_map(|(session, win)|
        (!allowed(world, *session, win.actor, win.compass)).then_some(*session)
    ).collect();
    for session in expired {
        close(world, session);
    }
    let mut query = world.query::<(Entity, &KDCompass)>();
    let active: Vec<_> = query.iter(world)
        .filter_map(|(entity, component)| Some((entity, component.target?))).collect();
    for (compass, target) in active {
        update_needle(world, compass, target);
    }
}

pub(super) fn install(world: &mut World) {
    world.init_resource::<Windows>();
    world.subscribe::<KDCompass, UseInHand>(on_use);
    world.subscribe_net_event::<CompassChoice>(choose);
    world.subscribe_broadcast::<PlayerDisconnected>(|world, event| {
        world.resource_mut::<Windows>().open.remove(&event.session);
    });
    world.add_game_systems(Update, update);
}
