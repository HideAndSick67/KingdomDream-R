//! Проверка консервативного отсечения по чанкам маски осадков.
//! Источник: WeatherRenderMaskSystem.cs, KingdomDream @ bb84097c31a1bab3c6d1712fb9aab865ca1e56c4.
//! Нет пока: сравнения картинки клиента после отсечения.

use astrocore_math::{Angle, IVec2};

use super::{Bounds, Vec2, WorldTransform, chunk_window};

#[test]
fn viewport_and_z_are_converted_to_local_chunks() {
    let bounds = Bounds { min: IVec2::new(-17, -1), max: IVec2::new(15, 16) };
    let pose = WorldTransform { position: Vec2::ZERO, rotation: Angle(0.0), level: 1 };
    let (min, max) = chunk_window(pose, bounds, -2, 0.0);
    assert_eq!((min.x, min.y, min.z), (-2, -1, -2));
    assert_eq!((max.x, max.y, max.z), (0, 1, -2));
}

#[test]
fn all_four_corners_are_included_after_rotation() {
    let bounds = Bounds { min: IVec2::new(0, 0), max: IVec2::new(32, 16) };
    let pose = WorldTransform {
        position: Vec2::ZERO, rotation: Angle(std::f32::consts::FRAC_PI_4), level: 0,
    };
    let (min, max) = chunk_window(pose, bounds, 0, 0.0);
    assert_eq!((min.x, min.y), (0, -2));
    assert_eq!((max.x, max.y), (2, 0));
}
