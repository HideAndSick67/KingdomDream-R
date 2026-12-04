//! Формат и изоляция профилей. Источник: MapAtmosphere в Vicho,
//! KingdomDream @ bb84097c31a1bab3c6d1712fb9aab865ca1e56c4.
//! Нет пока: проверки обмена в полном цикле атмосферы.

use astrocore_data::parse_yaml;

use super::*;

#[test]
fn vicho_decodes_as_air_not_space_and_the_mixture_stays_immutable() {
    let mut world = World::new();
    let map = world.spawn_empty().id();
    let data = parse_yaml(
        "type: MapAtmosphere\nspace: False\nmixture:\n  volume: 2500\n  temperature: 293.15\n  moles:\n    Oxygen: 21.824879\n    Nitrogen: 82.10312\n",
    ).unwrap();
    let layer = decode(&data, map).unwrap();
    assert!(!layer.space);
    assert!(layer.mixture.immutable);
    assert_eq!(layer.mixture.temperature(), 293.15);
    assert!((layer.mixture.total_moles() - 103.928).abs() < 0.001);
}

#[test]
fn a_map_without_authored_air_keeps_its_vacuum_and_levels_do_not_inherit() {
    let mut world = World::new();
    let map = world.spawn_empty().id();
    let saltern = world.spawn_empty().id();
    let node = parse_yaml("space: false\nmixture: {temperature: 280, volume: 2500}\n").unwrap();
    let layer = decode(&node, map).unwrap();
    world.entity_mut(map).insert(MapAir(BTreeMap::from([(-1, layer)])));
    assert_eq!(layer_at(&world, map, -1).unwrap().mixture.temperature(), 280.0);
    assert!(layer_at(&world, map, 0).is_none());
    assert!(layer_at(&world, saltern, -1).is_none());
    let (vacuum, space) = sample(&world, saltern, 0);
    assert!(space);
    assert_eq!(vacuum.total_moles(), 0.0);
}
