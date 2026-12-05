//! KDRegionExitWindow.cs, KingdomDream @ bb84097c31a1bab3c6d1712fb9aab865ca1e56c4.
//! Привязка исходных кнопок к отдельному подтверждению на сервере.

use astrocore_client::{Game, UiAction, UiStyle, spawn_button, spawn_label};
use astrocore_net::{NetEvent, NetEventWorldExt};
use bevy::{input::{ButtonState, keyboard::{Key, KeyboardInput}}, prelude::*};
use bevy_ecs::world::World as GameWorld;

use crate::examine::loc;
use super::{RegionExitChoice, RegionExitPrompt};

#[derive(Resource, Default)]
struct Current(Option<u64>);

#[derive(Component)]
struct Panel;

fn answer(world: &mut GameWorld, id: u64, leave: bool) {
    let Some(mut current) = world.get_resource_mut::<Current>() else { return; };
    if current.0 != Some(id) {
        return;
    }
    current.0 = None;
    world.send_net_event_to_server(&RegionExitChoice { id, leave });
}

pub(super) fn install(world: &mut GameWorld) {
    world.init_resource::<Current>();
    world.subscribe_net_event::<RegionExitPrompt>(|world, event: &mut NetEvent<RegionExitPrompt>| {
        if event.session.is_none() {
            world.resource_mut::<Current>().0 = Some(event.event.id);
        }
    });
}

fn draw(mut commands: Commands, game: Res<Game>, style: Res<UiStyle>,
    panels: Query<Entity, With<Panel>>, mut drawn: Local<Option<u64>>) {
    let world = &game.0;
    let current = world.get_resource::<Current>().and_then(|current| current.0);
    if current == *drawn {
        return;
    }
    *drawn = current;
    for panel in &panels {
        commands.entity(panel).despawn();
    }
    let Some(id) = current else { return; };
    let root = commands.spawn((
        Panel, GlobalZIndex(45),
        Node { position_type: PositionType::Absolute, width: Val::Percent(100.0),
            height: Val::Percent(100.0), align_items: AlignItems::Center,
            justify_content: JustifyContent::Center, ..default() },
    )).id();
    let window = commands.spawn((
        ChildOf(root),
        Node { flex_direction: FlexDirection::Column, width: Val::Px(430.0),
            max_width: Val::Percent(95.0), padding: UiRect::all(Val::Px(12.0)),
            row_gap: Val::Px(10.0), ..default() },
        BackgroundColor(Color::srgba(0.07, 0.08, 0.11, 0.97)),
    )).id();
    let title = commands.spawn((ChildOf(window), Node {
        justify_content: JustifyContent::SpaceBetween, ..default()
    })).id();
    spawn_label(&mut commands, title, &style, &loc(world, "kd-region-exit-window-title", &[]));
    spawn_button(&mut commands, title, &style, "×", UiAction::new(move |w| answer(w, id, false)));
    spawn_label(&mut commands, window, &style, &loc(world, "kd-region-exit-window-prompt", &[]));
    let buttons = commands.spawn((ChildOf(window), Node {
        justify_content: JustifyContent::Center, column_gap: Val::Px(20.0), ..default()
    })).id();
    for (label, leave) in [("kd-region-exit-window-stay", false), ("kd-region-exit-window-leave", true)] {
        spawn_button(&mut commands, buttons, &style, &loc(world, label, &[]),
            UiAction::new(move |w| answer(w, id, leave)));
    }
}

fn escape(mut keys: MessageReader<KeyboardInput>, mut game: ResMut<Game>) {
    let pressed = keys.read().any(|key| key.state == ButtonState::Pressed && key.logical_key == Key::Escape);
    if pressed && let Some(id) = game.0.get_resource::<Current>().and_then(|current| current.0) {
        answer(&mut game.0, id, false);
    }
}

pub struct RegionExitUiPlugin;
impl Plugin for RegionExitUiPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, (draw, escape));
    }
}
