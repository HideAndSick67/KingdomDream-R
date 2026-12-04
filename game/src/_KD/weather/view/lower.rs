//! Общие маски осадков для основного и нижнего проходов, по
//! Content.Client/Overlays/StencilOverlay.Weather.cs и WeatherRenderMaskSystem.cs,
//! KingdomDream @ bb84097c31a1bab3c6d1712fb9aab865ca1e56c4.
//! Нет пока: каскада более чем на один нижний этаж (ограничение прохода Engine).

use std::collections::BTreeSet;

use bevy::prelude::*;
use bevy_ecs::world::World;

use super::{REBUILD_AFTER, mask};

struct Geometry {
    mesh: Handle<Mesh>,
    z: i16,
    bounds: mask::Bounds,
    revision: u64,
    rebuild_at: f32,
}

pub(super) struct Context<'a> {
    pub world: &'a World,
    pub map: Entity,
    pub visible: mask::Bounds,
    pub outdoor: &'a BTreeSet<u16>,
    pub now: f32,
    pub revision: u64,
}

#[derive(Default)]
pub(super) struct Meshes {
    main: Option<Geometry>,
    lower: Option<Geometry>,
}

impl Meshes {
    pub(super) fn refresh(
        &mut self, assets: &mut Assets<Mesh>, input: &Context<'_>, z: i16, lower: Option<i16>,
    ) -> (Handle<Mesh>, Option<Handle<Mesh>>) {
        let main = sync(&mut self.main, assets, input, z);
        let lower = match lower {
            Some(z) => Some(sync(&mut self.lower, assets, input, z)),
            None => {
                self.lower = None;
                None
            }
        };
        (main, lower)
    }
}

fn sync(slot: &mut Option<Geometry>, assets: &mut Assets<Mesh>, input: &Context<'_>, z: i16) -> Handle<Mesh> {
    let build = |bounds| mask::mesh(input.world, input.map, z, bounds, input.outdoor);
    if let Some(geometry) = slot.as_mut() {
        if geometry.z != z || geometry.revision != input.revision
            || input.now >= geometry.rebuild_at || !geometry.bounds.contains(input.visible)
        {
            geometry.z = z;
            geometry.bounds = input.visible.expanded();
            geometry.revision = input.revision;
            geometry.rebuild_at = input.now + REBUILD_AFTER;
            let _ = assets.insert(&geometry.mesh, build(geometry.bounds));
        }
        return geometry.mesh.clone();
    }
    let bounds = input.visible.expanded();
    let mesh = assets.add(build(bounds));
    *slot = Some(Geometry {
        mesh: mesh.clone(), z, bounds, revision: input.revision, rebuild_at: input.now + REBUILD_AFTER,
    });
    mesh
}
