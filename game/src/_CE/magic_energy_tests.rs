use crate::{battery::{change_charge, change_charge_with_safety}, damage::DamageableWorldExt,
    testing::{spawn_at, station, world_with}};

#[test]
fn damage_uses_only_the_excess_or_deficit_and_safe_skips_both() {
    let mut world = world_with(r#"
- type: entity
  id: Reactor
  components:
  - type: Damageable
  - type: Battery
    maxCharge: 10
    startingCharge: 5
  - type: CEEnergyOverchargeDamage
    damage:
      types:
        Blunt: 2
  - type: CEEnergyDeficitDamage
    damage:
      types:
        Blunt: 2
"#);
    let grid = station(&mut world);
    let obj = spawn_at(&mut world, "Reactor", grid, 2, 2);
    assert_eq!(change_charge(&mut world, obj, 8.0), 5.0);
    assert_eq!(world.total_damage(obj).to_string(), "6");
    assert_eq!(change_charge_with_safety(&mut world, obj, 20.0, true), 0.0);
    assert_eq!(change_charge(&mut world, obj, -12.0), -10.0);
    assert_eq!(world.total_damage(obj).to_string(), "10");
    assert_eq!(change_charge_with_safety(&mut world, obj, -9.0, true), 0.0);
    assert_eq!(world.total_damage(obj).to_string(), "10");
}
