//! Юнит-тесты модуля levels для переноса КД.

use crate::kd::levels_plan::{for_map, ordered};
use crate::stations::GameMap;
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
    assert!(for_map(&map("Saltern")).unwrap().is_none());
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
    let plan = for_map(&map).unwrap().unwrap();
    let below = &plan.files.iter().find(|(z, _)| *z == -1).unwrap().1;
    assert_eq!(
        (plan.station.as_str(), below.as_str()),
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


#[test]
fn loads_every_original_vicho_floor_except_the_base_file() {
    let mut map = map("Vicho");
    map.stations.insert(
        "Vicho".into(),
        crate::stations::StationConfig {
            station_proto: "Station".into(),
            components: vec![astrocore_data::parse_yaml(
                "type: CEStationZLevels\nmapsBelow: [/Vicho-1.yml]\nmapsAbove: [/Vicho1.yml, /Vicho2.yml, /Vicho3.yml]"
            ).unwrap()],
        },
    );
    assert_eq!(
        for_map(&map).unwrap().unwrap().files,
        vec![
            (-1, "Vicho-1.yml".into()),
            (1, "Vicho1.yml".into()),
            (2, "Vicho2.yml".into()),
            (3, "Vicho3.yml".into()),
        ]
    );
}
