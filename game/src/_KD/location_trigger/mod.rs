//! Content.{Shared,Server}/_KD/LocationTrigger, KingdomDream @ bb84097c31a1bab3c6d1712fb9aab865ca1e56c4.
//! Частные объявления при смене локации и выбор фоновой дорожки по циклу света.
//! Нет пока: общий музыкальный фон КД и его отдельный регулятор; часть оригинальных файлов отсутствует.

use astrocore_audio::{AudioWorldExt, SoundSpecifier, audio_length};
use astrocore_ecs::{EventWorldExt, GameWorldExt, RegistryWorldExt, Update};
use astrocore_map::{MapWorldExt, TransformWorldExt};
use astrocore_net::{Actor, NetEventWorldExt, NetTarget, Session};
use bevy_ecs::{component::Component, entity::Entity, world::World};
use serde::{Deserialize, Serialize};

use crate::{Side, ce::day_cycle, examine::loc, mind, popups::{PopupType, PopupWorldExt},
    step_trigger::{StepTriggerAttempt, StepTriggeredOn}};

#[derive(Component, Debug, Clone, Deserialize, Serialize)]
#[serde(default, rename_all = "camelCase")]
struct KDLocationTrigger {
    location: String,
    name: Option<String>,
    description: Option<String>,
    sound: Option<SoundSpecifier>,
    night_sound: Option<SoundSpecifier>,
    sound_duration: f32,
    sound_fade_duration: f32,
    ambient_music: Option<SoundSpecifier>,
    night_ambient_music: Option<SoundSpecifier>,
    ambient_volume: f32,
    ambient_fade_in: f32,
    ambient_fade_out: f32,
    popup_type: PopupType,
    screen_popup: bool,
    screen_fade_duration: f32,
    screen_hold_duration: f32,
}

impl Default for KDLocationTrigger {
    fn default() -> Self {
        Self { location: String::new(), name: None, description: None,
            sound: None, night_sound: None, sound_duration: 0.0, sound_fade_duration: 0.5,
            ambient_music: None, night_ambient_music: None, ambient_volume: -8.0,
            ambient_fade_in: 3.0, ambient_fade_out: 3.0, popup_type: PopupType::Large,
            screen_popup: false, screen_fade_duration: 0.35, screen_hold_duration: 1.5 }
    }
}

#[derive(Component)]
struct Visited { location: String, marker: Entity, night: bool }

#[derive(Debug, Clone, Serialize, Deserialize)]
struct Announcement {
    title: String, description: String, screen: bool,
    sound: Option<SoundSpecifier>, length: f32, timed: bool,
    sound_fade: f32, screen_fade: f32, screen_hold: f32,
    natural_duration: f32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct AmbientChange {
    sound: Option<SoundSpecifier>, fade_in: f32, fade_out: f32,
}

fn night(world: &World, body: Entity) -> bool {
    world.map_coordinates(body).and_then(|at| world.map_entity(at.map))
        .is_some_and(|map| day_cycle::is_night_with_cycle(world, map))
}

fn send_ambient(world: &mut World, session: Entity, cfg: &KDLocationTrigger, night: bool) {
    let source = (if night { cfg.night_ambient_music.as_ref() } else { None })
        .or(cfg.ambient_music.as_ref());
    let sound = source.and_then(|source| {
        let (path, mut params) = world.resolve_sound(source)?;
        audio_length(world, &path)?;
        let general = path.ends_with("General_Ambient2.ogg") || path.ends_with("General_Ambient3.ogg");
        params.volume = cfg.ambient_volume + if general { 0.0 } else { -14.0 };
        params.looped = true;
        Some(SoundSpecifier::path(&path).with_params(params))
    });
    world.send_net_event(NetTarget::Session(session), &AmbientChange {
        sound, fade_in: cfg.ambient_fade_in, fade_out: cfg.ambient_fade_out,
    });
}

fn playback_time(requested: f32, file: f32, fade: f32) -> (f32, bool) {
    if requested <= 0.0 { return (file, false); }
    if file <= 0.0 { return (requested, true); }
    let full = requested.min((file - fade).max(0.0));
    if full > 0.0 { (full, true) } else { (file, false) }
}

fn stepped(world: &mut World, marker: Entity, step: &mut StepTriggeredOn) {
    let body = step.tripper;
    let Some(cfg) = world.get::<KDLocationTrigger>(marker).cloned() else { return; };
    if cfg.location.is_empty() || mind::mind_of(world, body).is_none()
        || world.get::<Visited>(body).is_some_and(|v| v.location == cfg.location)
    { return; }
    let night = night(world, body);
    world.entity_mut(body).insert(Visited { location: cfg.location.clone(), marker, night });
    let Some(session) = world.get::<Actor>(body).map(|a| a.session)
        .filter(|s| world.get::<Session>(*s).is_some_and(|s| s.attached == Some(body)))
    else { return; };

    let source = (if night { cfg.night_sound.as_ref() } else { None }).or(cfg.sound.as_ref());
    let mut natural_duration = 0.0;
    let sound = source.and_then(|source| {
        let (path, params) = world.resolve_sound(source)?;
        natural_duration = audio_length(world, &path)?.as_secs_f32();
        Some(SoundSpecifier::path(&path).with_params(params))
    });
    let fade = cfg.sound_fade_duration.max(0.0);
    let (length, timed) = playback_time(cfg.sound_duration, natural_duration, fade);
    let title = cfg.name.as_deref().filter(|s| !s.trim().is_empty())
        .map(|s| loc(world, s, &[])).unwrap_or_default();
    let description = cfg.description.as_deref().filter(|s| !s.trim().is_empty())
        .map(|s| loc(world, s, &[])).unwrap_or_default();
    if !cfg.screen_popup && !title.is_empty() {
        world.popup_entity_for(&title, body, body, cfg.popup_type);
    }
    send_ambient(world, session, &cfg, night);
    world.send_net_event(NetTarget::Session(session), &Announcement {
        title, description, screen: cfg.screen_popup, sound, length, timed,
        sound_fade: fade, screen_fade: cfg.screen_fade_duration,
        screen_hold: cfg.screen_hold_duration, natural_duration,
    });
}

fn update_ambient(world: &mut World) {
    let active: Vec<_> = world.query::<(Entity, &Actor, &Visited)>().iter(world)
        .map(|(body, actor, state)| (body, actor.session, state.marker, state.night)).collect();
    for (body, session, marker, was_night) in active {
        let now = night(world, body);
        if now == was_night || !world.get::<Session>(session).is_some_and(|s| s.attached == Some(body)) {
            continue;
        }
        let Some(cfg) = world.get::<KDLocationTrigger>(marker).cloned() else { continue; };
        if let Some(mut state) = world.get_mut::<Visited>(body) { state.night = now; }
        send_ambient(world, session, &cfg, now);
    }
}

pub(super) fn install(world: &mut World, side: Side) {
    world.register_data_component::<KDLocationTrigger>();
    world.register_net_event::<Announcement>();
    world.register_net_event::<AmbientChange>();
    if side.is_server() {
        world.subscribe::<KDLocationTrigger, StepTriggerAttempt>(|_, _, step| step.continues = true);
        world.subscribe::<KDLocationTrigger, StepTriggeredOn>(stepped);
        world.add_game_systems(Update, update_ambient);
    }
    #[cfg(feature = "client")]
    if !side.is_server() { view::install(world); }
}

#[cfg(feature = "client")]
mod playback;
#[cfg(feature = "client")]
mod view;
#[cfg(feature = "client")]
pub use view::LocationTriggerUiPlugin;

#[cfg(test)]
mod tests;
