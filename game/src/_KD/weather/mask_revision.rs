//! Помечает погодную маску устаревшей при изменениях геометрии и крыш.
//! Источник: Content.Client/Weather/WeatherRenderMaskSystem.cs,
//! KingdomDream @ bb84097c31a1bab3c6d1712fb9aab865ca1e56c4.
//! Нет пока: отдельной ревизии на каждую карту, поддержки ручных масок Roof.

use astrocore_ecs::{ComponentInit, ComponentRemove, EventWorldExt, GameWorldExt, Update};
use astrocore_map::{AnchorStateChanged, MapGrid, MoveEvent, TileChanged};
use bevy_ecs::{
    component::Component, query::{Changed, Or}, resource::Resource,
    system::{Query, ResMut}, world::World,
};

use crate::ce::roof::IsRoof;
use super::cover::BlockWeather;

#[derive(Resource, Default)]
struct Revision(u64);

impl Revision {
    fn changed(&mut self) {
        self.0 = self.0.wrapping_add(1);
    }
}

#[cfg(feature = "client")]
pub(super) fn current(world: &World) -> u64 {
    world.get_resource::<Revision>().map_or(0, |revision| revision.0)
}

fn invalidate(world: &mut World) {
    world.resource_mut::<Revision>().changed();
}

fn track<C: Component>(world: &mut World) {
    world.subscribe::<C, ComponentInit>(|world, _, _| invalidate(world));
    world.subscribe::<C, ComponentRemove>(|world, _, _| invalidate(world));
    world.subscribe::<C, MoveEvent>(|world, _, _| invalidate(world));
    world.subscribe::<C, AnchorStateChanged>(|world, _, _| invalidate(world));
}

// Данные IsRoof могут измениться через применение сетевого состояния без события движения.
fn changed_roofs(
    changed: Query<(), Or<(Changed<IsRoof>, Changed<BlockWeather>)>>,
    mut revision: ResMut<Revision>,
) {
    if !changed.is_empty() {
        revision.changed();
    }
}

pub(super) fn install(world: &mut World) {
    world.init_resource::<Revision>();
    world.subscribe_broadcast::<TileChanged>(|world, _| invalidate(world));
    track::<MapGrid>(world);
    track::<IsRoof>(world);
    track::<BlockWeather>(world);
    world.add_game_systems(Update, changed_roofs);
}

#[cfg(test)]
mod tests;
