//! Поиск пути с ограничением числа раскрытых клеток и фиксированным порядком соседей.

use std::{cmp::Reverse, collections::{BinaryHeap, HashMap}};

use astrocore_map::TileCoord;

#[derive(Clone, Copy, Debug)]
pub struct Options {
    pub node_budget: usize,
    /// Радиус остановки от центра клетки цели, в тайлах.
    pub arrival_radius: f32,
}

impl Default for Options {
    fn default() -> Self {
        Self { node_budget: 512, arrival_radius: 0.0 }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Route {
    /// От первого шага после старта до последней клетки, включительно.
    pub steps: Vec<TileCoord>,
    /// Длина в условных единицах: 10 за прямой шаг, 14 за диагональный.
    pub cost: u64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SearchError {
    InvalidEndpoint,
    DifferentLevel,
    BudgetExhausted,
    Unreachable,
}

pub(super) const NEIGHBORS: [(i32, i32); 8] = [
    (1, 0), (0, 1), (-1, 0), (0, -1), (1, 1), (-1, 1), (-1, -1), (1, -1),
];

pub(super) fn offset(cell: TileCoord, x: i32, y: i32) -> Option<TileCoord> {
    Some(TileCoord::new(cell.x.checked_add(x)?, cell.y.checked_add(y)?, cell.z))
}

fn dist(a: TileCoord, b: TileCoord) -> (u64, u64) {
    (u64::from(a.x.abs_diff(b.x)), u64::from(a.y.abs_diff(b.y)))
}

fn heuristic(a: TileCoord, b: TileCoord, slack: u64) -> u64 {
    let (dx, dy) = dist(a, b);
    (10 * dx.max(dy) + 4 * dx.min(dy)).saturating_sub(slack)
}

pub fn search(
    start: TileCoord,
    goal: TileCoord,
    options: Options,
    mut crosses: impl FnMut(TileCoord, TileCoord) -> bool,
) -> Result<Route, SearchError> {
    if start.z != goal.z {
        return Err(SearchError::DifferentLevel);
    }
    let radius = f64::from(options.arrival_radius);
    if !radius.is_finite() || radius < 0.0 {
        return Err(SearchError::InvalidEndpoint);
    }
    let slack = (radius * 15.0).ceil() as u64;
    let arrived = |cell| {
        let (x, y) = dist(cell, goal);
        (x as f64).hypot(y as f64) <= radius
    };
    // Очередь хранит координаты для стабильного выбора при равной оценке.
    let mut open = BinaryHeap::from([Reverse((heuristic(start, goal, slack), 0, start.x, start.y))]);
    let mut parents = HashMap::from([(start, (0_u64, start))]);
    let mut left = options.node_budget.min(4096);
    while let Some(Reverse((_, cost, x, y))) = open.pop() {
        let current = TileCoord::new(x, y, start.z);
        if parents.get(&current).is_none_or(|(best, _)| *best != cost) {
            continue;
        }
        if arrived(current) {
            let mut steps = Vec::new();
            let mut cell = current;
            while cell != start {
                steps.push(cell);
                cell = parents[&cell].1;
            }
            steps.reverse();
            return Ok(Route { steps, cost });
        }
        if left == 0 {
            return Err(SearchError::BudgetExhausted);
        }
        left -= 1;
        for (dx, dy) in NEIGHBORS {
            let Some(next) = offset(current, dx, dy) else { continue };
            let diagonal = dx != 0 && dy != 0;
            let new_cost = cost + if diagonal { 14 } else { 10 };
            if parents.get(&next).is_some_and(|(best, _)| *best <= new_cost) {
                continue;
            }
            // По диагонали нельзя срезать угол между тайлами, закрытыми сбоку.
            if diagonal {
                let side_x = TileCoord::new(next.x, current.y, start.z);
                let side_y = TileCoord::new(current.x, next.y, start.z);
                if !crosses(current, side_x) || !crosses(current, side_y) {
                    continue;
                }
            }
            if crosses(current, next) {
                parents.insert(next, (new_cost, current));
                open.push(Reverse((new_cost + heuristic(next, goal, slack), new_cost, next.x, next.y)));
            }
        }
    }
    Err(SearchError::Unreachable)
}

#[cfg(test)]
mod tests;
