//! Жажда, которую реально использует КД, отдельно от выключенной у гуманоидов `CESatiations`.
//! KingdomDream @ bb84097c31a1bab3c6d1712fb9aab865ca1e56c4:
//! Content.Shared/Nutrition/{Components/ThirstComponent,EntitySystems/ThirstSystem}.cs;
//! Content.Shared/EntityEffects/Effects/Body/SatiateEntityEffectSystem.cs.
//! Нет пока: подключения к прототипам персонажей, иконок над чужим телом и исключения для джетпака.

use std::{collections::BTreeMap, sync::Arc};

use astrocore_ecs::{EventWorldExt, GameTime, GameWorldExt, MapInit, Paused, RegistryWorldExt, Update};
use bevy_ecs::{component::Component, entity::Entity, world::World};
use serde::{Deserialize, Serialize};

use crate::{
    Side, alerts, random::random, solution_container,
    damage::Rejuvenate,
    entity_effects::{EffectKind, EffectsWorldExt, number},
    ingestion::{Edible, Ingested},
    movement_speed::{RefreshMovementSpeedModifiers, refresh_movement_speed_modifiers},
};

#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, Ord, PartialEq, PartialOrd, Serialize)]
enum Threshold {
    Dead,
    Parched,
    Thirsty,
    #[default]
    Okay,
    OverHydrated,
}

impl Threshold {
    fn slows(self) -> bool {
        self <= Self::Parched
    }

    fn default_value(self) -> f32 {
        match self {
            Self::Dead => 0.0,
            Self::Parched => 150.0,
            Self::Thirsty => 300.0,
            Self::Okay => 450.0,
            Self::OverHydrated => 600.0,
        }
    }

    fn decay(self, base: f32, previous: f32) -> f32 {
        match self {
            Self::Dead => previous,
            Self::Parched => base * 0.6,
            Self::Thirsty => base * 0.8,
            Self::Okay => base,
            Self::OverHydrated => base * 1.2,
        }
    }
}

#[derive(Component, Debug, Deserialize, Serialize)]
#[serde(default, rename_all = "camelCase")]
struct LegacyThirst {
    starting_thirst: f32,
    base_decay_rate: f32,
    update_rate: f64,
    thresholds: BTreeMap<Threshold, f32>,
    thirsty_category: String,
    thirst: f32,
    #[serde(skip)]
    current: Threshold,
    #[serde(skip)]
    actual_decay: f32,
    #[serde(skip)]
    next_update: Option<f64>,
    #[serde(skip)]
    paused_at: Option<f64>,
}

impl Default for LegacyThirst {
    fn default() -> Self {
        Self {
            starting_thirst: -1.0,
            base_decay_rate: 0.1,
            update_rate: 1.0,
            thresholds: BTreeMap::new(),
            thirsty_category: "Thirst".into(),
            thirst: 0.0,
            current: Threshold::Okay,
            actual_decay: 0.0,
            next_update: None,
            paused_at: None,
        }
    }
}

impl LegacyThirst {
    fn value(&self, threshold: Threshold) -> f32 {
        self.thresholds.get(&threshold).copied().filter(|v| v.is_finite())
            .unwrap_or_else(|| threshold.default_value())
    }

    fn threshold(&self) -> Threshold {
        let mut result = Threshold::Dead;
        let mut best = self.value(Threshold::OverHydrated);
        for threshold in [Threshold::OverHydrated, Threshold::Okay, Threshold::Thirsty, Threshold::Parched, Threshold::Dead] {
            let value = self.value(threshold);
            if value <= best && value >= self.starting_thirst {
                result = threshold;
                best = value;
            }
        }
        result
    }

    fn set(&mut self, amount: f32) {
        let min = self.value(Threshold::Dead);
        let max = self.value(Threshold::OverHydrated);
        if min <= max && amount.is_finite() {
            self.starting_thirst = amount.clamp(min, max);
        }
    }
}

fn adjust(world: &mut World, target: Entity, amount: f32) {
    if let Some(mut state) = world.get_mut::<LegacyThirst>(target) {
        let next = state.starting_thirst + amount;
        state.set(next);
    }
}

fn apply_threshold(world: &mut World, target: Entity, initial: bool) {
    let (threshold, old, category) = {
        let Some(mut state) = world.get_mut::<LegacyThirst>(target) else { return; };
        let threshold = state.threshold();
        let old = state.current;
        if old == threshold && !initial {
            return;
        }
        state.current = threshold;
        state.actual_decay = threshold.decay(state.base_decay_rate, state.actual_decay);
        (threshold, old, state.thirsty_category.clone())
    };
    match threshold {
        Threshold::Thirsty => alerts::show_alert(world, target, "Thirsty", None),
        Threshold::Parched | Threshold::Dead => alerts::show_alert(world, target, "Parched", None),
        _ => alerts::clear_alert_category(world, target, &category),
    }
    if initial || old.slows() != threshold.slows() {
        refresh_movement_speed_modifiers(world, target);
    }
}

fn initialize(world: &mut World, target: Entity, _: &mut MapInit) {
    let now = world.get_resource::<GameTime>().map_or(0.0, |t| t.cur_time().as_secs_f64());
    let bounds = world.get::<LegacyThirst>(target).and_then(|state| {
        (state.starting_thirst < 0.0).then(|| (
            (state.value(Threshold::Thirsty) as i32).saturating_add(10),
            (state.value(Threshold::Okay) as i32).saturating_sub(1),
        ))
    });
    let start = bounds.map(|(min, max)| random(world).range(min, max) as f32);
    if let Some(mut state) = world.get_mut::<LegacyThirst>(target) {
        if let Some(start) = start {
            state.starting_thirst = start;
        }
        state.next_update = Some(now);
    }
    apply_threshold(world, target, true);
}

fn update(world: &mut World) {
    let Some(now) = world.get_resource::<GameTime>().map(|t| t.cur_time().as_secs_f64()) else { return; };
    let mut query = world.query::<(Entity, &mut LegacyThirst, Option<&Paused>)>();
    let mut due = Vec::new();
    for (entity, mut state, paused) in query.iter_mut(world) {
        let Some(mut next) = state.next_update else { continue; };
        if paused.is_some() {
            if state.paused_at.is_none() {
                state.paused_at = Some(now);
            }
            continue;
        }
        if let Some(since) = state.paused_at.take() {
            next += now - since;
        }
        state.next_update = Some(next);
        if now < next {
            continue;
        }
        state.next_update = Some(next + state.update_rate);
        let remaining = state.starting_thirst - state.actual_decay;
        state.set(remaining);
        due.push(entity);
    }
    for entity in due {
        apply_threshold(world, entity, false);
    }
}

pub(super) fn ingested_fraction(world: &mut World, food: Entity, event: &Ingested) -> Option<f32> {
    let name = world.get::<Edible>(food)?.solution.clone();
    let solution = solution_container::try_get_solution(world, food, &name)?;
    let remaining = solution_container::solution(world, solution)?.volume.float();
    let split = event.split.volume.float();
    let total = remaining + split;
    (total > 0.0).then(|| split / total)
}

fn on_ingested(world: &mut World, food: Entity, event: &mut Ingested) {
    let Some(amount) = world.get::<LegacyThirst>(food).map(|s| s.thirst).filter(|v| *v > 0.0) else { return; };
    if let Some(fraction) = ingested_fraction(world, food, event) {
        adjust(world, event.target, amount * fraction);
    }
}

#[derive(Debug)]
struct SatiateThirst(f32);

fn satiation_delta(factor: f32, scale: f32) -> f32 {
    (if factor > 0.0 { factor + 0.5 } else { factor }) * scale
}

impl EffectKind for SatiateThirst {
    fn apply(&self, world: &mut World, target: Entity, scale: f32, _: Option<Entity>) {
        adjust(world, target, satiation_delta(self.0, scale));
    }
}

pub(super) fn install(world: &mut World, side: Side) {
    // Включение только на перенесённых прототипах КД, а не на ванильных SS14.
    world.register_data_component_as::<LegacyThirst>("KDLegacyThirst");
    if !side.is_server() {
        return;
    }
    world.subscribe::<LegacyThirst, MapInit>(initialize);
    world.subscribe::<LegacyThirst, Ingested>(on_ingested);
    world.subscribe::<LegacyThirst, Rejuvenate>(|world, entity, _| {
        if let Some(mut state) = world.get_mut::<LegacyThirst>(entity) {
            let okay = state.value(Threshold::Okay);
            state.set(okay);
        }
    });
    world.subscribe::<LegacyThirst, RefreshMovementSpeedModifiers>(|world, entity, event| {
        if world.get::<LegacyThirst>(entity).is_some_and(|state| state.current.slows()) {
            event.modify_speed(0.75, 0.75);
        }
    });
    world.register_effect("SatiateThirst", |node| {
        Some(Arc::new(SatiateThirst(number(node, "factor").unwrap_or(1.5))))
    });
    world.add_game_systems(Update, update);
}

#[cfg(test)]
mod tests;
