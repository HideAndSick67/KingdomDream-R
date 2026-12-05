//! Границы радиуса, изоляция этажей и интервалы исходного импульса.

use astrocore_map::MapId;
use astrocore_math::Vec2;

use super::*;

#[test]
fn pulse_uses_a_circle_on_one_map_and_one_deck() {
    let pos = MapCoordinates::on_level(MapId(1), Vec2::ZERO, -1);
    let close = MapCoordinates::on_level(MapId(1), Vec2::new(0.2, 0.0), -1);
    let diagonal = MapCoordinates::on_level(MapId(1), Vec2::new(0.25, 0.25), -1);
    let other_floor = MapCoordinates::on_level(MapId(1), Vec2::ZERO, 0);
    let other_map = MapCoordinates::on_level(MapId(2), Vec2::ZERO, -1);
    assert!(in_range(pos, close, 0.3));
    for outside in [diagonal, other_floor, other_map] {
        assert!(!in_range(pos, outside, 0.3));
    }
}

#[test]
fn first_pulse_is_immediate_and_overdue_ticks_do_not_queue() {
    let mut pulse = KDPeriodicIgnite::default();
    let start = Duration::from_secs(11);
    pulse.next_ignition = pulse.next_tick(start).unwrap();
    assert_eq!(pulse.next_ignition, Duration::from_secs(14));
    assert_eq!(pulse.next_tick(Duration::from_secs(13)), None);
    assert_eq!(pulse.next_tick(Duration::from_secs(20)), Some(Duration::from_secs(23)));
}
