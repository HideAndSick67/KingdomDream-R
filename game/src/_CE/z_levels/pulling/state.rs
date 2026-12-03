//! Состояние CEZLevelPullingTransitionComponent.cs, KingdomDream
//! @ bb84097c31a1bab3c6d1712fb9aab865ca1e56c4.
//! Нет пока: сетевого состояния (реплицируется обычный Transform).

use astrocore_map::MapCoordinates;
use bevy_ecs::{component::Component, entity::Entity};

/// Не регистрируется в реестре данных: как в оригинале, не сохраняется в карту.
#[derive(Component, Clone, Copy, Debug)]
pub(super) struct PullTransition {
    pub puller: Entity,
    pub destination: MapCoordinates,
    pub deadline: f64,
    pub committed: bool,
}

pub(super) const SPEED: f32 = 5.0;
