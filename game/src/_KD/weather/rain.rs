//! Поверхностные эффекты осадков около игроков по Content.Server/Weather/WeatherSystem.cs,
//! KingdomDream @ bb84097c31a1bab3c6d1712fb9aab865ca1e56c4.
//! Нет пока: декалей на локальных Z-этажах внутри одного грида.

use std::collections::{BTreeMap, BTreeSet};

use astrocore_data::from_node;
use astrocore_ecs::Paused;
use astrocore_map::{LevelApertures, MapGrid, MapWorldExt, TileCoord, TileRef, Transform, TransformWorldExt};
use astrocore_net::Session;
use astrocore_prototypes::Prototypes;
use bevy_ecs::{component::Component, entity::Entity, query::Without, world::World};
use serde::Deserialize;

use crate::fixed_point::FixedPoint2;
use crate::random::{GameRandom, random};
use crate::solution::Solution;

use super::{NetworkWeather, cover, flood, positive};

const SAMPLE_RADIUS: i32 = 48;

#[derive(Component, Default)]
struct FallTimers(BTreeMap<String, EffectTimers>);

#[derive(Default)]
struct EffectTimers {
    no_effects: bool,
    spill: BTreeMap<usize, f64>,
    flood: BTreeMap<usize, f64>,
}

#[derive(Deserialize)]
struct WeatherDefinition {
    #[serde(default)]
    effects: Vec<SurfaceEffect>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct SurfaceEffect {
    #[serde(rename = "type")]
    kind: String,
    #[serde(default)]
    decals: Vec<String>,
    z_index: Option<i32>,
    cleanable: Option<bool>,
    chance: Option<f32>,
    interval_seconds: Option<f64>,
    amount: Option<usize>,
    tiles_per_effect: Option<usize>,
    max_amount: Option<usize>,
    reagent: Option<String>,
    quantity: Option<f64>,
    min_quantity: Option<f64>,
    max_quantity: Option<f64>,
    #[serde(default)]
    floods_puddles: bool,
    flood_interval_seconds: Option<f64>,
    max_puddle_volume: Option<f64>,
    #[serde(default)]
    tile_whitelist: Vec<String>,
    #[serde(default)]
    tile_blacklist: Vec<String>,
}

pub(super) fn forget(world: &mut World, map: Entity, prototype: &str) {
    if let Some(mut timers) = world.get_mut::<FallTimers>(map) {
        timers.0.remove(prototype);
    }
}

pub(super) fn update(world: &mut World, now: f64) {
    let mut active = Vec::new();
    for (map, weather) in world.query_filtered::<(Entity, &NetworkWeather), Without<Paused>>().iter(world) {
        for phase in weather.active(now).filter(|phase| phase.strength(now) >= 1.0) {
            let elapsed = now - phase.starts_at;
            let timers = world.get::<FallTimers>(map).and_then(|timers| timers.0.get(&phase.prototype));
            let due = timers.is_none_or(|t| !t.no_effects && (t.spill.is_empty()
                || t.spill.values().chain(t.flood.values()).any(|at| *at <= elapsed)));
            if due {
                active.push((map, phase.prototype.clone(), elapsed));
            }
        }
    }
    for (map, prototype, elapsed) in active {
        let Some(definition) = world.get_resource::<Prototypes>()
            .and_then(|p| p.resolved_node("weather", &prototype))
            .and_then(|node| from_node::<WeatherDefinition>(node).ok())
        else {
            continue;
        };
        if world.get::<FallTimers>(map).is_none() {
            world.entity_mut(map).insert(FallTimers::default());
        }
        if definition.effects.is_empty()
            && let Some(mut timers) = world.get_mut::<FallTimers>(map)
        {
            timers.0.entry(prototype).or_default().no_effects = true;
            continue;
        }
        for (index, effect) in definition.effects.iter().enumerate() {
            let Some(mut per_map) = world.get_mut::<FallTimers>(map) else { break; };
            let timers = per_map.0.entry(prototype.clone()).or_default();
            let wash = effect.kind == "Puddle" && effect.floods_puddles
                && timers.flood.get(&index).is_none_or(|at| *at <= elapsed);
            if wash {
                timers.flood.insert(index, elapsed + positive(effect.flood_interval_seconds, 5.0));
            }
            let due = timers.spill.get(&index).is_none_or(|at| *at <= elapsed);
            if due {
                timers.spill.insert(index, elapsed + positive(effect.interval_seconds, 30.0));
            }
            if wash {
                let (min, max) = effect.quantity_bounds();
                let cap = effect.max_puddle_volume.filter(|v| v.is_finite()).unwrap_or(0.0);
                flood::fill(world, map, effect.reagent.as_deref().unwrap_or("Water"), min, max, cap);
            }
            let supported = effect.kind == "Puddle"
                || (effect.kind == "Decal" && !effect.decals.is_empty());
            if due && supported && effect.amount.unwrap_or(1) > 0 {
                sample_surface(world, map, effect);
            }
        }
    }
}

impl SurfaceEffect {
    fn quantity_bounds(&self) -> (f64, f64) {
        let default = positive(self.quantity, 10.0);
        (positive(self.min_quantity, default), positive(self.max_quantity, default))
    }
}

fn sample_surface(world: &mut World, map: Entity, effect: &SurfaceEffect) {
    let chance = effect.chance.filter(|n| n.is_finite()).unwrap_or(1.0).clamp(0.0, 1.0);
    let levels: Vec<_> = world.get::<LevelApertures>(map)
        .map(|data| data.levels.iter().copied().collect())
        .unwrap_or_else(|| vec![0]);
    let selected: BTreeSet<_> = levels.into_iter().filter(|_| random(world).prob(chance)).collect();
    if selected.is_empty() {
        return;
    }
    let voters: Vec<_> = world.query::<&Session>().iter(world).filter_map(|s| s.attached).collect();
    if voters.is_empty() {
        return;
    }
    let water = cover::water_cells(world);
    let allowed = cover::outdoor_tile_kinds(world, &effect.tile_whitelist, &effect.tile_blacklist);
    let mut rng = GameRandom::seeded(random(world).next_u64());
    let scaled = effect.tiles_per_effect.filter(|num| *num > 0);
    let limit = if scaled.is_some() {
        effect.max_amount.unwrap_or(150).max(1)
    } else {
        effect.amount.unwrap_or(1).clamp(1, 100)
    }.min(i32::MAX as usize);
    let mut candidates: BTreeMap<i16, (usize, Vec<TileRef>)> = BTreeMap::new();
    let mut seen = BTreeSet::new();
    for actor in voters {
        let Some(at) = world.map_coordinates(actor) else { continue; };
        if !selected.contains(&at.z) || world.map_entity(at.map) != Some(map) {
            continue;
        }
        let Some(grid) = world.get::<Transform>(actor).and_then(Transform::grid) else { continue; };
        let (Some(tiles), Some(pose)) = (world.get::<MapGrid>(grid), world.world_transform(grid))
        else {
            continue;
        };
        let Some(z) = at.z.checked_sub(pose.level) else { continue; };
        let near = TileCoord::containing(pose.to_local(at.position), z);
        for x in near.x.saturating_sub(SAMPLE_RADIUS)..=near.x.saturating_add(SAMPLE_RADIUS) {
            for y in near.y.saturating_sub(SAMPLE_RADIUS)..=near.y.saturating_add(SAMPLE_RADIUS) {
                let coord = TileCoord::new(x, y, z);
                let tile = tiles.tile(coord);
                if !allowed.contains(&tile.type_id) || !seen.insert((grid, coord)) || water.contains(&(grid, coord)) {
                    continue;
                }
                let tile = TileRef { grid, coord, tile };
                if !cover::covered(world, map, at.z, tile) {
                    let (total, sample) = candidates.entry(at.z).or_default();
                    *total += 1;
                    if sample.len() < limit {
                        sample.push(tile);
                    } else {
                        let index = rng.range(0, (*total).min(i32::MAX as usize) as i32) as usize;
                        if index < limit {
                            sample[index] = tile;
                        }
                    }
                }
            }
        }
    }
    for (total, tiles) in candidates.values_mut() {
        let count = scaled.map_or(limit, |per| (*total / per).clamp(1, limit));
        rng.shuffle(tiles);
        if effect.kind == "Decal" {
            super::snow::apply(world, &tiles[..count.min(tiles.len())], &effect.decals,
                effect.z_index.unwrap_or(0), effect.cleanable.unwrap_or(true), &mut rng);
        } else {
            for &tile in tiles.iter().take(count) {
                spill(world, tile, effect);
            }
        }
    }
}

fn spill(world: &mut World, tile: TileRef, effect: &SurfaceEffect) {
    let (min, max) = effect.quantity_bounds();
    let reagent = effect.reagent.as_deref().unwrap_or("Water");
    let quantity = super::sample(world, min, max) as f32;
    let solution = Solution::of(reagent, FixedPoint2::from_f32(quantity));
    if let Some(puddle) = crate::puddle::try_spill_at_tile(world, tile, &solution, false, true) {
        flood::mark_rain(world, puddle);
    }
}
