//! DirectionalArrowIndicatorSystem.cs, KingdomDream @ bb84097c31a1bab3c6d1712fb9aab865ca1e56c4.
//! Клиентская стрелка следует исходному смещению и глубине; не добавляется в сетевой мир.

use astrocore_ecs::{GameTime, GameWorldExt, LifecycleWorldExt, Update};
use astrocore_map::{EntityCoordinates, SpawnWorldExt, Transform, TransformWorldExt};
use astrocore_math::{Angle, Vec2};
use astrocore_net::{Detached, NetEntities, NetEvent, NetEventWorldExt};
use bevy_ecs::{entity::Entity, resource::Resource, world::World};

use super::{Arrow, EDGE, MAX_ARROWS, ShowDirectionalArrows};

const MAX_MARKERS: usize = 64;

#[derive(Resource, Default)]
struct Active(Vec<Marker>);

struct Marker {
    source: Entity,
    entity: Entity,
    arrow: Arrow,
    invert: bool,
    until: f64,
}

fn arrow_pose(arrow: &Arrow, entity_position: Vec2, world_rotation: Angle, local_rotation: Angle, invert: bool)
    -> (Vec2, Angle)
{
    let offset = arrow.offset + Vec2::new(0.0, EDGE);
    let correction = if invert { Angle(2.0 * local_rotation.0) } else { Angle::ZERO };
    (entity_position + world_rotation.rotate(offset), world_rotation + arrow.rotation - correction)
}

fn placement(world: &World, source: Entity, arrow: &Arrow, invert: bool) -> Option<(EntityCoordinates, Angle)> {
    if world.get::<Detached>(source).is_some() {
        return None;
    }
    let transform = world.get::<Transform>(source)?;
    let root = transform.grid().or(transform.map())?;
    let at = world.world_transform(source)?;
    let base = world.world_transform(root)?;
    let (point, angle) = arrow_pose(arrow, at.position, at.rotation, transform.local_rotation(), invert);
    if !point.is_finite() || !angle.0.is_finite() {
        return None;
    }
    Some((EntityCoordinates::on_level(root, base.to_local(point), at.level.checked_sub(base.level)?), angle - base.rotation))
}

fn time(world: &World) -> f64 {
    world.resource::<GameTime>().cur_time().as_secs_f64()
}

fn show(world: &mut World, event: &mut NetEvent<ShowDirectionalArrows>) {
    if event.session.is_some() {
        return;
    }
    let cue = &event.event;
    let Some(source) = world.get_resource::<NetEntities>().and_then(|net| net.entity(cue.target))
    else { return };
    let until = time(world) + f64::from(cue.lifetime);
    let mut active = std::mem::take(&mut world.resource_mut::<Active>().0);
    // Повторный осмотр продлевает стрелки того же объекта, а не копит их стопкой.
    active.retain(|old| {
        if old.source != source {
            return true;
        }
        world.queue_delete(old.entity);
        false
    });
    for arrow in cue.arrows.iter().take(MAX_ARROWS) {
        if active.len() >= MAX_MARKERS {
            break;
        }
        let Some((at, rotation)) = placement(world, source, arrow, cue.invert_rotation) else { continue };
        let Ok(entity) = world.spawn_attached(&arrow.arrow_type, at) else { continue };
        let _ = world.set_coordinates(entity, at, Some(rotation));
        active.push(Marker { source, entity, arrow: arrow.clone(), invert: cue.invert_rotation, until });
    }
    world.resource_mut::<Active>().0 = active;
}

fn update(world: &mut World) {
    let now = time(world);
    let mut active = std::mem::take(&mut world.resource_mut::<Active>().0);
    active.retain(|marker| {
        if now < marker.until && let Some((at, angle)) = placement(world, marker.source, &marker.arrow, marker.invert)
            && world.set_coordinates(marker.entity, at, Some(angle)).is_ok()
        {
            return true;
        }
        world.queue_delete(marker.entity);
        false
    });
    world.resource_mut::<Active>().0 = active;
}

pub(super) fn install(world: &mut World) {
    world.init_resource::<Active>();
    world.subscribe_net_event::<ShowDirectionalArrows>(show);
    world.add_game_systems(Update, update);
}

#[cfg(test)]
mod tests;
