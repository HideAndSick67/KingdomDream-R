//! Изолированные модули переноса KingdomDream. Карта и происхождение описаны в levels.
//! Нет пока: подключение остальных механик КД.
pub(crate) mod levels;
mod floor_hatch;

mod aperture_audio;

pub(crate) fn install(world: &mut bevy_ecs::world::World, side: crate::Side) {
    floor_hatch::install(world, side);
    aperture_audio::install(world, side);
}
