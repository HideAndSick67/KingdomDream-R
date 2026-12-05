//! Проверка KDModeSolutionSystem.cs, KingdomDream @ bb84097c31a1bab3c6d1712fb9aab865ca1e56c4.
use super::*;

#[test]
fn barrel_switches_direction_without_changing_named_solution() {
    let mut world = World::new();
    let uid = world.spawn(KDModeSolution { solution_name: "barrel".into(), ..Default::default() }).id();
    synchronize(&mut world, uid, true);
    assert_eq!(world.get::<RefillableSolution>(uid).unwrap().solution, "barrel");
    assert!(world.get::<DrainableSolution>(uid).is_none());
    toggle(&mut world, uid);
    assert_eq!(world.get::<DrainableSolution>(uid).unwrap().solution, "barrel");
    assert!(world.get::<RefillableSolution>(uid).is_none());
    toggle(&mut world, uid);
    assert_eq!(world.get::<RefillableSolution>(uid).unwrap().solution, "barrel");
    assert!(world.get::<DrainableSolution>(uid).is_none());
}
