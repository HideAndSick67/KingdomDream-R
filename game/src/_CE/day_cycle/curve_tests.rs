//! Контракт параметров светового цикла Vicho @ bb84097c31a1bab3c6d1712fb9aab865ca1e56c4.

use super::{Color, Cycle};
use astrocore_data::{from_node, parse_yaml};

#[test]
fn reads_vicho_overrides_and_stretches_the_day_part() {
    let yaml = "offset: 100\nduration: 1800\ndayDurationMultiplier: 2\nnightDurationMultiplier: 1\n";
    let cycle: Cycle = from_node(&parse_yaml(yaml).unwrap()).unwrap();
    assert!((cycle.phase(1100.0) - 900.0).abs() < 0.001);
    assert!((cycle.phase(1700.0)).abs() < 0.001);
    let base = Color::from_hex("#75e3ff").unwrap();
    assert_eq!(cycle.color_at(base, 0.0), cycle.color_at(base, 1800.0));
    assert!(cycle.color_at(base, 1100.0).g > cycle.color_at(base, 1700.0).g);
}

#[test]
fn disabled_cycle_keeps_map_color() {
    let cycle = Cycle { enabled: false, ..Default::default() };
    let base = Color::from_hex("#75e3ff").unwrap();
    assert_eq!(cycle.color_at(base, 0.0), base);
}
