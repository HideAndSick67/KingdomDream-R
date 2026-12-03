//! Хранилище и чтение магических эссенций из Content.Shared/_KD/MagicEssence,
//! KingdomDream @ bb84097c31a1bab3c6d1712fb9aab865ca1e56c4.
//! Нет пока: притягивания частиц.

mod collector;
mod components;
mod scan;
mod splitter;

use bevy_ecs::world::World;

use crate::Side;

pub(super) fn install(world: &mut World, side: Side) {
    scan::install(world, side);
    collector::install(world, side);
    splitter::install(world, side);
}
