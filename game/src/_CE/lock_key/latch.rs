//! Направленная защёлка (CESharedLockKeySystem.DirectionalLatch.cs),
//! KingdomDream @ bb84097c31a1bab3c6d1712fb9aab865ca1e56c4.
//! Звук отказа берётся из CEDoorInteractionPopup, если настроен.

use astrocore_ecs::{EventWorldExt, RegistryWorldExt};
use astrocore_map::TransformWorldExt;
use astrocore_math::Direction;
use bevy_ecs::{component::Component, entity::Entity, world::World};
use serde::{Deserialize, Serialize};

use crate::{
    Side,
    ce::door_popup,
    examine::loc,
    hands::Hands,
    lock::{self, Lock},
    popups::{PopupType, PopupWorldExt},
    verbs::{GetVerbs, Verb, VerbKind},
};

#[derive(Component, Clone, Debug, Default, Deserialize, Serialize)]
#[serde(default)]
struct DirectionalLatch {
    direction: Direction,
}

pub(crate) fn has_directional_latch(world: &World, target: Entity) -> bool {
    world.get::<DirectionalLatch>(target).is_some()
}

pub(super) fn install(world: &mut World, side: Side) {
    world.register_data_component_as::<DirectionalLatch>("CEDirectionalLatch");
    if side.is_server() {
        world.subscribe::<DirectionalLatch, GetVerbs>(add_verb);
    }
}

fn correct_side(world: &World, user: Entity, target: Entity) -> bool {
    let (Some(user), Some(at), Some(transform), Some(latch)) = (
        world.map_coordinates(user),
        world.map_coordinates(target),
        world.world_transform(target),
        world.get::<DirectionalLatch>(target),
    ) else {
        return false;
    };
    if user.map != at.map || user.z != at.z || user.position == at.position {
        return false;
    }
    let required = (transform.rotation + latch.direction.angle()).cardinal_direction();
    Direction::from_vec(user.position - at.position) == required
}

fn add_verb(world: &mut World, target: Entity, event: &mut GetVerbs) {
    if event.kind != VerbKind::Alternative
        || !event.can_access
        || !event.can_interact
        || world.get::<Hands>(event.user).is_none()
        || world.get::<Lock>(target).is_none()
    {
        return;
    }
    let user = event.user;
    let locked = lock::is_locked(world, target);
    let text = loc(
        world,
        if locked { "toggle-lock-verb-unlock" } else { "toggle-lock-verb-lock" },
        &[],
    );
    let mut verb = Verb::new(VerbKind::Alternative, text, move |world| {
        let locked = lock::is_locked(world, target);
        if !correct_side(world, user, target) {
            let key = if locked {
                "ce-directional-latch-cannot-unlock"
            } else {
                "ce-directional-latch-cannot-lock"
            };
            let text = loc(world, key, &[]);
            world.popup_entity_for(&text, target, user, PopupType::Small);
            door_popup::play_sound(world, target);
        } else if locked {
            lock::try_unlock(world, target, user);
        } else {
            lock::try_lock(world, target, user);
        }
    });
    verb.disabled = !lock::can_toggle(world, target, user, true);
    verb.icon = Some(if locked {
        "/Textures/Interface/VerbIcons/unlock.svg.192dpi.png".into()
    } else {
        "/Textures/Interface/VerbIcons/lock.svg.192dpi.png".into()
    });
    event.verbs.push(verb);
}
