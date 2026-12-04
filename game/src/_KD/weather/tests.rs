//! Проверки серверного завершения погоды. Источник: SharedWeatherSystem.SetWeather,
//! Content.Shared/Weather/SharedWeatherSystem.cs, KingdomDream @ bb84097c31a1bab3c6d1712fb9aab865ca1e56c4.
//! Нет пока: проверки аудио/рендера и переключения с двух одновременных осадков.

use bevy_ecs::world::World;

use super::{FADE, NetworkWeather, fade_out};

#[test]
fn stops_future_weather_without_restarting_its_clock() {
    let mut world = World::new();
    let map = world.spawn(NetworkWeather {
        prototype: "CERain".into(),
        starts_at: 20.0,
        ends_at: 200.0,
    }).id();
    fade_out(&mut world, map, 80.0);
    let state = world.get::<NetworkWeather>(map).unwrap();
    assert_eq!(state.starts_at, 20.0);
    assert_eq!(state.ends_at, 80.0 + FADE);
    assert_eq!(state.strength(80.0), 1.0);
    assert_eq!(state.strength(80.0 + FADE / 2.0), 0.5);
}

#[test]
fn stopping_again_does_not_extend_weather_already_ending() {
    let mut world = World::new();
    let map = world.spawn(NetworkWeather {
        prototype: "CERain".into(),
        starts_at: 20.0,
        ends_at: 85.0,
    }).id();
    fade_out(&mut world, map, 80.0);
    assert_eq!(world.get::<NetworkWeather>(map).unwrap().ends_at, 85.0);
    let dry = world.spawn_empty().id();
    fade_out(&mut world, dry, 80.0);
    assert!(world.get::<NetworkWeather>(dry).is_none());
}
