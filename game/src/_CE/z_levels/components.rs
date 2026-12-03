//! CEZPhysicsComponent.cs и CEZLevelHighGroundComponent.cs из KingdomDream
//! @ bb84097c31a1bab3c6d1712fb9aab865ca1e56c4.
//! Нет пока: клиентской коррекции высоты спрайта.

use bevy_ecs::component::Component;
use serde::{Deserialize, Serialize};

#[derive(Component, Debug, Clone, Deserialize, Serialize)]
#[serde(default, rename_all = "camelCase")]
pub(super) struct CeZPhysics {
    pub velocity: f32,
    pub local_position: f32,
    pub current_z_level: i32,
    pub current_ground_height: f32,
    pub current_sticky_ground: bool,
    pub bounciness: f32,
    pub gravity_multiplier: f32,
    pub no_rot_default: bool,
    pub draw_depth_default: i32,
    pub sprite_offset_default: astrocore_math::Vec2,
    pub auto_step: bool,
}

impl Default for CeZPhysics {
    fn default() -> Self {
        Self {
            velocity: 0.0,
            local_position: 0.0,
            current_z_level: 0,
            current_ground_height: 0.0,
            current_sticky_ground: false,
            bounciness: 0.3,
            gravity_multiplier: 1.0,
            no_rot_default: false,
            draw_depth_default: 0,
            sprite_offset_default: astrocore_math::Vec2::ZERO,
            auto_step: true,
        }
    }
}

#[derive(Component, Debug, Clone, Deserialize, Serialize)]
#[serde(default, rename_all = "camelCase")]
pub(super) struct CeZLevelHighGround {
    pub height_curve: Vec<f32>,
    pub stick: bool,
    pub support_only_from_above: bool,
    pub preview_up_level: bool,
    pub preview_range: f32,
    pub corner: bool,
}

impl Default for CeZLevelHighGround {
    fn default() -> Self {
        Self {
            height_curve: vec![1.05, 1.05],
            stick: false,
            support_only_from_above: false,
            preview_up_level: true,
            preview_range: 5.0,
            corner: false,
        }
    }
}
