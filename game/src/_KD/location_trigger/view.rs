//! Content.Client/_CE/Roundflow/CEScreenPopupControl.cs @ bb84097c31a1bab3c6d1712fb9aab865ca1e56c4.
//! Титр получает исходную длительность, новый титр заменяет текущий.
//! Нет пока: гарнитуры Preciosa и богатой разметки исходного окна.

use astrocore_client::{Game, UiStyle};
use astrocore_net::{ClientNet, ClientStatus, NetEvent, NetEventWorldExt};
use bevy::prelude::*;
use bevy_ecs::world::World as GameWorld;

use super::{AmbientChange, Announcement, playback::Clip};

#[derive(Resource, Default)]
struct PlayerView {
    body: Option<Entity>,
    serial: u64,
    screen: Option<Screen>,
    spoken: Option<(Clip, bool)>,
    ambient: Option<Clip>,
    outgoing: Vec<Clip>,
}

struct Screen { serial: u64, title: String, subtitle: String, elapsed: f32, fade: f32, hold_end: f32, end: f32 }

impl Screen {
    fn alpha(&self) -> f32 {
        if self.elapsed < self.fade { self.elapsed / self.fade }
        else if self.elapsed < self.hold_end { 1.0 }
        else { ((self.end - self.elapsed) / (self.end - self.hold_end).max(f32::EPSILON)).clamp(0.0, 1.0) }
    }
}

fn attach(world: &mut GameWorld, state: &mut PlayerView) -> bool {
    let body = world.get_resource::<ClientNet>()
        .filter(|net| matches!(net.status, ClientStatus::Connected))
        .and_then(|net| net.attached);
    if state.body != body {
        if let Some((clip, _)) = state.spoken.take() { clip.cut(world); }
        if let Some(clip) = state.ambient.take() { clip.cut(world); }
        for clip in state.outgoing.drain(..) { clip.cut(world); }
        state.screen = None;
        state.body = body;
    }
    body.is_some()
}

pub(super) fn install(world: &mut GameWorld) {
    world.init_resource::<PlayerView>();
    world.subscribe_net_event::<AmbientChange>(|world, net: &mut NetEvent<AmbientChange>| {
        if net.session.is_some() { return; }
        world.resource_scope(|world, mut state: Mut<PlayerView>| {
            if !attach(world, &mut state) { return; }
            if let Some(mut old) = state.ambient.take() {
                old.fade_out(net.event.fade_out);
                state.outgoing.push(old);
            }
            state.ambient = net.event.sound.as_ref()
                .and_then(|sound| Clip::start(world, sound, net.event.fade_in, None, None));
        });
    });
    world.subscribe_net_event::<Announcement>(|world, net: &mut NetEvent<Announcement>| {
        if net.session.is_some() { return; }
        let ev = &net.event;
        world.resource_scope(|world, mut state: Mut<PlayerView>| {
            if !attach(world, &mut state) { return; }
            let screen = ev.screen && (!ev.title.is_empty() || !ev.description.is_empty() || ev.sound.is_some());
            if state.spoken.as_ref().is_some_and(|(_, was_screen)| !was_screen || screen || ev.sound.is_some())
                && let Some((mut old, _)) = state.spoken.take()
            {
                old.fade_out(ev.sound_fade);
                state.outgoing.push(old);
            }
            if let Some(sound) = &ev.sound {
                let timed = ev.timed.then_some((ev.length, ev.sound_fade));
                let natural = (ev.natural_duration > 0.0).then_some(ev.natural_duration);
                state.spoken = Clip::start(world, sound, 0.0, timed, natural).map(|clip| (clip, screen));
            }
            if !screen { return; }
            state.serial = state.serial.wrapping_add(1);
            let fade = ev.screen_fade.max(0.05);
            let hold_end = if ev.sound.is_some() && ev.length > 0.0 {
                fade.max(ev.length)
            } else {
                fade + ev.screen_hold.max(0.0)
            };
            let end = hold_end + if ev.sound.is_some() { ev.sound_fade } else { 0.0 };
            state.screen = Some(Screen { serial: state.serial, title: ev.title.clone(),
                subtitle: ev.description.clone(), elapsed: 0.0, fade, hold_end, end });
        });
    });
}

#[derive(Component)]
struct Banner;
#[derive(Component)]
struct BannerText;

fn draw(mut commands: Commands, mut game: ResMut<Game>, time: Res<Time>, style: Res<UiStyle>,
        panels: Query<Entity, With<Banner>>, mut labels: Query<&mut TextColor, With<BannerText>>,
        mut shown: Local<Option<u64>>) {
    game.0.resource_scope(|world, mut state: Mut<PlayerView>| {
        attach(world, &mut state);
        let dt = time.delta_secs();
        state.outgoing.retain_mut(|clip| clip.tick(world, dt));
        if state.ambient.as_mut().is_some_and(|clip| !clip.tick(world, dt)) { state.ambient = None; }
        if let Some((clip, from_screen)) = &mut state.spoken
            && !clip.tick(world, dt)
        {
            let from_screen = *from_screen;
            state.spoken = None;
            if from_screen && let Some(screen) = &mut state.screen
                && screen.elapsed < screen.end {
                screen.hold_end = screen.elapsed.max(screen.fade);
                screen.end = screen.hold_end + 0.05;
            }
        }
        if let Some(screen) = &mut state.screen {
            screen.elapsed += dt;
            if screen.elapsed >= screen.end { state.screen = None; }
        }
        let current = state.screen.as_ref().map(|screen| screen.serial);
        let color = Color::srgba(1.0, 1.0, 1.0, state.screen.as_ref().map_or(0.0, Screen::alpha));
        if current == *shown {
            for mut label in &mut labels { label.0 = color; }
            return;
        }
        *shown = current;
        for panel in &panels { commands.entity(panel).despawn(); }
        let Some(screen) = &state.screen else { return; };
        let root = commands.spawn((Banner, GlobalZIndex(25), Node {
            position_type: PositionType::Absolute, top: Val::Px(120.0),
            width: Val::Percent(100.0), flex_direction: FlexDirection::Column,
            align_items: AlignItems::Center, row_gap: Val::Px(10.0), ..default()
        })).id();
        for (s, size) in [(&screen.title, 82.0), (&screen.subtitle, 63.0)] {
            if !s.is_empty() {
                commands.spawn((ChildOf(root), BannerText, Text::new(s.clone()),
                    TextFont { font: style.font.clone().into(), font_size: size, ..default() }, TextColor(color)));
            }
        }
    });
}

pub struct LocationTriggerUiPlugin;
impl Plugin for LocationTriggerUiPlugin {
    fn build(&self, app: &mut App) { app.add_systems(Update, draw); }
}
