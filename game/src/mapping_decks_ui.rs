//! Переключатель для многоэтажного маппинга Vicho.
//! Серверная команда основана на инструментах Content.Server/_CE/ZLevels/Mapping
//! KingdomDream @ bb84097c31a1bab3c6d1712fb9aab865ca1e56c4; кнопки — интерфейс Astrocore.

use astrocore_client::{UiAction, UiStyle, spawn_button};
use astrocore_map::{Transform as GameTransform, TransformWorldExt};
use astrocore_net::{ClientNet, RemoteConsoleWorldExt};
use bevy::prelude::*;

use crate::ce::z_mapping::saved_levels;

#[derive(Clone, PartialEq, Eq)]
pub(super) struct DeckView {
    current: i16,
    levels: Vec<i16>,
}

pub(super) fn view(world: &bevy_ecs::world::World) -> Option<DeckView> {
    let player = world.get_resource::<ClientNet>()?.attached?;
    let map = world.get::<GameTransform>(player)?.map()?;
    let current = world.world_transform(player)?.level;
    Some(DeckView {
        current,
        levels: saved_levels(world, map)?.iter().copied().collect(),
    })
}

pub(super) fn controls(commands: &mut Commands, style: &UiStyle, parent: Entity, deck: &DeckView) {
    commands.spawn((
        ChildOf(parent),
        style.text(format!("Рабочий этаж: {}", deck.current), 14.0),
    ));
    let row = commands.spawn((
        ChildOf(parent),
        Node {
            column_gap: Val::Px(4.0),
            row_gap: Val::Px(4.0),
            flex_wrap: FlexWrap::Wrap,
            ..default()
        },
    )).id();
    for &level in &deck.levels {
        if level == deck.current {
            commands.spawn((ChildOf(row), style.text(format!("[{level}]"), 14.0)));
        } else {
            let label = level.to_string();
            spawn_button(commands, row, style, &label, UiAction::new(move |world| {
                // Сервер ещё раз проверит контекст карты, уровень и права маппинга.
                world.execute_remote_command(&format!("znetwork-level {level}"));
            }));
        }
    }
}
