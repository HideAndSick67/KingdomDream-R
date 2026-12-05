//! WaterStreamSystem.cs, KingdomDream @ bb84097c31a1bab3c6d1712fb9aab865ca1e56c4.
use super::*;
use astrocore_map::{EntityCoordinates, SpawnWorldExt};

#[test]
fn current_changes_only_nearby_bodies_on_its_own_floor() {
    let mut world = crate::testing::world_with(
        "- type: entity\n  id: Current\n  components:\n  - type: WaterStream\n    streamSpeed: 1.5\n    range: 0.3\n- type: entity\n  id: Thing\n  components:\n  - type: Physics\n    bodyType: Dynamic\n",
    );
    let grid = crate::testing::station(&mut world);
    let point = Vec2::new(1.5, 1.5);
    world.spawn_attached("Current", EntityCoordinates::on_level(grid, point, -1)).unwrap();
    let matching = world.spawn_attached("Thing", EntityCoordinates::on_level(grid, point, -1)).unwrap();
    let other = world.spawn_attached("Thing", EntityCoordinates::new(grid, point)).unwrap();
    let too_far = world.spawn_attached(
        "Thing", EntityCoordinates::on_level(grid, point + Vec2::new(0.31, 0.0), -1),
    ).unwrap();

    apply_streams(&mut world, 0.01);

    let velocity = |entity| world.get::<Physics>(entity).unwrap().linear_velocity;
    assert!((velocity(matching).y + 0.225).abs() < 0.0001);
    assert_eq!(velocity(other), Vec2::ZERO);
    assert_eq!(velocity(too_far), Vec2::ZERO);
}

#[test]
fn reference_flow_has_distinct_lying_and_standing_multipliers() {
    let data = WaterStream::default();
    assert_eq!(data.target_speed(None), 1.0);
    assert_eq!(data.target_speed(Some(true)), 0.5);
    assert_eq!(data.target_speed(Some(false)), 1.0);
    assert!(direction(Angle(std::f32::consts::FRAC_PI_2), Angle::ZERO).distance(Vec2::new(-1.0, 0.0)) < 0.0001);
}
