//! Проверки алгоритма без запуска карты: обход угла, этаж и предел работы.

use super::*;

#[test]
fn walks_around_a_blocked_cardinal_neighbor() {
    let at = |x, y| TileCoord::new(x, y, -1);
    let route = search(at(0, 0), at(1, 1), Options::default(), |_, b| b != at(1, 0)).unwrap();
    assert_eq!(route.steps, [at(0, 1), at(1, 1)]);
    assert_eq!(route.cost, 20);
}

#[test]
fn does_not_invent_a_route_between_floors() {
    let result = search(TileCoord::new(0, 0, 0), TileCoord::new(0, 0, -1), Options::default(), |_, _| true);
    assert_eq!(result, Err(SearchError::DifferentLevel));
}

#[test]
fn reports_budget_and_can_stop_within_radius() {
    let start = TileCoord::new(0, 0, 0);
    let goal = TileCoord::new(5, 0, 0);
    assert_eq!(search(start, goal, Options { node_budget: 1, arrival_radius: 0.0 }, |_, _| true),
        Err(SearchError::BudgetExhausted));
    let route = search(start, goal, Options { arrival_radius: 2.0, ..Options::default() }, |_, _| true).unwrap();
    assert_eq!(route.steps.last(), Some(&TileCoord::new(3, 0, 0)));
    assert_eq!(route.cost, 30);
}
