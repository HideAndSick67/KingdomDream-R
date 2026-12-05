//! Разделение взрывного урона КД и стандартного пути, KingdomDream @ bb84097c31a1bab3c6d1712fb9aab865ca1e56c4.

use super::*;
use super::super::{Wounds, health_damage::install_server};

#[test]
fn only_server_kd_targets_use_blast_path() {
    let mut world = World::new();
    let kd = world.spawn(Wounds::default()).id();
    let stock = world.spawn_empty().id();
    let damage = DamageSpecifier::default();
    assert!(!apply_blast_health(&mut world, kd, &damage));
    install_server(&mut world);
    assert!(!apply_blast_health(&mut world, stock, &damage));
    assert!(apply_blast_health(&mut world, kd, &damage));
    assert!(world.get::<Wounds>(kd).unwrap().zones.is_empty());
}
