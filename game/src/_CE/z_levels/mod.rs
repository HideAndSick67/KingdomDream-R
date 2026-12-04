//! Переходы этажей из Content.Shared/_CE/ZLevels/Core, KingdomDream
//! @ bb84097c31a1bab3c6d1712fb9aab865ca1e56c4.
//! Нет пока: представления соседних этажей и взаимодействия через них.

pub(crate) mod air_caught;
pub mod chasm;
mod components;
pub mod flight;
mod flight_battery;
mod flight_control;
mod flight_trail;
mod ghost_mover;
mod ground;
pub mod landing;
pub(crate) mod look_down;
pub mod movement;
pub mod network;
mod pulling;
mod safe_fall;
mod vehicle;
mod view_rules;
mod viewer;

pub(crate) fn install(world: &mut bevy_ecs::world::World, side: crate::Side) {
    air_caught::install(world, side);
    flight::install(world, side);
    flight_battery::install(world, side);
    flight_control::install(world, side);
    flight_trail::install(world, side);
    ghost_mover::install(world, side);
    vehicle::install(world, side);
    viewer::install(world, side);
    look_down::install(world, side);
    movement::install(world, side);
    landing::install(world, side);
    chasm::install(world, side);
    safe_fall::install(world, side);
    pulling::install(world, side);
}
