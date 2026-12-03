//! Юнит-тесты модуля levels для переноса КД.

use super::*;
use std::collections::BTreeMap;

fn map(id: &str) -> GameMap {
    GameMap {
        id: id.into(),
        map_name: id.into(),
        map_path: String::new(),
        min_players: 0,
        max_players: 0,
        fallback: false,
        job_weights: None,
        stations: BTreeMap::new(),
    }
}

#[test]
fn saltern_stays_on_the_normal_loading_path() {
    assert!(first_pair(&map("Saltern")).unwrap().is_none());
}

#[test]
fn vicho_selects_minus_one_by_list_order_not_filename() {
    let mut map = map("Vicho");
    let node = astrocore_data::parse_yaml(
        "type: CEStationZLevels\nmapsBelow: [/Deep.yml, /Nearest.yml]\nmapsAbove: [/Upper.yml]",
    )
    .unwrap();
    map.stations.insert(
        "Vicho".into(),
        crate::stations::StationConfig {
            station_proto: "Station".into(),
            components: vec![node],
        },
    );
    let pair = first_pair(&map).unwrap().unwrap();
    assert_eq!(
        (pair.station.as_str(), pair.below.as_str()),
        ("Vicho", "Nearest.yml")
    );
    assert_eq!(
        ordered(vec!["Deep".into(), "Nearest".into()], vec!["Upper".into()]).unwrap(),
        vec![
            (-2, "Deep".into()),
            (-1, "Nearest".into()),
            (1, "Upper".into())
        ]
    );
}
