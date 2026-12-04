//! Проверки ограничения дальнего звука исходной картой и её аналогом в Astrocore.

use astrocore_map::{MapCoordinates, MapId};
use astrocore_math::Vec2;

use super::in_range;

#[test]
fn distant_track_stays_on_its_map_and_floor() {
    let at = |map, x, z| MapCoordinates::on_level(MapId(map), Vec2::new(x, 0.0), z);
    let source = at(1, 0.0, -1);
    assert!(in_range(source, at(1, 50.0, -1), 50.0));
    assert!(!in_range(source, at(1, 50.1, -1), 50.0));
    assert!(!in_range(source, at(1, 0.0, 0), 50.0));
    assert!(!in_range(source, at(2, 0.0, -1), 50.0));
}
