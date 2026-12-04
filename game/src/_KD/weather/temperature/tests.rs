//! Постепенное охлаждение и возврат к базе по KDWeatherTemperatureSystem.cs,
//! KingdomDream @ bb84097c31a1bab3c6d1712fb9aab865ca1e56c4.
//! Нет пока: проверки теплообмена тела и инвентаря в игровом цикле.

use super::*;

#[test]
fn cooling_follows_three_second_exponential_response() {
    let next = smooth(0.0, -5.0, TRANSITION);
    assert!((next - (-5.0 * (1.0 - (-1.0_f32).exp()))).abs() < 0.0001);
    assert!(next > -5.0 && next < 0.0);
}

#[test]
fn after_weather_cooling_returns_exactly_to_base() {
    let mut delta = -9.0;
    for _ in 0..200 {
        delta = smooth(delta, 0.0, INTERVAL);
    }
    assert_eq!(delta, 0.0);
}
