//! Анимированный слой осадков на основном визуальном этаже. Источник:
//! Content.Client/Overlays/StencilOverlay.Weather.cs, KingdomDream
//! @ bb84097c31a1bab3c6d1712fb9aab865ca1e56c4.
//! Нет пока: ручных масок Roof на гриде и более одного вложенного визуального этажа.

mod lower;
mod mask;

use std::collections::BTreeSet;

use astrocore_client::{ApertureComposition, Eye, Game, GameResources, StateTexture, Textures, WorldCamera};
use astrocore_data::DataNode;
use astrocore_ecs::GameTime;
use astrocore_map::{active_lower_view, active_upper_level};
use astrocore_net::{ClientNet, ClientStatus};
use astrocore_prototypes::Prototypes;
use bevy::asset::{AssetPath, embedded_asset, embedded_path};
use bevy::prelude::*;
use bevy::shader::ShaderRef;
use bevy::sprite_render::{AlphaMode2d, Material2d, Material2dPlugin};
use bevy::render::render_resource::AsBindGroup;
use bevy::window::PrimaryWindow;

use crate::game_ticker::ClientLobby;
use super::{NetworkWeather, cover, mask_revision};
use mask::Bounds;

const DEPTH: f32 = 960.0;
const REBUILD_AFTER: f32 = 0.25;

#[derive(Asset, TypePath, AsBindGroup, Debug, Clone)]
struct RainMaterial {
    #[texture(0)]
    #[sampler(1)]
    atlas: Handle<Image>,
    #[uniform(2)]
    frame: Vec4,
    #[uniform(3)]
    alpha: Vec4,
}

impl Material2d for RainMaterial {
    fn fragment_shader() -> ShaderRef {
        ShaderRef::Path(AssetPath::from_path_buf(embedded_path!("view/precipitation.wesl")).with_source("embedded"))
    }

    fn alpha_mode(&self) -> AlphaMode2d {
        AlphaMode2d::Blend
    }
}

pub struct WeatherViewPlugin;

impl Plugin for WeatherViewPlugin {
    fn build(&self, app: &mut App) {
        embedded_asset!(app, "view/precipitation.wesl");
        app.add_plugins(Material2dPlugin::<RainMaterial>::default())
            .init_resource::<Overlay>()
            .add_systems(PostUpdate, update);
    }
}

struct Layer {
    entity: Entity,
    map: Entity,
    level: i16,
    prototype: String,
    texture: StateTexture,
    mesh: Handle<Mesh>,
    material: Handle<RainMaterial>,
    bounds: Bounds,
    rebuild_at: f32,
    revision: u64,
    lower: Option<lower::Pass>,
}

impl Layer {
    fn despawn(mut self, commands: &mut Commands) {
        commands.entity(self.entity).despawn();
        lower::clear(&mut self.lower, commands);
    }
}

#[derive(Resource, Default)]
struct Overlay {
    layer: Option<Layer>,
    outdoor: Option<BTreeSet<u16>>,
}

fn source<'a>(world: &'a bevy_ecs::world::World, eye: &Eye) -> Option<(Entity, i16, &'a NetworkWeather)> {
    if world.get_resource::<ClientLobby>().is_some_and(|value| value.in_lobby) {
        return None;
    }
    let net = world.get_resource::<ClientNet>()?;
    if !matches!(net.status, ClientStatus::Connected) {
        return None;
    }
    let listener = net.attached?;
    let map = eye.map?;
    let weather = world.get::<NetworkWeather>(map)?;
    let level = active_upper_level(world, listener, map, eye.level, eye.position)
        .or_else(|| active_lower_view(world, listener, map, eye.level, eye.position).map(|(z, _)| z))
        .unwrap_or(eye.level);
    Some((map, level, weather))
}

fn original_texture(
    world: &bevy_ecs::world::World,
    id: &str,
    resources: &GameResources,
    textures: &mut Textures,
    images: &mut Assets<Image>,
    layouts: &mut Assets<TextureAtlasLayout>,
) -> Option<StateTexture> {
    let sprite = world.get_resource::<Prototypes>()?.resolved_node("weather", id)?.get("sprite")?;
    let path = sprite.get("sprite")?.as_str()?.trim_start_matches('/');
    let state = sprite.get("state").and_then(DataNode::as_str)?;
    textures.state(&resources.0, images, layouts, path, state)
}

#[allow(clippy::too_many_arguments)]
fn update(
    mut commands: Commands,
    game: Res<Game>,
    eye: Res<Eye>,
    aperture: Option<Res<ApertureComposition>>,
    time: Res<Time<Real>>,
    window: Option<Single<&Window, With<PrimaryWindow>>>,
    camera: Single<&Transform, With<WorldCamera>>,
    resources: Res<GameResources>,
    mut textures: ResMut<Textures>,
    mut images: ResMut<Assets<Image>>,
    mut layouts: ResMut<Assets<TextureAtlasLayout>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<RainMaterial>>,
    mut state: ResMut<Overlay>,
) {
    let world = &game.0;
    let clock = world.resource::<GameTime>().cur_time().as_secs_f64();
    let active = source(world, &eye).filter(|(_, _, weather)| weather.active_at(clock));
    let (Some((map, level, weather)), Some(window)) = (active, window) else {
        if let Some(layer) = state.layer.take() {
            layer.despawn(&mut commands);
        }
        return;
    };
    let aspect = window.width() / window.height().max(1.0);
    let half = eye.view_half_extents(aspect).min(Vec2::splat(64.0)) + Vec2::ONE;
    let center = camera.translation.truncate();
    let visible = Bounds { min: (center - half).floor().as_ivec2(), max: (center + half).ceil().as_ivec2() };
    let now = time.elapsed_secs();
    let revision = mask_revision::current(world);
    let Overlay { layer, outdoor } = &mut *state;
    let kinds = outdoor.get_or_insert_with(|| cover::outdoor_tile_kinds(world, &[], &[]));
    if !layer.as_ref().is_some_and(|l| l.map == map && l.level == level && l.prototype == weather.prototype) {
        if let Some(previous) = layer.take() {
            previous.despawn(&mut commands);
        }
        let Some(texture) = original_texture(world, &weather.prototype, &resources, &mut textures, &mut images, &mut layouts) else {
            return;
        };
        let bounds = visible.expanded();
        let mesh = meshes.add(mask::mesh(world, map, level, bounds, kinds));
        let material = materials.add(RainMaterial {
            atlas: texture.image.clone(),
            frame: Vec4::ZERO,
            alpha: Vec4::ZERO,
        });
        let entity = commands.spawn((
            Mesh2d(mesh.clone()),
            MeshMaterial2d(material.clone()),
            Transform::from_xyz(0.0, 0.0, DEPTH),
        )).id();
        *layer = Some(Layer {
            entity, map, level, prototype: weather.prototype.clone(), texture, mesh, material,
            bounds, rebuild_at: now + REBUILD_AFTER, revision, lower: None,
        });
    }
    let Some(layer) = layer.as_mut() else { return; };
    if revision != layer.revision || now >= layer.rebuild_at || !layer.bounds.contains(visible) {
        let bounds = visible.expanded();
        let _ = meshes.insert(&layer.mesh, mask::mesh(world, map, level, bounds, kinds));
        layer.bounds = bounds;
        layer.rebuild_at = now + REBUILD_AFTER;
        layer.revision = revision;
    }
    let lower_level = aperture.as_ref()
        .and_then(|composition| composition.lower_level())
        .filter(|&lower| lower != level);
    let selection = lower_level.map(|z| lower::Selection {
        world, map, z, visible, outdoor: kinds, now, revision,
    });
    lower::sync(&mut layer.lower, &mut commands, &mut meshes, &layer.material, selection);
    let t = &layer.texture;
    let index = t.state.sheet_index(0, t.state.frame_at(0, now));
    let Some(layout) = layouts.get(&t.layout) else { return; };
    let Some(rect) = layout.textures.get(index) else { return; };
    let size = layout.size.as_vec2();
    let offset = (rect.min.as_vec2() + Vec2::splat(0.5)) / size;
    let area = ((rect.max - rect.min).as_vec2() - Vec2::ONE) / size;
    if let Some(material) = materials.get_mut(&layer.material) {
        material.frame = Vec4::new(offset.x, offset.y, area.x, area.y);
        material.alpha.x = weather.strength(clock);
    }
}
