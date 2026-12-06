//! Системы _CE из KingdomDream @ bb84097c31a1bab3c6d1712fb9aab865ca1e56c4.
//! Нет пока: полный набор игровых систем и интерфейсов _CE.

pub(crate) mod auto_tile_placement;
pub(crate) mod conveyor;
pub(crate) mod day_cycle;
pub(crate) mod door_popup;
pub(crate) mod hug_interaction;
pub(crate) mod currency;
pub(crate) mod salary;
pub(crate) mod satiation;
pub(crate) mod slicing;
pub(crate) mod iron_gate_repair;
pub(crate) mod drill;
pub(crate) mod funnel;
mod farming;
pub(crate) mod item_speed;
pub(crate) mod roof;
pub(crate) mod lock_key;
pub(crate) mod magic_energy;
pub(crate) mod multi_handed_item;
pub(crate) mod ore_vein;
pub(crate) mod skill_points;
pub(crate) mod speed_modify_status_effect;
pub(crate) mod status_spell;
pub(crate) mod thief;
pub mod z_levels;
pub(crate) mod z_mapping;

pub(crate) fn install_farming(world: &mut bevy_ecs::world::World, side: crate::Side) {
    roof::install(world);
    farming::install(world, side);
}
pub(crate) mod recycler;
pub(crate) mod charger;
pub(crate) mod power_feedback;
pub(crate) mod entity_heater;
pub(crate) mod transfer_glove;
pub(crate) mod power_pipe;
pub(crate) mod energy_leak;
pub(crate) mod smes_display;
pub(crate) mod radiation_energy;
pub(crate) mod irradiate_on_destroy;
pub(crate) mod spark_flicker;
