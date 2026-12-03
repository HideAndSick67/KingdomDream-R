//! Переходы этажей из Content.Shared/_CE/ZLevels/Core, KingdomDream
//! @ bb84097c31a1bab3c6d1712fb9aab865ca1e56c4.
//! Нет пока: представления соседних этажей и взаимодействия через них.

mod components;
mod ground;
pub mod movement;
pub mod network;

pub(crate) use movement::install;
