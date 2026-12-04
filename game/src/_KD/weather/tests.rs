//! Проверки смены осадков по Content.Shared/Weather/SharedWeatherSystem.cs,
//! KingdomDream @ bb84097c31a1bab3c6d1712fb9aab865ca1e56c4.
//! Нет пока: интеграционной проверки композиции звука и картинки клиента.

use bevy_ecs::{entity::Entity, world::World};

use super::{FADE, NetworkWeather, fade_out, set_weather};

fn weather(world: &World, map: Entity) -> &NetworkWeather {
    world.get::<NetworkWeather>(map).unwrap()
}

#[test]
fn fade_shortens_only_live_long_weather() {
    let mut world = World::new();
    let map = world.spawn_empty().id();
    set_weather(&mut world, map, "CERain".into(), 20.0, Some(200.0));
    fade_out(&mut world, map, 80.0);
    fade_out(&mut world, map, 84.0);
    let phase = &weather(&world, map).phases[0];
    assert_eq!(phase.starts_at, 20.0);
    assert_eq!(phase.ends_at, Some(80.0 + FADE));
    assert_eq!(phase.strength(80.0 + FADE / 2.0), 0.5);
    let dry = world.spawn_empty().id();
    fade_out(&mut world, dry, 80.0);
    assert!(world.get::<NetworkWeather>(dry).is_none());
}

#[test]
fn new_weather_fades_in_while_the_previous_phase_fades_out() {
    let mut world = World::new();
    let map = world.spawn_empty().id();
    set_weather(&mut world, map, "CERain".into(), 10.0, None);
    set_weather(&mut world, map, "CESnowHeavy".into(), 100.0, None);
    let state = weather(&world, map);
    let middle: Vec<_> = state.active(100.0 + FADE / 2.0)
        .map(|phase| (phase.prototype.as_str(), phase.strength(100.0 + FADE / 2.0))).collect();
    assert_eq!(middle, [("CERain", 0.5), ("CESnowHeavy", 0.5)]);
    assert_eq!(state.active(100.0 + FADE).next().unwrap().prototype, "CESnowHeavy");
}

#[test]
fn selecting_the_same_weather_does_not_restart_startup() {
    let mut world = World::new();
    let map = world.spawn_empty().id();
    set_weather(&mut world, map, "CERain".into(), 10.0, None);
    fade_out(&mut world, map, 100.0);
    set_weather(&mut world, map, "CERain".into(), 105.0, None);
    let state = weather(&world, map);
    assert_eq!(state.phases.len(), 1);
    assert_eq!(state.phases[0].starts_at, 10.0);
    assert_eq!(state.phases[0].ends_at, None);
    assert_eq!(state.phases[0].strength(1000.0), 1.0);
}
