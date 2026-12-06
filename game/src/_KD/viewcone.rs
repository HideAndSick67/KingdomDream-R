//! Content.Shared/_KD/Viewcone/{Components/{ViewconeComponent,ViewconeModifierComponent},ViewconeAngleSystem}.cs
//! и Content.Client/_KD/Viewcone/ViewconeOverlaySystem.cs,
//! KingdomDream @ bb84097c31a1bab3c6d1712fb9aab865ca1e56c4.
//! Данные конуса, множители экипировки, отдельные углы глаз и проверка видимости.
//! Нет пока: клиентского шейдера, обработки поворота взгляда, контейнеров и скрытия сущностей.

use astrocore_ecs::RegistryWorldExt;
use astrocore_net::NetRegistryWorldExt;
use bevy_ecs::{component::Component, entity::Entity, world::World};
use serde::{Deserialize, Serialize};

use crate::inventory::{SlotFlags, worn_items};

use super::eye_injury::EyeHealth;

const GEAR: SlotFlags = SlotFlags(SlotFlags::HEAD.0 | SlotFlags::EYES.0 | SlotFlags::MASK.0);
const LERP_HALF_LIFE: f32 = 0.065;

#[derive(Component, Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub(crate) struct Viewcone {
    pub base_cone_angle: f32,
    pub cone_feather: f32,
    pub cone_ignore_radius: f32,
    pub cone_ignore_feather: f32,
    pub fade_time: f32,
    pub fade_start: f32,
}

impl Default for Viewcone {
    fn default() -> Self {
        Self {
            base_cone_angle: 300.0, cone_feather: 24.0, cone_ignore_radius: 1.0,
            cone_ignore_feather: 0.01, fade_time: 5.0, fade_start: 0.3,
        }
    }
}

#[derive(Component, Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct ViewconeModifier {
    angle_modifier: f32,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct ConeHalves {
    pub left: f32,
    pub right: f32,
}

impl ConeHalves {
    /// Новый тип данных для следующего клиентского шага. У нулевой стороны переход
    /// начинается сразу, как в FrameUpdate референса.
    #[allow(dead_code)]
    pub(crate) fn approach(self, target: Self, delta_seconds: f32) -> Self {
        let k = 1.0 - 2.0_f32.powf(-delta_seconds.max(0.0) / LERP_HALF_LIFE);
        let lerp = |from: f32, to: f32| if from < 0.01 { to } else { from + (to - from) * k };
        Self { left: lerp(self.left, target.left), right: lerp(self.right, target.right) }
    }

    /// Угол в градусах от направления взгляда, положительный вправо. Граница вне конуса.
    #[allow(dead_code)]
    pub(crate) fn contains(self, signed_angle: f32, distance_squared: f32, ignore_radius: f32) -> bool {
        let side = if signed_angle >= 0.0 { self.right } else { self.left };
        distance_squared < ignore_radius * ignore_radius || signed_angle.abs() < side
    }
}

fn target_halves(angle: f32, eyes: Option<EyeHealth>) -> ConeHalves {
    let (left, right) = eyes.map_or((angle * 0.5, angle * 0.5), |eyes| eyes.cone_halves(angle));
    ConeHalves { left, right }
}

fn angle_after_gear(base: f32, modifiers: impl Iterator<Item = f32>) -> f32 {
    (base * modifiers.product::<f32>()).clamp(0.0, 360.0)
}

#[allow(dead_code)]
pub(crate) fn worn_viewcone(world: &World, entity: Entity) -> Option<ConeHalves> {
    let cone = world.get::<Viewcone>(entity)?;
    let modifiers = worn_items(world, entity, GEAR).into_iter()
        .filter_map(|item| world.get::<ViewconeModifier>(item).map(|modifier| modifier.angle_modifier));
    Some(target_halves(angle_after_gear(cone.base_cone_angle, modifiers), world.get::<EyeHealth>(entity).copied()))
}

pub(super) fn install(world: &mut World) {
    world.register_data_component_as::<Viewcone>("Viewcone");
    world.register_data_component_as::<ViewconeModifier>("ViewconeModifier");
    world.register_net_serde::<Viewcone>();
    world.register_net_serde::<ViewconeModifier>();
}

#[cfg(test)]
mod tests;
