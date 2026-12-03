//! Данные ChasmComponent.cs и ChasmFallingComponent.cs, KingdomDream
//! @ bb84097c31a1bab3c6d1712fb9aab865ca1e56c4.
//! Нет пока: проигрывателя клиентской анимации.

use astrocore_audio::SoundSpecifier;
use bevy_ecs::component::Component;
use serde::{Deserialize, Serialize};

pub(super) fn falling_sound() -> SoundSpecifier {
    SoundSpecifier::path("/Audio/Effects/falling.ogg")
}

#[derive(Component, Clone, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub(super) struct Chasm {
    pub falling_sound: SoundSpecifier,
}

impl Default for Chasm {
    fn default() -> Self {
        Self { falling_sound: falling_sound() }
    }
}

#[derive(Component, Clone, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub(super) struct ChasmFalling {
    pub animation_time: f64,
    pub deletion_time: f64,
    pub next_deletion_time: Option<f64>,
    pub animation_scale: astrocore_math::Vec2,
}

impl Default for ChasmFalling {
    fn default() -> Self {
        Self {
            animation_time: 1.5,
            deletion_time: 1.8,
            next_deletion_time: None,
            animation_scale: astrocore_math::Vec2::splat(0.01),
        }
    }
}
