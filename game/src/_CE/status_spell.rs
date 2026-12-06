//! Content.Shared/_CE/StatusEffect/SpellApply/{CEStatusEffectApplySpellComponent,CEStatusEffectApplySpellSystem}.cs,
//! Content.Shared/_CE/Actions/Spells/CESpellApplyEntityEffect.cs,
//! KingdomDream @ bb84097c31a1bab3c6d1712fb9aab865ca1e56c4.
//! Периодическое выполнение CESpellApplyEntityEffect на носителе активного статуса.
//! Нет пока: остальных видов CE-спеллов; компонент не меняет базовые статусы.

use astrocore_data::DataNode;
use astrocore_ecs::{GameTime, GameWorldExt, Paused, RegistryWorldExt, Update};
use bevy_ecs::{component::Component, entity::Entity, world::World};
use serde::{Deserialize, Serialize};

use crate::{
    Side,
    entity_effects::{EntityEffect, apply_effects, parse_effects, tag},
    status_effect::StatusEffect,
};

#[derive(Component, Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
struct StatusSpell {
    effects: Vec<DataNode>,
    #[serde(default = "one")]
    frequency: f64,
    #[serde(default)]
    next_apply_time: f64,
    #[serde(skip)]
    paused_at: Option<f64>,
    #[serde(skip)]
    actions: Option<Vec<EntityEffect>>,
}

fn one() -> f64 { 1.0 }

fn apply_due(world: &mut World) {
    let Some(time) = world.get_resource::<GameTime>() else { return; };
    let now = time.cur_time().as_secs_f64();
    let mut query = world.query::<(Entity, &mut StatusSpell, &StatusEffect, Option<&Paused>)>();
    let mut due = Vec::new();
    for (entity, mut spell, status, paused) in query.iter_mut(world) {
        if paused.is_some() {
            if spell.paused_at.is_none() { spell.paused_at = Some(now); }
            continue;
        }
        if let Some(paused_at) = spell.paused_at.take() {
            spell.next_apply_time += now - paused_at;
        }
        let Some(target) = status.applied_to.filter(|_| status.applied) else { continue; };
        if now < spell.next_apply_time { continue; }
        spell.next_apply_time = now + spell.frequency.max(0.0);
        due.push((entity, target));
    }

    for (status, target) in due {
        if world.get::<Paused>(target).is_some() { continue; }
        let Some(spell) = world.get::<StatusSpell>(status) else { continue; };
        let actions = if let Some(actions) = &spell.actions {
            actions.clone()
        } else {
            let effects = spell.effects.clone();
            let actions = parse_wrappers(world, &effects);
            if let Some(mut spell) = world.get_mut::<StatusSpell>(status) {
                spell.actions = Some(actions.clone());
            }
            actions
        };
        apply_effects(world, target, &actions, 1.0, Some(target));
    }
}

fn parse_wrappers(world: &mut World, wrappers: &[DataNode]) -> Vec<EntityEffect> {
    wrappers.iter().filter(|node| tag(node) == "CESpellApplyEntityEffect")
        .flat_map(|node| parse_effects(world, node.get("effects"))).collect()
}

pub(crate) fn install(world: &mut World, side: Side) {
    world.register_data_component_as::<StatusSpell>("CEStatusEffectApplySpell");
    if side.is_server() {
        world.add_game_systems(Update, apply_due);
    }
}

#[cfg(test)]
mod tests;
