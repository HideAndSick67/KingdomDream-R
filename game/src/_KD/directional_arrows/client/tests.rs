//! DirectionalArrowIndicatorSystem.cs, KingdomDream @ bb84097c31a1bab3c6d1712fb9aab865ca1e56c4.
use super::*;

#[test]
fn rotated_water_arrow_uses_the_flow_direction_and_original_offset() {
    let angle = Angle(std::f32::consts::FRAC_PI_2);
    let (at, arrow) = arrow_pose(&Arrow::default(), Vec2::ZERO, angle, angle, true);
    assert!(at.distance(Vec2::new(-EDGE, 0.0)) < 0.0001);
    assert_eq!(arrow, Angle(-angle.0));
}
