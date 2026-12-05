//! Content.Server/Chemistry/{Components/BaseSolutionInjectOnEventComponent,
//! EntitySystems/SolutionInjectOnEventSystem}.cs, KingdomDream @ bb84097c31a1bab3c6d1712fb9aab865ca1e56c4.
//! Переносит раствор в кровоток при попадании, застревании или успешном ударе.
//! Периодическая подача из застрявшего предмета находится в модуле while_embedded.

mod while_embedded;

use astrocore_ecs::{EventWorldExt, RegistryWorldExt};
use astrocore_loc::{EntityNameWorldExt, LocArg};
use bevy_ecs::{component::Component, entity::Entity, world::World};
use serde::{Deserialize, Serialize};

use crate::{
    Side,
    bloodstream::{Bloodstream, try_add_to_bloodstream},
    combat::MeleeHit,
    examine::loc,
    fixed_point::FixedPoint2,
    inventory::{InventoryWorldExt, SlotFlags, worn_items},
    popups::{PopupType, PopupWorldExt},
    projectiles::{Embed, ProjectileHit},
    solution_container::{split_solution, try_get_solution},
    tag::TagWorldExt,
};

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
struct Settings {
    transfer_amount: FixedPoint2,
    transfer_efficiency: f32,
    solution: String,
    pierce_armor: bool,
    blocked_by_hardsuit_popup_message: String,
    block_slots: SlotFlags,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            transfer_amount: FixedPoint2::new(1),
            transfer_efficiency: 1.0,
            solution: "default".into(),
            pierce_armor: true,
            blocked_by_hardsuit_popup_message: "melee-inject-failed-hardsuit".into(),
            block_slots: SlotFlags::NONE,
        }
    }
}

#[derive(Component, Debug, Serialize, Deserialize)]
#[serde(transparent)]
struct SolutionInjectOnEmbed(Settings);

#[derive(Component, Debug, Serialize, Deserialize)]
#[serde(transparent)]
struct SolutionInjectOnProjectileHit(Settings);

#[derive(Component, Debug, Serialize, Deserialize)]
#[serde(transparent)]
struct MeleeChemicalInjector(Settings);

fn inject(world: &mut World, item: Entity, settings: Settings, targets: &[Entity], source: Option<Entity>) {
    if targets.is_empty() || settings.transfer_amount <= FixedPoint2::ZERO
        || !settings.transfer_efficiency.is_finite()
    {
        return;
    }
    let Some(solution) = try_get_solution(world, item, &settings.solution) else { return };
    let mut eligible = Vec::with_capacity(targets.len());
    for &target in targets {
        if !settings.pierce_armor && world.slot_entity(target, "outerClothing")
            .is_some_and(|outer| world.has_tag(outer, "Hardsuit"))
        {
            if let Some(source) = source {
                let text = loc(world, &settings.blocked_by_hardsuit_popup_message, &[
                    ("weapon", LocArg::from(world.entity_name(item))),
                    ("target", LocArg::from(world.entity_name(target))),
                ]);
                world.popup_entity_for(&text, target, source, PopupType::SmallCaution);
            }
            continue;
        }
        if (settings.block_slots == SlotFlags::NONE || worn_items(world, target, settings.block_slots).is_empty())
            && world.get::<Bloodstream>(target).is_some()
        {
            eligible.push(target);
        }
    }
    if eligible.is_empty() {
        return;
    }
    let count = eligible.len() as f32;
    let mut removed = split_solution(world, solution, settings.transfer_amount.scale(count));
    let injectable = removed.volume.scale(settings.transfer_efficiency.clamp(0.0, 1.0));
    let mut dose = removed.split(injectable);
    // Недостаток раствора распределяется между прошедшими проверку целями, а не по очереди.
    let each = dose.volume.scale(1.0 / count);
    for target in eligible {
        let portion = dose.split(each);
        if portion.volume > FixedPoint2::ZERO {
            try_add_to_bloodstream(world, target, &portion);
        }
    }
}

pub(super) fn install(world: &mut World, side: Side) {
    while_embedded::install(world, side);
    world.register_data_component::<SolutionInjectOnEmbed>();
    world.register_data_component::<SolutionInjectOnProjectileHit>();
    world.register_data_component::<MeleeChemicalInjector>();
    if !side.is_server() {
        return;
    }
    world.subscribe::<SolutionInjectOnEmbed, Embed>(|world, item, event| {
        if let Some(settings) = world.get::<SolutionInjectOnEmbed>(item).map(|effect| effect.0.clone()) {
            inject(world, item, settings, &[event.embedded], event.shooter);
        }
    });
    world.subscribe::<SolutionInjectOnProjectileHit, ProjectileHit>(|world, item, event| {
        if let Some(settings) = world.get::<SolutionInjectOnProjectileHit>(item).map(|effect| effect.0.clone()) {
            inject(world, item, settings, &[event.target], event.shooter);
        }
    });
    world.subscribe::<MeleeChemicalInjector, MeleeHit>(|world, item, event| {
        if !event.hit_entities.is_empty()
            && let Some(settings) = world.get::<MeleeChemicalInjector>(item).map(|effect| effect.0.clone())
        {
            inject(world, item, settings, &event.hit_entities, Some(event.user));
        }
    });
}

#[cfg(test)]
mod tests;
