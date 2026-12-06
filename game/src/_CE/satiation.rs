//! Content.Shared/_CE/Satiation/{CESatiationsComponent,CESatiationTypePrototype,CESharedSatiationSystem}.cs,
//! Content.Server/_CE/Satiation/CESatiationSystem.cs и Content.Shared/_CE/EntityEffects/Effects/CESatiateEntityEffectsSystem.cs,
//! KingdomDream @ bb84097c31a1bab3c6d1712fb9aab865ca1e56c4.
//! Голод/жажда по прототипу, спад раз в секунду, метаболический эффект и переключение пороговых состояний.
//! CE-статусы и индикаторы перенесены. В CEBaseMobSpecies референса этот компонент выключен;
//! не заменяет отдельные Hunger и Thirst КД (Resources/Prototypes/_CE/Entities/Mobs/Species/base.yml).

use std::{collections::BTreeMap, sync::Arc};

use astrocore_ecs::{EventWorldExt, GameTime, GameWorldExt, MapInit, Paused, RegistryWorldExt, Update};
use astrocore_prototypes::Prototypes;
use bevy_ecs::{component::Component, entity::Entity, world::World};
use serde::{Deserialize, Serialize};

use crate::{
    Side,
    entity_effects::{EffectKind, EffectsWorldExt, number, text},
    status_effect::{try_remove_status_effect, try_set_status_effect_duration},
};

#[derive(Component, Debug, Default, Deserialize, Serialize)]
#[serde(default, rename_all = "camelCase")]
struct Satiations {
    satiations: BTreeMap<String, f32>,
    next_update_time: f64,
    #[serde(skip)]
    paused_at: Option<f64>,
}

struct SatiationType {
    min: f32,
    max: f32,
    decay_rate: f32,
    thresholds: Vec<(f32, Option<String>)>,
}

impl SatiationType {
    fn effect(&self, value: f32) -> Option<&str> {
        self.thresholds.iter().find(|(level, _)| value >= *level)
            .and_then(|(_, effect)| effect.as_deref())
    }
}

fn satiation_type(world: &World, id: &str) -> Option<SatiationType> {
    let prototypes = world.get_resource::<Prototypes>()?;
    let node = prototypes.resolved_node("satiationType", id)?;
    let mut thresholds: Vec<(f32, Option<String>)> = node.get("statusEffectsThresholds")
        .and_then(|thresholds| thresholds.as_map()).into_iter().flat_map(|map| map.iter())
        .filter_map(|(threshold, effect)| {
            let threshold: f32 = threshold.parse().ok()?;
            if !threshold.is_finite() { return None; }
            Some((threshold, effect.as_str().map(str::to_owned)))
        }).collect();
    thresholds.sort_by(|(a, _), (b, _)| b.total_cmp(a));
    let min = number(node, "min").unwrap_or(0.0);
    let max = number(node, "max").unwrap_or(100.0);
    if !min.is_finite() || !max.is_finite() || min > max { return None; }
    Some(SatiationType { min, max, decay_rate: number(node, "decayRate").unwrap_or(0.001), thresholds })
}

fn set(world: &mut World, target: Entity, id: &str, spec: &SatiationType, value: f32, force: bool) {
    if !value.is_finite() { return; }
    let value = value.clamp(spec.min, spec.max);
    let old = {
        let Some(mut state) = world.get_mut::<Satiations>(target) else { return; };
        let Some(previous) = state.satiations.get_mut(id) else { return; };
        std::mem::replace(previous, value)
    };
    let old_status = spec.effect(old);
    let new_status = spec.effect(value);
    if old_status == new_status && !force { return; }
    if let Some(effect) = old_status {
        try_remove_status_effect(world, target, effect);
    }
    if let Some(effect) = new_status {
        let _ = try_set_status_effect_duration(world, target, effect, None, None);
    }
}

fn initialize(world: &mut World, target: Entity, _: &mut MapInit) {
    let Some(state) = world.get::<Satiations>(target) else { return; };
    let values = state.satiations.clone();
    for (id, value) in values {
        if let Some(spec) = satiation_type(world, &id) {
            set(world, target, &id, &spec, value, true);
        }
    }
}

fn decay(world: &mut World) {
    let Some(time) = world.get_resource::<GameTime>() else { return; };
    let now = time.cur_time().as_secs_f64();
    let mut query = world.query::<(Entity, &mut Satiations, Option<&Paused>)>();
    let mut due = Vec::new();
    for (entity, mut state, paused) in query.iter_mut(world) {
        if paused.is_some() {
            if state.paused_at.is_none() { state.paused_at = Some(now); }
            continue;
        }
        if let Some(paused_at) = state.paused_at.take() {
            state.next_update_time += now - paused_at;
        }
        if now < state.next_update_time { continue; }
        state.next_update_time = now + 1.0;
        due.push((entity, state.satiations.clone()));
    }
    for (target, values) in due {
        for (id, value) in values {
            if let Some(spec) = satiation_type(world, &id) {
                set(world, target, &id, &spec, value - spec.decay_rate, false);
            }
        }
    }
}

#[derive(Debug)]
struct Satiate { id: String, amount: f32 }

impl EffectKind for Satiate {
    fn apply(&self, world: &mut World, target: Entity, scale: f32, _: Option<Entity>) {
        let Some(value) = world.get::<Satiations>(target).and_then(|state| state.satiations.get(&self.id)).copied()
            else { return; };
        if let Some(spec) = satiation_type(world, &self.id) {
            set(world, target, &self.id, &spec, value + self.amount * scale, false);
        }
    }
}

pub(crate) fn install(world: &mut World, side: Side) {
    world.register_data_component_as::<Satiations>("CESatiations");
    if !side.is_server() { return; }
    world.subscribe::<Satiations, MapInit>(initialize);
    world.add_game_systems(Update, decay);
    world.register_effect("CESatiate", |node| {
        Some(Arc::new(Satiate { id: text(node, "satiationType")?, amount: number(node, "amount")? }))
    });
}

#[cfg(test)]
mod tests;
