//! Редакторы ключа и замка: CESharedLockKeySystem.Verbs.cs,
//! CEKeyFileComponent.cs и CELockEditorComponent.cs в Content.Shared/_CE/LockKey,
//! KingdomDream @ bb84097c31a1bab3c6d1712fb9aab865ca1e56c4.
//! Нет пока: иконки сущности инструмента в сетевом меню глаголов.

use astrocore_audio::{AudioParams, AudioWorldExt, SoundSpecifier};
use astrocore_ecs::{EventWorldExt, RegistryWorldExt};
use astrocore_loc::LocArg;
use astrocore_map::{SpawnWorldExt, TransformWorldExt};
use bevy_ecs::{component::Component, entity::Entity, world::World};
use serde::{Deserialize, Serialize};

use crate::{
    Side,
    examine::loc,
    popups::{PopupType, PopupWorldExt},
    use_delay,
    verbs::{GetVerbs, Verb, VerbKind},
};

use super::{Key, ShapedLock};

const DEPTH: i32 = 2;

#[derive(Component, Clone, Debug, Deserialize, Serialize)]
#[serde(default, rename_all = "camelCase")]
struct KeyFile {
    use_sound: SoundSpecifier,
}

#[derive(Component, Clone, Debug, Deserialize, Serialize)]
#[serde(default, rename_all = "camelCase")]
struct LockEditor {
    use_sound: SoundSpecifier,
}

fn sound_params() -> AudioParams {
    AudioParams {
        variation: Some(0.02),
        ..Default::default()
    }
}

impl Default for KeyFile {
    fn default() -> Self {
        Self {
            use_sound: SoundSpecifier::path("/Audio/_CE/Effects/sharpening_stone.ogg")
                .with_params(sound_params()),
        }
    }
}

impl Default for LockEditor {
    fn default() -> Self {
        Self {
            use_sound: SoundSpecifier::collection("Screwdriver").with_params(sound_params()),
        }
    }
}

#[derive(Clone, Copy)]
enum Edit {
    Key,
    Lock,
}

pub(super) fn install(world: &mut World, side: Side) {
    world.register_data_component_as::<KeyFile>("CEKeyFile");
    world.register_data_component_as::<LockEditor>("CELockEditor");
    if side.is_server() {
        world.subscribe::<KeyFile, GetVerbs>(|world, tool, event| {
            add_verbs(world, tool, event, Edit::Key);
        });
        world.subscribe::<LockEditor, GetVerbs>(|world, tool, event| {
            add_verbs(world, tool, event, Edit::Lock);
        });
    }
}

fn add_verbs(world: &mut World, tool: Entity, event: &mut GetVerbs, edit: Edit) {
    if event.kind != VerbKind::Utility || !event.can_access || !event.can_interact {
        return;
    }
    let (target, user) = (event.target, event.user);
    let shape = match edit {
        Edit::Key => world.get::<Key>(target).map(|key| key.shape.as_slice()),
        Edit::Lock => world
            .get::<ShapedLock>(target)
            .filter(|lock| lock.can_embedded)
            .map(|lock| lock.shape.as_slice()),
    };
    let Some(shape) = shape else {
        return;
    };
    let category = loc(world, "ce-lock-verb-category", &[]);
    let hint = match edit {
        Edit::Key => "ce-lock-key-file-use-hint",
        Edit::Lock => "ce-lock-editor-use-hint",
    };
    for (index, &height) in shape.iter().enumerate() {
        let text = loc(world, hint, &[("num", LocArg::from(index.to_string()))]);
        let mut verb = Verb::new(VerbKind::Utility, text, move |world| {
            apply(world, tool, target, user, index, edit);
        });
        verb.category = Some(category.clone());
        verb.priority = -(index as i32);
        verb.disabled = matches!(edit, Edit::Key) && height <= -DEPTH;
        verb.close_menu = Some(false);
        event.verbs.push(verb);
    }
}

fn change_height(shape: &mut [i32], index: usize, edit: Edit) -> bool {
    let Some(height) = shape.get_mut(index) else {
        return false;
    };
    if *height > -DEPTH {
        *height -= 1;
    } else if matches!(edit, Edit::Lock) {
        *height = DEPTH;
    } else {
        return false;
    }
    true
}

fn apply(world: &mut World, tool: Entity, target: Entity, user: Entity, index: usize, edit: Edit) {
    if use_delay::is_delayed(world, tool, use_delay::DEFAULT_ID) {
        return;
    }
    let (sound, profile, message) = match edit {
        Edit::Key => {
            let Some(sound) = world.get::<KeyFile>(tool).map(|tool| tool.use_sound.clone()) else {
                return;
            };
            let Some(mut key) = world.get_mut::<Key>(target) else {
                return;
            };
            if !change_height(&mut key.shape, index, edit) {
                return;
            }
            (sound, format!("{:?}", key.shape), "ce-lock-key-file-updated")
        }
        Edit::Lock => {
            let Some(sound) = world.get::<LockEditor>(tool).map(|tool| tool.use_sound.clone())
            else {
                return;
            };
            let Some(mut lock) = world.get_mut::<ShapedLock>(target) else {
                return;
            };
            if !lock.can_embedded || !change_height(&mut lock.shape, index, edit) {
                return;
            }
            (sound, format!("{:?}", lock.shape), "ce-lock-editor-updated")
        }
    };
    use_delay::try_reset_delay(world, tool, false, use_delay::DEFAULT_ID);
    world.play_entity(&sound, target, None);
    if matches!(edit, Edit::Key) {
        if let Some(at) = world.map_coordinates(target) {
            let _ = world.spawn_on_map("EffectSparks", at);
        }
    }
    let notice = loc(world, message, &[]);
    world.popup_entity_for(&format!("{notice}{profile}"), target, user, PopupType::Small);
}

#[cfg(test)]
mod tests;
