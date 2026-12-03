//! Люки КД: Content.Server/_KD/FloorDoors и Content.Shared/_KD/FloorDoors,
//! KingdomDream @ bb84097c31a1bab3c6d1712fb9aab865ca1e56c4.
//! Нет пока: переходов, падения, видимости и слышимости через проём.

mod component;
mod policy;
mod system;
mod tiles;

pub(crate) use system::install;
