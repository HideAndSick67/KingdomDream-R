//! PathfindingSystem.AStar.cs, PathFlags.cs, KingdomDream @
//! bb84097c31a1bab3c6d1712fb9aab865ca1e56c4. Здесь A* по тайлам Astrocore, не navmesh Robust.
//! Только пеший маршрут внутри одного грида и этажа. Нет дверного доступа, разрушения,
//! лазания, межгридовых порталов и движения за рассчитанной точкой.

mod random;
mod search;
mod world;

pub use search::{Options, Route, SearchError, search};
pub use world::route_for_actor;
pub(super) use world::random_route;
