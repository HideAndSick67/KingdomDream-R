//! Добыча руды по порогам накопленного урона.
//! Источник: `Content.Shared/_CE/OreVein/{CEOreVeinComponent,CEOreVeinSystem}.cs`
//! KingdomDream @ bb84097c31a1bab3c6d1712fb9aab865ca1e56c4.
//! Нет пока: предсказание на клиенте.

use astrocore_audio::{AudioWorldExt, SoundSpecifier};
use astrocore_data::DataNode;
use astrocore_ecs::{EventWorldExt, RegistryWorldExt};
use astrocore_map::{SpawnWorldExt, TransformWorldExt};
use astrocore_prototypes::Prototypes;
use bevy_ecs::{component::Component, entity::Entity, world::World};
use serde::{Deserialize, Serialize};

use crate::{
    Side,
    container_fill::table_spawns,
    damage::{DamageChanged, DamageSpecifier, Damageable, DamageableWorldExt},
    destructible::{DestroyedMarker, destroy_entity},
    random::random,
};

#[derive(Component, Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct OreVein {
    damage: DamageSpecifier,
    table: DataNode,
    #[serde(default = "mines")]
    max_mines: i32,
    #[serde(default = "mines")]
    mines_remaining: i32,
    #[serde(default = "sound")]
    spawn_sound: SoundSpecifier,
}

fn mines() -> i32 {
    30
}

fn sound() -> SoundSpecifier {
    SoundSpecifier::path("/Audio/Effects/picaxe2.ogg")
}

fn thresholds_met(total: &DamageSpecifier, required: &DamageSpecifier) -> bool {
    required.types.iter().all(|(kind, minimum)| {
        total.types.get(kind).is_some_and(|actual| actual >= minimum)
    })
}

fn on_damage(world: &mut World, vein: Entity, event: &mut DamageChanged) {
    if !event.damage_increased || world.get::<DestroyedMarker>(vein).is_some() {
        return;
    }
    let Some(def) = world.get::<OreVein>(vein).cloned() else {
        return;
    };
    if def.mines_remaining <= 0
        || !world.get::<Damageable>(vein).is_some_and(|d| thresholds_met(&d.damage, &def.damage))
    {
        return;
    }
    let Some(at) = event.origin.and_then(|origin| world.map_coordinates(origin))
        .or_else(|| world.map_coordinates(vein))
    else {
        return;
    };
    let Some(mut state) = world.get_mut::<OreVein>(vein) else {
        return;
    };
    state.mines_remaining -= 1;
    let depleted = state.mines_remaining == 0;
    let extraction = state.max_mines.saturating_sub(state.mines_remaining);
    let bonus = event.origin.is_some_and(|origin| {
        super::drill::gets_extra_ore(world, origin, extraction)
    });

    if world.contains_resource::<Prototypes>() {
        let rolls = if bonus { 2 } else { 1 };
        for _ in 0..rolls {
            let loot = world.resource_scope(|world, prototypes: bevy_ecs::world::Mut<Prototypes>| {
                table_spawns(&def.table, &prototypes, &mut random(world))
            });
            for item in loot {
                let _ = world.spawn_on_map(&item, at);
            }
        }
    }
    world.play_at(&def.spawn_sound, at, None);

    if depleted {
        destroy_entity(world, vein);
    } else {
        let consumed = -&def.damage;
        let _ = world.change_damage(vein, &consumed, true, false, None);
    }
}

pub(crate) fn install(world: &mut World, side: Side) {
    world.register_data_component_as::<OreVein>("CEOreVein");
    if side.is_server() {
        world.subscribe::<OreVein, DamageChanged>(on_damage);
    }
}
