//! Изолированные модули переноса KingdomDream. Карта и происхождение описаны в levels.
//! Нет пока: подключение остальных механик КД.
pub(crate) mod levels;
mod levels_plan;
pub(crate) mod resource_paths;
mod expendable_light;
mod far_sound;
mod floor_hatch;
mod ground_despawn;
mod heat_sources;
pub(crate) mod solution_heat;
mod mining_tool;
mod split_log;
mod shearing;
pub(crate) mod player_placed_tiles;
mod skill_tome;
mod held_regeneration;
mod enchantments;
mod magic_essence;
pub(crate) mod region_exit;
pub(crate) mod location_trigger;
mod mode_solution;
mod fermentation;
mod water_stream;
pub(crate) mod compass;
mod rope_stake;
mod firepit;
mod directional_arrows;
mod jump_emotes;

mod aperture_ambience;
mod aperture_audio;
mod aperture_speech;
mod aperture_light;
pub(crate) mod weather;

pub(crate) fn install(world: &mut bevy_ecs::world::World, side: crate::Side) {
    expendable_light::install(world, side);
    far_sound::install(world, side);
    floor_hatch::install(world, side);
    ground_despawn::install(world, side);
    heat_sources::install(world, side);
    solution_heat::install(world, side);
    mining_tool::install(world, side);
    split_log::install(world, side);
    shearing::install(world, side);
    player_placed_tiles::install(world);
    crate::ce::skill_points::install(world);
    skill_tome::install(world, side);
    held_regeneration::install(world, side);
    enchantments::install(world, side);
    magic_essence::install(world, side);
    region_exit::install(world, side);
    location_trigger::install(world, side);
    mode_solution::install(world, side);
    fermentation::install(world, side);
    water_stream::install(world, side);
    compass::install(world, side);
    rope_stake::install(world, side);
    firepit::install(world, side);
    directional_arrows::install(world, side);
    jump_emotes::install(world, side);
    aperture_audio::install(world, side);
    aperture_speech::install(world, side);
    aperture_ambience::install(world, side);
    aperture_light::install(world, side);
    weather::install(world, side);
}
