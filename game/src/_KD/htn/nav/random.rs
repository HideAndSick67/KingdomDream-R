//! Content.Server/NPC/Pathfinding/PathfindingSystem{,.BFS}.cs, KingdomDream @
//! bb84097c31a1bab3c6d1712fb9aab865ca1e56c4. GetRandomPath раскрывает не больше
//! 40 узлов по стоимости, затем равновероятно выбирает найденного кандидата.
//! Здесь граф тайлов Astrocore того же этажа; нет порталов, дверей, вскрытия.

use std::{cmp::Reverse, collections::{BTreeMap, BinaryHeap}};

use astrocore_ecs::GameRng;
use astrocore_map::TileCoord;

use super::{Route, SearchError, search::{NEIGHBORS, offset}};

const EXPANSION_LIMIT: usize = 40;

pub(super) fn reachable(
    start: TileCoord, range: f32, rng: &mut GameRng,
    mut crosses: impl FnMut(TileCoord, TileCoord) -> bool,
) -> Result<(TileCoord, Route), SearchError> {
    if !range.is_finite() || range < 0.0 { return Err(SearchError::InvalidEndpoint); }
    let radius = f64::from(range);
    let mut discovered = BTreeMap::from([(start, (0_u64, start))]);
    let mut open = BinaryHeap::from([Reverse((0_u64, start))]);
    let mut expanded = 0;
    while let Some(Reverse((cost, current))) = open.pop() {
        if discovered[&current].0 != cost { continue; }
        if expanded >= EXPANSION_LIMIT { break; }
        expanded += 1;
        for (dx, dy) in NEIGHBORS {
            let Some(next) = offset(current, dx, dy) else { continue };
            let range_x = f64::from(next.x.abs_diff(start.x));
            let range_y = f64::from(next.y.abs_diff(start.y));
            if range_x.hypot(range_y) > radius { continue; }
            let diagonal = dx != 0 && dy != 0;
            let new_cost = cost + if diagonal { 14 } else { 10 };
            if discovered.get(&next).is_some_and(|entry| entry.0 <= new_cost) { continue; }
            if diagonal && (!crosses(current, TileCoord::new(next.x, current.y, start.z))
                || !crosses(current, TileCoord::new(current.x, next.y, start.z)))
            {
                continue;
            }
            if crosses(current, next) {
                discovered.insert(next, (new_cost, current));
                open.push(Reverse((new_cost, next)));
            }
        }
    }

    let n = rng.below(discovered.len() as u32) as usize;
    let (&goal, &(cost, _)) = discovered.iter().nth(n).expect("начальная клетка всегда есть");
    let mut steps = Vec::new();
    let mut cell = goal;
    while cell != start {
        steps.push(cell);
        cell = discovered[&cell].1;
    }
    steps.reverse();
    Ok((goal, Route { steps, cost }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unreachable_and_wrong_level_cells_are_not_picked() {
        let start = TileCoord::new(0, 0, -1);
        let mut rng = GameRng::seeded(9);
        let (end, route) = reachable(start, 7.0, &mut rng, |_, _| false).unwrap();
        assert_eq!(end, start);
        assert!(route.steps.is_empty());
        for _ in 0..20 {
            let (end, route) = reachable(start, 2.0, &mut rng, |_, to| to.x >= 0).unwrap();
            assert_eq!(end.z, -1);
            assert!(end.x >= 0 && f64::from(end.x).hypot(f64::from(end.y)) <= 2.0);
            assert!(route.steps.iter().all(|tile| tile.x >= 0));
        }
    }
}
