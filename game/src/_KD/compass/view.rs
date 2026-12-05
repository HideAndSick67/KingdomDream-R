//! KDCompassClientSystem.cs и KDCompassWindow.xaml, KingdomDream @
//! bb84097c31a1bab3c6d1712fb9aab865ca1e56c4.
//! Вместо прокрутки длинный список разбит на страницы, чтобы сетевые сообщения были небольшими.

use astrocore_client::{Eye, Game, Sprite, UiAction, UiStyle, spawn_button, spawn_label};
use astrocore_math::Angle;
use astrocore_net::{AppearanceValue, AppearanceWorldExt, NetEvent, NetEventWorldExt};
use bevy::{input::{ButtonState, keyboard::{Key, KeyboardInput}}, prelude::*};
use bevy_ecs::world::World as GameWorld;

use crate::examine::loc;
use super::{ARROW, DOT, Choice, CompassChoice, CompassClose, CompassPage, KDCompass, Status};

#[derive(Resource, Default)]
struct Current(Option<CompassPage>);

#[derive(Component)]
struct Panel;

fn answer(world: &mut GameWorld, id: u64, page: u32, action: Choice) {
    let Some(mut current) = world.get_resource_mut::<Current>() else { return };
    if !current.0.as_ref().is_some_and(|current| current.id == id && current.page == page) {
        return;
    }
    if matches!(action, Choice::Close) {
        current.0 = None;
    }
    world.send_net_event_to_server(&CompassChoice { id, page, action });
}

pub(super) fn install(world: &mut GameWorld) {
    world.init_resource::<Current>();
    world.subscribe_net_event::<CompassPage>(|world, page: &mut NetEvent<CompassPage>| {
        if page.session.is_none() {
            world.resource_mut::<Current>().0 = Some(page.event.clone());
        }
    });
    world.subscribe_net_event::<CompassClose>(|world, close: &mut NetEvent<CompassClose>| {
        if close.session.is_none() {
            let mut current = world.resource_mut::<Current>();
            if current.0.as_ref().is_some_and(|page| page.id == close.event.id) {
                current.0 = None;
            }
        }
    });
}

fn status_marker(status: Status) -> (&'static str, Color) {
    match status {
        Status::Alive => ("kd-compass-status-alive", Color::srgb_u8(0x45, 0xb8, 0x4a)),
        Status::Wounded => ("kd-compass-status-wounded", Color::srgb_u8(0xe0, 0xc3, 0x3a)),
        Status::Critical => ("kd-compass-status-critical", Color::srgb_u8(0xe2, 0x8a, 0x2b)),
        Status::Dead => ("kd-compass-status-dead", Color::srgb_u8(0xc5, 0x3b, 0x3b)),
    }
}

fn draw(mut commands: Commands, game: Res<Game>, style: Res<UiStyle>,
    panels: Query<Entity, With<Panel>>, mut drawn: Local<Option<CompassPage>>) {
    let world = &game.0;
    let current = world.get_resource::<Current>().and_then(|c| c.0.as_ref());
    if current == (*drawn).as_ref() {
        return;
    }
    *drawn = current.cloned();
    for panel in &panels {
        commands.entity(panel).despawn();
    }
    let Some(current) = current else { return };
    let (id, page) = (current.id, current.page);
    let root = commands.spawn((Panel, GlobalZIndex(44), Node {
        position_type: PositionType::Absolute, width: Val::Percent(100.0), height: Val::Percent(100.0),
        align_items: AlignItems::Center, justify_content: JustifyContent::Center, ..default()
    })).id();
    let window = commands.spawn((ChildOf(root), Node {
        width: Val::Px(380.0), max_width: Val::Percent(95.0), flex_direction: FlexDirection::Column,
        padding: UiRect::all(Val::Px(10.0)), row_gap: Val::Px(6.0), ..default()
    }, BackgroundColor(Color::srgba(0.07, 0.08, 0.11, 0.97)))).id();
    let header = commands.spawn((ChildOf(window), Node {
        justify_content: JustifyContent::SpaceBetween, ..default()
    })).id();
    spawn_label(&mut commands, header, &style, &loc(world, "kd-compass-window-title", &[]));
    spawn_button(&mut commands, header, &style, "×", UiAction::new(move |w| answer(w, id, page, Choice::Close)));
    spawn_label(&mut commands, window, &style, &loc(world, "kd-compass-window-hint", &[]));
    if current.rows.is_empty() {
        spawn_label(&mut commands, window, &style, &loc(world, "kd-compass-window-empty", &[]));
    }
    for (index, entry) in current.rows.iter().enumerate() {
        let row = commands.spawn((ChildOf(window), Node {
            align_items: AlignItems::Center, column_gap: Val::Px(6.0), ..default()
        })).id();
        let (key, color) = status_marker(entry.status);
        commands.spawn((ChildOf(row), Node { width: Val::Px(12.0), height: Val::Px(12.0), ..default() }, BackgroundColor(color)));
        if entry.selected {
            spawn_label(&mut commands, row, &style, &format!("✓ {}", entry.name));
        } else {
            spawn_button(&mut commands, row, &style, &entry.name, UiAction::new(move |w| {
                answer(w, id, page, Choice::Select(index as u8));
            }));
        }
        spawn_label(&mut commands, row, &style, &loc(world, key, &[]));
    }
    let footer = commands.spawn((ChildOf(window), Node {
        justify_content: JustifyContent::Center, column_gap: Val::Px(8.0), ..default()
    })).id();
    if page > 0 {
        spawn_button(&mut commands, footer, &style, "‹", UiAction::new(move |w| answer(w, id, page, Choice::Page(page - 1))));
    }
    spawn_button(&mut commands, footer, &style, &loc(world, "kd-compass-clear", &[]),
        UiAction::new(move |w| answer(w, id, page, Choice::Clear)));
    if current.more {
        spawn_button(&mut commands, footer, &style, "›", UiAction::new(move |w| answer(w, id, page, Choice::Page(page + 1))));
    }
}

fn escape(mut keys: MessageReader<KeyboardInput>, mut game: ResMut<Game>) {
    if !keys.read().any(|k| k.state == ButtonState::Pressed && k.logical_key == Key::Escape) {
        return;
    }
    let request = game.0.get_resource::<Current>().and_then(|c| c.0.as_ref()).map(|c| (c.id, c.page));
    if let Some((id, page)) = request {
        answer(&mut game.0, id, page, Choice::Close);
    }
}

fn rotate(eye: Res<Eye>, mut game: ResMut<Game>) {
    let world = &mut game.0;
    let mut query = world.query_filtered::<Entity, (With<KDCompass>, With<Sprite>)>();
    let arrows: Vec<_> = query.iter(world).map(|entity| {
        let visual = if matches!(world.appearance(entity, DOT), Some(AppearanceValue::Bool(true))) {
            Some(("dot", Angle::ZERO))
        } else if let Some(AppearanceValue::Float(angle)) = world.appearance(entity, ARROW) {
            Some(("arrow", Angle(*angle) + eye.rotation))
        } else {
            None
        };
        (entity, visual)
    }).collect();
    for (entity, visual) in arrows {
        let Some(mut sprite) = world.get_mut::<Sprite>(entity) else { continue };
        let Some(index) = sprite.layer_index("arrow") else { continue };
        if let Some((state, rotation)) = visual {
            if !sprite.layers[index].visible {
                sprite.layers[index].visible = true;
            }
            if sprite.layers[index].state.as_deref() != Some(state) {
                sprite.layers[index].state = Some(state.to_owned());
            }
            if sprite.layers[index].rotation != rotation {
                sprite.layers[index].rotation = rotation;
            }
        } else if sprite.layers[index].visible {
            sprite.layers[index].visible = false;
        }
    }
}

pub struct CompassUiPlugin;
impl Plugin for CompassUiPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, (draw, escape, rotate));
    }
}
