//! Глубокая вода: 2.5 удушья за тик, соседние источники не складываются.

use super::*;
use crate::{fixed_point::FixedPoint2, testing::{spawn_at, station, world_with}};

#[test]
fn uses_first_contact_and_applies_once_per_second() {
    let mut world = world_with("
- type: damageType
  id: Asphyxiation
  name: damage-type-asphyxiation
- type: entity
  id: Water
  components:
  - type: KDDamageContacts
    damage:
      types:
        Asphyxiation: 2.5
- type: entity
  id: Victim
  components:
  - type: Damageable
  - type: Injurable
");
    let grid = station(&mut world);
    let a = spawn_at(&mut world, "Water", grid, 1, 1);
    let b = spawn_at(&mut world, "Water", grid, 1, 2);
    let victim = spawn_at(&mut world, "Victim", grid, 1, 1);

    enter(&mut world, a, victim);
    enter(&mut world, b, victim);
    update_at(&mut world, Duration::ZERO);
    update_at(&mut world, Duration::from_millis(999));
    assert_eq!(world.total_damage(victim), FixedPoint2::from_f32(2.5));
    update_at(&mut world, Duration::from_secs(1));
    assert_eq!(world.total_damage(victim), FixedPoint2::new(5));
}
