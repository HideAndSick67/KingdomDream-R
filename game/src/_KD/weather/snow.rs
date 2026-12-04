//! Снежные декали из Content.Server/Weather/WeatherSystem.cs (ApplyEffect),
//! KingdomDream @ bb84097c31a1bab3c6d1712fb9aab865ca1e56c4.
//! Нет пока: декалей на ненулевом локальном этаже одного грида. У этажей Vicho гриды отдельные.

use astrocore_map::TileRef;
use astrocore_math::Vec2;
use astrocore_prototypes::Prototypes;
use bevy_ecs::world::World;

use crate::decals::{Decal, GridDecals};
use crate::random::GameRandom;

pub(super) fn apply(
    world: &mut World, tiles: &[TileRef], options: &[String],
    z_index: i32, cleanable: bool, rng: &mut GameRandom,
) {
    if options.is_empty() { return; }
    for &tile in tiles {
        if tile.coord.z != 0 {
            continue;
        }
        let id = &options[rng.range(0, options.len() as i32) as usize];
        if !world.get_resource::<Prototypes>().is_some_and(|prototypes| {
            prototypes.resolved_node("decal", id).is_some()
        }) {
            continue;
        }
        let decal = Decal {
            coordinates: Vec2::new(tile.coord.x as f32, tile.coord.y as f32),
            id: id.clone(),
            color: None,
            angle: 0.0,
            z_index,
            cleanable,
        };
        if let Some(mut decals) = world.get_mut::<GridDecals>(tile.grid) {
            decals.add(decal);
        } else {
            let mut decals = GridDecals::default();
            decals.add(decal);
            world.entity_mut(tile.grid).insert(decals);
        }
    }
}
