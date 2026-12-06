//! Голод из KingdomDream @ bb84097c31a1bab3c6d1712fb9aab865ca1e56c4:
//! Content.Shared/Nutrition/{Components/HungerComponent,EntitySystems/HungerSystem}.cs,
//! Content.Shared/EntityEffects/Effects/Body/SatiateEntityEffectSystem.cs.
//! Нет пока: подключения прототипов, звуков голода, значков над телом и исключения для джетпака.

use std::{collections::BTreeMap, sync::Arc};

use astrocore_ecs::{EventWorldExt, GameTime, GameWorldExt, MapInit, Paused, RegistryWorldExt, Update};
use bevy_ecs::{component::Component, entity::Entity, world::World};
use serde::{Deserialize, Serialize};

use crate::{
    Side, alerts, random::random,
    damage::{DamageSpecifier, DamageableWorldExt, Rejuvenate},
    entity_effects::{EffectKind, EffectsWorldExt, number},
    ingestion::Ingested,
    mobs::{MobState, MobStateWorldExt},
    movement_speed::{RefreshMovementSpeedModifiers, refresh_movement_speed_modifiers},
};

use super::legacy_thirst::ingested_fraction;

#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, Ord, PartialEq, PartialOrd, Serialize)]
enum Threshold {
    #[default]
    Dead,
    Starving,
    Peckish,
    Okay,
    Overfed,
}

const DESC: [Threshold; 5] = [
    Threshold::Overfed, Threshold::Okay, Threshold::Peckish, Threshold::Starving, Threshold::Dead,
];

impl Threshold {
    fn default_value(self) -> f32 {
        match self {
            Self::Dead => 0.0,
            Self::Starving => 50.0,
            Self::Peckish => 100.0,
            Self::Okay => 150.0,
            Self::Overfed => 200.0,
        }
    }

    fn default_decay_modifier(self) -> f32 {
        match self {
            Self::Dead | Self::Starving => 0.6,
            Self::Peckish => 0.8,
            Self::Okay => 1.0,
            Self::Overfed => 1.2,
        }
    }
}

#[derive(Component, Debug, Deserialize, Serialize)]
#[serde(default, rename_all = "camelCase")]
struct LegacyHunger {
    base_decay_rate: f32,
    actual_decay_rate: f32,
    last_authoritative_hunger_value: f32,
    last_authoritative_hunger_change_time: f64,
    thresholds: BTreeMap<Threshold, f32>,
    hunger_threshold_decay_modifiers: BTreeMap<Threshold, f32>,
    hunger_threshold_alerts: BTreeMap<Threshold, String>,
    hunger_alert_category: String,
    starving_slowdown_modifier: f32,
    starvation_damage: Option<DamageSpecifier>,
    hunger: f32,
    current_threshold: Threshold,
    last_threshold: Threshold,
    next_update_time: f64,
    #[serde(skip)]
    paused_at: Option<f64>,
}

impl Default for LegacyHunger {
    fn default() -> Self {
        Self {
            base_decay_rate: 0.0395,
            actual_decay_rate: 0.0,
            last_authoritative_hunger_value: 0.0,
            last_authoritative_hunger_change_time: 0.0,
            thresholds: BTreeMap::new(),
            hunger_threshold_decay_modifiers: BTreeMap::new(),
            hunger_threshold_alerts: BTreeMap::from([
                (Threshold::Peckish, "Peckish".into()),
                (Threshold::Starving, "Starving".into()),
                (Threshold::Dead, "Starving".into()),
            ]),
            hunger_alert_category: "Hunger".into(),
            starving_slowdown_modifier: 0.75,
            starvation_damage: None,
            hunger: 0.0,
            current_threshold: Threshold::Dead,
            last_threshold: Threshold::Dead,
            next_update_time: 0.0,
            paused_at: None,
        }
    }
}

impl LegacyHunger {
    fn bound(&self, threshold: Threshold) -> f32 {
        self.thresholds.get(&threshold).copied().filter(|v| v.is_finite())
            .unwrap_or_else(|| threshold.default_value())
    }

    fn clamp(&self, value: f32) -> f32 {
        let min = self.bound(Threshold::Dead);
        let max = self.bound(Threshold::Overfed);
        if min <= max { value.clamp(min, max) } else { value }
    }

    fn value(&self, now: f64) -> f32 {
        let elapsed = (self.paused_at.unwrap_or(now) - self.last_authoritative_hunger_change_time) as f32;
        self.clamp(self.last_authoritative_hunger_value - elapsed * self.actual_decay_rate)
    }

    fn set_anchor(&mut self, value: f32, now: f64) {
        self.last_authoritative_hunger_value = self.clamp(value);
        self.last_authoritative_hunger_change_time = self.paused_at.unwrap_or(now);
    }

    fn threshold(&self, value: f32) -> Threshold {
        let mut result = Threshold::Dead;
        let mut best = self.bound(Threshold::Overfed);
        for threshold in DESC {
            let bound = self.bound(threshold);
            if bound <= best && bound >= value {
                result = threshold;
                best = bound;
            }
        }
        result
    }

    fn recalc(&mut self, now: f64) -> bool {
        let threshold = self.threshold(self.value(now));
        if threshold == self.current_threshold {
            return false;
        }
        self.current_threshold = threshold;
        if threshold == self.last_threshold {
            return false;
        }
        let modifier = if self.hunger_threshold_decay_modifiers.is_empty() {
            Some(threshold.default_decay_modifier())
        } else {
            self.hunger_threshold_decay_modifiers.get(&threshold).copied()
        };
        if let Some(modifier) = modifier {
            // Порядок оригинала: сначала меняет скорость, затем переякоривает по новой скорости.
            self.actual_decay_rate = self.base_decay_rate * modifier;
            self.set_anchor(self.value(now), now);
        }
        self.last_threshold = threshold;
        true
    }
}

fn now(world: &World) -> f64 {
    world.get_resource::<GameTime>().map_or(0.0, |t| t.cur_time().as_secs_f64())
}

fn recalc(world: &mut World, entity: Entity, now: f64) {
    let (refresh, alert, category) = {
        let Some(mut state) = world.get_mut::<LegacyHunger>(entity) else { return; };
        let old = state.last_threshold;
        if !state.recalc(now) {
            return;
        }
        (
            (old >= Threshold::Okay) != (state.current_threshold >= Threshold::Okay),
            state.hunger_threshold_alerts.get(&state.current_threshold).cloned(),
            state.hunger_alert_category.clone(),
        )
    };
    if refresh {
        refresh_movement_speed_modifiers(world, entity);
    }
    if let Some(alert) = alert {
        alerts::show_alert(world, entity, &alert, None);
    } else {
        alerts::clear_alert_category(world, entity, &category);
    }
}

fn adjust(world: &mut World, entity: Entity, amount: f32) {
    if !amount.is_finite() {
        return;
    }
    let now = now(world);
    if let Some(mut state) = world.get_mut::<LegacyHunger>(entity) {
        let value = state.value(now) + amount;
        state.set_anchor(value, now);
    }
    recalc(world, entity, now);
}

fn initialize(world: &mut World, entity: Entity, _: &mut MapInit) {
    let Some(state) = world.get::<LegacyHunger>(entity) else { return; };
    let lower = (state.bound(Threshold::Peckish) as i32).saturating_add(10);
    let upper = state.bound(Threshold::Okay) as i32;
    let amount = random(world).range(lower, upper) as f32;
    let now = now(world);
    if let Some(mut state) = world.get_mut::<LegacyHunger>(entity) {
        state.set_anchor(amount, now);
    }
    recalc(world, entity, now);
}

fn update(world: &mut World) {
    let now = now(world);
    let mut query = world.query::<(Entity, &mut LegacyHunger, Option<&Paused>)>();
    let mut due = Vec::new();
    for (entity, mut state, paused) in query.iter_mut(world) {
        if paused.is_some() {
            if state.paused_at.is_none() {
                state.paused_at = Some(now);
            }
            continue;
        }
        if let Some(since) = state.paused_at.take() {
            let offset = now - since;
            state.next_update_time += offset;
            state.last_authoritative_hunger_change_time += offset;
        }
        if now >= state.next_update_time {
            state.next_update_time = now + 1.0;
            due.push(entity);
        }
    }
    for entity in due {
        recalc(world, entity, now);
        if world.mob_state(entity) == Some(MobState::Dead) {
            continue;
        }
        let damage = world.get::<LegacyHunger>(entity).filter(|s| s.current_threshold <= Threshold::Starving)
            .and_then(|s| s.starvation_damage.clone());
        if let Some(damage) = damage {
            world.change_damage(entity, &damage, true, false, None);
        }
    }
}

#[derive(Debug)]
struct SatiateHunger(f32);

fn reagent_delta(factor: f32, scale: f32) -> f32 {
    let change = factor * scale;
    if change > 0.0 { change * 2.0 } else { change }
}

impl EffectKind for SatiateHunger {
    fn apply(&self, world: &mut World, target: Entity, scale: f32, _: Option<Entity>) {
        adjust(world, target, reagent_delta(self.0, scale));
    }
}

pub(super) fn install(world: &mut World, side: Side) {
    world.register_data_component_as::<LegacyHunger>("KDLegacyHunger");
    if !side.is_server() {
        return;
    }
    world.subscribe::<LegacyHunger, MapInit>(initialize);
    world.subscribe::<LegacyHunger, Rejuvenate>(|world, entity, _| {
        let now = now(world);
        if let Some(mut state) = world.get_mut::<LegacyHunger>(entity) {
            let value = state.bound(Threshold::Okay);
            state.set_anchor(value, now);
        }
        recalc(world, entity, now);
    });
    world.subscribe::<LegacyHunger, Ingested>(|world, food, event| {
        let Some(amount) = world.get::<LegacyHunger>(food).map(|s| s.hunger).filter(|v| *v > 0.0) else { return; };
        if let Some(fraction) = ingested_fraction(world, food, event) {
            adjust(world, event.target, amount * fraction);
        }
    });
    world.subscribe::<LegacyHunger, RefreshMovementSpeedModifiers>(|world, entity, event| {
        if let Some(state) = world.get::<LegacyHunger>(entity).filter(|s| s.current_threshold <= Threshold::Starving) {
            event.modify_speed(state.starving_slowdown_modifier, state.starving_slowdown_modifier);
        }
    });
    world.register_effect("SatiateHunger", |node| {
        Some(Arc::new(SatiateHunger(number(node, "factor").unwrap_or(1.5))))
    });
    world.add_game_systems(Update, update);
}

#[cfg(test)]
mod tests;
