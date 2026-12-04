//! Нижний слой осадков в проходе Engine: вне проёмов камера его не композитит.
//! Источник: Content.Client/Overlays/StencilOverlay.Weather.cs и маски KD,
//! KingdomDream @ bb84097c31a1bab3c6d1712fb9aab865ca1e56c4.
//! Нет пока: каскада более чем на один нижний этаж (ограничение прохода Engine).

use std::collections::BTreeSet;

use astrocore_client::APERTURE_LOWER_RENDER_LAYER;
use bevy::camera::visibility::RenderLayers;
use bevy::prelude::*;
use bevy_ecs::world::World;

use super::{DEPTH, REBUILD_AFTER, RainMaterial, mask};

pub(super) struct Pass {
    entity: Entity,
    mesh: Handle<Mesh>,
    z: i16,
    bounds: mask::Bounds,
    revision: u64,
    rebuild_at: f32,
}

pub(super) struct Selection<'a> {
    pub world: &'a World,
    pub map: Entity,
    pub z: i16,
    pub visible: mask::Bounds,
    pub outdoor: &'a BTreeSet<u16>,
    pub now: f32,
    pub revision: u64,
}

pub(super) fn clear(slot: &mut Option<Pass>, commands: &mut Commands) {
    if let Some(previous) = slot.take() {
        commands.entity(previous.entity).despawn();
    }
}

pub(super) fn sync(
    slot: &mut Option<Pass>,
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    material: &Handle<RainMaterial>,
    selection: Option<Selection<'_>>,
) {
    let Some(Selection { world, map, z, visible, outdoor, now, revision }) = selection else {
        clear(slot, commands);
        return;
    };
    if let Some(pass) = slot.as_mut()
        && pass.z == z
    {
        if pass.revision != revision || now >= pass.rebuild_at || !pass.bounds.contains(visible) {
            pass.bounds = visible.expanded();
            pass.revision = revision;
            pass.rebuild_at = now + REBUILD_AFTER;
            let _ = meshes.insert(&pass.mesh, mask::mesh(world, map, z, pass.bounds, outdoor));
        }
        return;
    }
    clear(slot, commands);
    let bounds = visible.expanded();
    let mesh = meshes.add(mask::mesh(world, map, z, bounds, outdoor));
    let entity = commands.spawn((
        Mesh2d(mesh.clone()),
        MeshMaterial2d(material.clone()),
        Transform::from_xyz(0.0, 0.0, DEPTH),
        RenderLayers::layer(APERTURE_LOWER_RENDER_LAYER),
    )).id();
    *slot = Some(Pass { entity, mesh, z, bounds, revision, rebuild_at: now + REBUILD_AFTER });
}
