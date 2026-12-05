//! Content.Server/_KD/Alchoholmaking/{AlchoholmakingSystem,AlchoholmakingComponent}.cs
//! KingdomDream @ bb84097c31a1bab3c6d1712fb9aab865ca1e56c4.
//! Нативное брожение закрытой бочки: рецепты, льготное открытие и изменение нагрузки.
//! Нет пока: оригинального файла бульканья в публичном билде и большой деревянной бочки.

use std::time::Duration;
use astrocore_audio::{AudioParams, AudioWorldExt, SoundSpecifier, SoundStream};
use astrocore_ecs::{EntityTerminating, EventWorldExt, GameTime, GameWorldExt, LifecycleWorldExt,
    MapInit, MetaData, Paused, RegistryWorldExt, Update};
use astrocore_map::{ContainerWorldExt, Transform};
use astrocore_net::AppearanceWorldExt;
use astrocore_prototypes::Prototypes;
use astrocore_ui::UiWorldExt;
use bevy_ecs::{component::Component, entity::Entity, query::Without, world::World};
use serde::{Deserialize, Serialize};

use crate::{Side, examine::loc, openable::{self, OpenableClosed, OpenableOpened},
    popups::{PopupType, PopupWorldExt}, power::{self, ApcPowerReceiver}, solution::ReagentId,
    solution_container, stack::Stack, storage::{STORAGE_CONTAINER, STORAGE_UI_KEY, Storage}};

mod recipes;

const GRACE: Duration = Duration::from_secs(120);
const WORKING: &str = "enum.AlchoholBarrelVisuals.Working";
const BUBBLES: &str = "/Audio/_KD/Effects/alchoholbubbles.ogg";

#[derive(Component, Deserialize, Serialize)]
#[serde(default, rename_all = "camelCase")]
struct Alchoholmaking {
    requires_power: bool,
    working_power: f32,
    idle_power: f32,
}

impl Default for Alchoholmaking {
    fn default() -> Self { Self { requires_power: false, working_power: 1000.0, idle_power: 1.0 } }
}

#[derive(Component, Clone)]
struct Batch { started_at: Duration, recipe: recipes::Recipe, stream: Option<SoundStream> }

#[derive(Component, Clone, Copy)]
struct StoragePolicy { click_insert: bool, open_on_activate: bool }

fn now(world: &World) -> Duration {
    world.get_resource::<GameTime>().map(GameTime::cur_time).unwrap_or_default()
}

fn set_working(world: &mut World, barrel: Entity, working: bool) {
    if let Some(config) = world.get::<Alchoholmaking>(barrel)
        && config.requires_power
    {
        let load = if working { config.working_power } else { config.idle_power };
        if let Some(mut receiver) = world.get_mut::<ApcPowerReceiver>(barrel) {
            receiver.power_load = load;
        }
    }
    world.set_appearance(barrel, WORKING, working);
}

fn set_storage(world: &mut World, barrel: Entity, open: bool) {
    let Some(policy) = world.get::<StoragePolicy>(barrel).copied() else { return; };
    if let Some(mut storage) = world.get_mut::<Storage>(barrel) {
        storage.show_verb = open;
        storage.click_insert = open && policy.click_insert;
        storage.open_on_activate = open && policy.open_on_activate;
    }
}

fn ingredients(world: &World, barrel: Entity) -> Vec<Entity> {
    world.container(barrel, STORAGE_CONTAINER).map(|c| c.entities().to_vec()).unwrap_or_default()
}

fn start(world: &mut World, barrel: Entity) {
    let Some(cfg) = world.get::<Alchoholmaking>(barrel) else { return; };
    if world.get::<Batch>(barrel).is_some() || !world.get::<Transform>(barrel).is_some_and(Transform::anchored)
        || (cfg.requires_power && !power::is_powered(world, barrel)) { return; }
    let items = ingredients(world, barrel);
    if items.is_empty() { return; }
    let Some((_, solution)) = solution_container::solution_named(world, barrel, "drink") else { return; };
    let pure_water = solution.reagent_quantity(&ReagentId::new("Water"));
    let counts = recipes::counts(items.into_iter().filter_map(|item| {
        let id = world.get::<MetaData>(item)?.prototype.as_deref()?;
        Some((id.to_owned(), world.get::<Stack>(item).map_or(1, |s| s.count)))
    }));
    let Some(recipe) = world.get_resource::<Prototypes>()
        .and_then(|p| recipes::choose(p, &counts, pure_water)) else { return; };
    let started_at = now(world);
    let sound = SoundSpecifier::path(BUBBLES).with_params(AudioParams { max_distance: 3.0, looped: true, ..Default::default() });
    let stream = world.play_entity_stream(&sound, barrel, None);
    world.entity_mut(barrel).insert(Batch { started_at, recipe, stream });
    set_working(world, barrel, true);
    let text = loc(world, "alchoholmaking-started", &[]);
    world.popup_entity(&text, barrel, PopupType::Small);
}

fn stop(world: &mut World, barrel: Entity) {
    let Some(batch) = world.get::<Batch>(barrel).cloned() else { return; };
    if let Some(stream) = batch.stream { world.stop_net_stream(stream); }
    world.entity_mut(barrel).remove::<Batch>();
    set_working(world, barrel, false);
}

fn finish(world: &mut World, barrel: Entity, batch: &Batch, mature: bool) {
    let product = if mature { &batch.recipe.result } else { &batch.recipe.immature };
    if let Some(solution) = solution_container::try_get_solution(world, barrel, "drink") {
        solution_container::modify(world, solution, |liquid, _| {
            let water = ReagentId::new("Water");
            let amount = liquid.reagent_quantity(&water);
            liquid.remove_reagent(&water, amount, false);
            liquid.add_reagent(ReagentId::new(product.as_str()), batch.recipe.amount);
        });
    }
    for ingredient in ingredients(world, barrel) { world.queue_delete(ingredient); }
    stop(world, barrel);
    if mature {
        let text = loc(world, "alchoholmaking-finished", &[]);
        world.popup_entity(&text, barrel, PopupType::Small);
    }
}

fn opened(world: &mut World, barrel: Entity, _: &mut OpenableOpened) {
    set_storage(world, barrel, true);
    let Some(batch) = world.get::<Batch>(barrel).cloned() else { return; };
    if now(world).saturating_sub(batch.started_at) < GRACE {
        stop(world, barrel);
    } else {
        finish(world, barrel, &batch, false);
    }
}

fn closed(world: &mut World, barrel: Entity, _: &mut OpenableClosed) {
    set_storage(world, barrel, false);
    world.close_ui_for_all(barrel, STORAGE_UI_KEY);
    start(world, barrel);
}

fn update(world: &mut World) {
    let now = now(world);
    let due: Vec<_> = world.query_filtered::<(Entity, &Batch), Without<Paused>>().iter(world)
        .filter(|(_, b)| now.saturating_sub(b.started_at) >= b.recipe.duration)
        .map(|(id, batch)| (id, batch.clone())).collect();
    for (barrel, batch) in due { finish(world, barrel, &batch, true); }
}

pub(super) fn install(world: &mut World, side: Side) {
    world.register_data_component::<Alchoholmaking>();
    if !side.is_server() { return; }
    world.subscribe::<Alchoholmaking, MapInit>(|world, barrel, _| {
        if let Some(storage) = world.get::<Storage>(barrel) {
            let policy = StoragePolicy { click_insert: storage.click_insert, open_on_activate: storage.open_on_activate };
            world.entity_mut(barrel).insert(policy);
            let open = !openable::closed(world, barrel);
            set_storage(world, barrel, open);
        }
        set_working(world, barrel, false);
    });
    world.subscribe::<Alchoholmaking, OpenableOpened>(opened);
    world.subscribe::<Alchoholmaking, OpenableClosed>(closed);
    world.subscribe::<Alchoholmaking, EntityTerminating>(|world, barrel, _| stop(world, barrel));
    world.subscribe::<Alchoholmaking, astrocore_ecs::EntityUnpaused>(|world, barrel, evt| {
        if let Some(mut batch) = world.get_mut::<Batch>(barrel) {
            batch.started_at = batch.started_at.saturating_add(evt.paused_for);
        }
    });
    world.add_game_systems(Update, update);
}

#[cfg(test)]
mod tests;
