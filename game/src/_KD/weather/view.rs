//! Анимированный слой осадков на основном визуальном этаже. Источник:
//! Content.Client/Overlays/StencilOverlay.Weather.cs, KingdomDream
//! @ bb84097c31a1bab3c6d1712fb9aab865ca1e56c4.
//! Нет пока: ручных масок Roof на гриде и более одного вложенного визуального этажа.

mod lower;
mod mask;

use std::collections::{BTreeMap, BTreeSet};

use astrocore_client::{APERTURE_LOWER_RENDER_LAYER, ApertureComposition, Eye, Game, GameResources, StateTexture, Textures, WorldCamera};
use astrocore_data::DataNode;
use astrocore_ecs::GameTime;
use astrocore_map::{active_lower_view, active_upper_level};
use astrocore_net::{ClientNet, ClientStatus};
use astrocore_prototypes::Prototypes;
use bevy::asset::{AssetPath, embedded_asset, embedded_path};
use bevy::camera::visibility::RenderLayers;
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
    main: Entity,
    lower: Option<(Entity, Handle<Mesh>)>,
    texture: StateTexture,
    material: Handle<RainMaterial>,
    depth: f32,
}

impl Layer {
    fn despawn(self, commands: &mut Commands) {
        commands.entity(self.main).despawn();
        if let Some((entity, _)) = self.lower {
            commands.entity(entity).despawn();
        }
    }

    fn sync_lower(&mut self, commands: &mut Commands, mesh: Option<&Handle<Mesh>>) {
        let Some(wanted) = mesh else {
            if let Some((entity, _)) = self.lower.take() {
                commands.entity(entity).despawn();
            }
            return;
        };
        if let Some((entity, handle)) = self.lower.as_mut() {
            if handle.id() != wanted.id() {
                commands.entity(*entity).insert(Mesh2d(wanted.clone()));
                *handle = wanted.clone();
            }
            return;
        }
        let entity = commands.spawn((
            Mesh2d(wanted.clone()),
            MeshMaterial2d(self.material.clone()),
            Transform::from_xyz(0.0, 0.0, self.depth),
            RenderLayers::layer(APERTURE_LOWER_RENDER_LAYER),
        )).id();
        self.lower = Some((entity, wanted.clone()));
    }
}

#[derive(Resource, Default)]
struct Overlay {
    scope: Option<(Entity, i16)>,
    layers: BTreeMap<String, Layer>,
    masks: lower::Meshes,
    outdoor: Option<BTreeSet<u16>>,
}

impl Overlay {
    fn clear(&mut self, commands: &mut Commands) {
        for layer in std::mem::take(&mut self.layers).into_values() {
            layer.despawn(commands);
        }
        self.masks = lower::Meshes::default();
        self.scope = None;
    }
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
    let active = source(world, &eye).filter(|(_, _, weather)| weather.active(clock).next().is_some());
    let (Some((map, level, weather)), Some(window)) = (active, window) else {
        state.clear(&mut commands);
        return;
    };
    if state.scope != Some((map, level)) {
        state.clear(&mut commands);
        state.scope = Some((map, level));
    }
    let aspect = window.width() / window.height().max(1.0);
    let half = eye.view_half_extents(aspect).min(Vec2::splat(64.0)) + Vec2::ONE;
    let center = camera.translation.truncate();
    let visible = Bounds { min: (center - half).floor().as_ivec2(), max: (center + half).ceil().as_ivec2() };
    let now = time.elapsed_secs();
    let revision = mask_revision::current(world);
    let Overlay { layers, masks, outdoor, .. } = &mut *state;
    let kinds = outdoor.get_or_insert_with(|| cover::outdoor_tile_kinds(world, &[], &[]));
    let lower = aperture.as_ref().and_then(|composition| composition.lower_level())
        .filter(|&lower| lower != level);
    let context = lower::Context { world, map, visible, outdoor: kinds, now, revision };
    let (main, lower) = masks.refresh(&mut meshes, &context, level, lower);
    let keep: BTreeSet<_> = weather.active(clock).map(|phase| phase.prototype.as_str()).collect();
    let stale: Vec<_> = layers.keys().filter(|name| !keep.contains(name.as_str())).cloned().collect();
    for name in stale {
        if let Some(layer) = layers.remove(&name) {
            layer.despawn(&mut commands);
        }
    }
    for (rank, phase) in weather.active(clock).enumerate() {
        let depth = DEPTH + rank as f32 * 0.01;
        if !layers.contains_key(&phase.prototype) {
            let Some(texture) = original_texture(world, &phase.prototype, &resources,
                &mut textures, &mut images, &mut layouts)
            else { continue; };
            let material = materials.add(RainMaterial {
                atlas: texture.image.clone(), frame: Vec4::ZERO, alpha: Vec4::ZERO,
            });
            let entity = commands.spawn((
                Mesh2d(main.clone()), MeshMaterial2d(material.clone()), Transform::from_xyz(0.0, 0.0, depth),
            )).id();
            layers.insert(phase.prototype.clone(), Layer {
                main: entity, lower: None, texture, material, depth,
            });
        }
        let Some(layer) = layers.get_mut(&phase.prototype) else { continue; };
        if layer.depth != depth {
            layer.depth = depth;
            let transform = Transform::from_xyz(0.0, 0.0, depth);
            commands.entity(layer.main).insert(transform);
            if let Some((entity, _)) = &layer.lower {
                commands.entity(*entity).insert(transform);
            }
        }
        layer.sync_lower(&mut commands, lower.as_ref());
        let t = &layer.texture;
        let index = t.state.sheet_index(0, t.state.frame_at(0, now));
        let Some(layout) = layouts.get(&t.layout) else { continue; };
        let Some(rect) = layout.textures.get(index) else { continue; };
        let size = layout.size.as_vec2();
        let offset = (rect.min.as_vec2() + Vec2::splat(0.5)) / size;
        let area = ((rect.max - rect.min).as_vec2() - Vec2::ONE) / size;
        if let Some(material) = materials.get_mut(&layer.material) {
            material.frame = Vec4::new(offset.x, offset.y, area.x, area.y);
            material.alpha.x = phase.strength(clock);
        }
    }
}
