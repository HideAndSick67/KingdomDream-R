//! Content.Server/Nutrition/{EntitySystems/SliceableFoodSystem,Components/SliceableFoodComponent}.cs
//! KingdomDream @ bb84097c31a1bab3c6d1712fb9aab865ca1e56c4.
//! Старый компонент SliceableFood использует нож и делит текущий раствор, не меняя ToolRefinable.

use astrocore_audio::{AudioWorldExt, SoundSpecifier};
use astrocore_ecs::{ComponentInit, EventWorldExt, LifecycleWorldExt, RegistryWorldExt};
use astrocore_map::{ContainerWorldExt, TransformWorldExt};
use astrocore_math::{Angle, Vec2};
use astrocore_physics::PhysicsWorldExt;
use bevy_ecs::{component::Component, entity::Entity, world::World};
use serde::{Deserialize, Serialize};

use crate::{Side, destructible, do_after::{DoAfterArgs, DoAfterDone, DoAfterWorldExt},
    entity_effects::spawn_next_to, fixed_point::FixedPoint2, ingestion::{Edible, Utensil, UtensilType},
    interaction::InteractUsing, random::random, solution::Solution, solution_container as containers};

mod additional;

#[derive(Component, Debug, Clone, Deserialize, Serialize)]
#[serde(default, rename_all = "camelCase")]
struct SliceableFood {
    slice: Option<String>,
    sound: SoundSpecifier,
    count: u16,
    slice_time: f32,
    // Присутствует в исходном YAML, но C# не использует этот параметр.
    spawn_offset: f32,
}

impl Default for SliceableFood {
    fn default() -> Self {
        Self { slice: None, sound: SoundSpecifier::path("/Audio/Items/Culinary/chop.ogg"),
            count: 5, slice_time: 1.0, spawn_offset: 0.5 }
    }
}

#[derive(Debug, Clone)]
struct SliceFood;

#[derive(Component)]
struct Sliced;

#[derive(Debug)]
pub(super) struct SliceFinished;

fn is_knife(world: &World, item: Entity) -> bool {
    world.get::<Utensil>(item).is_some_and(|tool| tool.types.has_any(UtensilType::KNIFE))
}

fn initialize(world: &mut World, food: Entity) {
    if world.get::<Edible>(food).is_none() {
        world.entity_mut(food).insert(Edible {
            solution: "food".into(), destroy_on_empty: true, trash: Vec::new(),
            transfer_amount: Some(FixedPoint2::new(5)), utensil: UtensilType::FORK,
            utensil_required: false, requires_special_digestion: false,
            delay: 1.0, force_feed_delay: 3.0, require_dead: true, use_sound: None,
            edible: "Food".into(),
        });
    }
    if let Some(name) = world.get::<Edible>(food).map(|e| e.solution.clone()) {
        containers::ensure_solution(world, food, &name);
    }
}

fn begin(world: &mut World, food: Entity, action: &mut InteractUsing) {
    if action.handled || world.get::<Sliced>(food).is_some() || !is_knife(world, action.used) {
        return;
    }
    let Some(data) = world.get::<SliceableFood>(food) else { return; };
    let mut args = DoAfterArgs::new(action.user, f64::from(data.slice_time), Some(food),
        Some(action.used), Some(food));
    args.break_on_damage = true;
    args.break_on_move = true;
    args.need_hand = true;
    action.handled = world.try_start_do_after(args, SliceFood).ok();
}

fn portion(volume: FixedPoint2, count: u16) -> Option<FixedPoint2> {
    (count > 0).then(|| volume / FixedPoint2::new(i32::from(count)))
}

fn fill(world: &mut World, item: Entity, mut incoming: Solution) {
    let Some(name) = world.get::<Edible>(item).map(|edible| edible.solution.clone()) else { return; };
    let Some(target) = containers::try_get_solution(world, item, &name) else { return; };
    containers::remove_all_solution(world, target);
    let Some(available) = containers::solution(world, target).map(Solution::available_volume) else { return; };
    let part = incoming.split(available);
    containers::try_add_solution(world, target, &part);
}

fn finish(world: &mut World, food: Entity, action: &mut DoAfterDone<SliceFood>) {
    if action.cancelled || action.handled || action.target != Some(food)
        || world.get::<Sliced>(food).is_some() || !action.used.is_some_and(|used| is_knife(world, used))
    { return; }
    let (Some(cfg), Some(name)) = (world.get::<SliceableFood>(food).cloned(),
        world.get::<Edible>(food).map(|edible| edible.solution.clone())) else { return; };
    let Some(id) = cfg.slice.as_deref().filter(|s| !s.is_empty()) else { return; };
    let Some((source, liquid)) = containers::solution_named(world, food, &name) else { return; };
    let Some(volume) = portion(liquid.volume, cfg.count) else { return; };
    let mut pieces = Vec::with_capacity(usize::from(cfg.count));
    for _ in 0..cfg.count {
        let Some(piece) = spawn_next_to(world, id, food) else {
            for piece in pieces { world.queue_delete(piece); }
            return;
        };
        pieces.push(piece);
    }
    world.entity_mut(food).insert(Sliced);
    let bin = world.containing_container(food).map(|c| (c.owner, c.id.to_string()));
    for piece in pieces {
        if let Some(at) = world.coordinates(piece) {
            let _ = world.set_coordinates(piece, at, Some(Angle::ZERO));
        }
        if let Some((owner, id)) = &bin {
            let _ = world.insert_into_container(piece, *owner, id);
        }
        if !world.is_in_container_or_nested(piece) {
            let (x, y) = random(world).next_vector2(2.0, 2.5);
            world.set_linear_velocity(piece, Vec2::new(x, y));
        }
        let liquid = containers::split_solution(world, source, volume);
        fill(world, piece, liquid);
    }
    if let Some(at) = world.map_coordinates(food) {
        let mut params = cfg.sound.params();
        params.volume = -2.0;
        world.play_at(&cfg.sound.with_params(params), at, None);
    }
    world.raise(food, &mut SliceFinished);
    destructible::destroy_entity(world, food);
    action.handled = true;
}

pub(crate) fn install(world: &mut World, side: Side) {
    world.register_data_component::<SliceableFood>();
    additional::install(world, side);
    if !side.is_server() { return; }
    world.subscribe::<SliceableFood, ComponentInit>(|world, food, _| initialize(world, food));
    world.subscribe::<SliceableFood, InteractUsing>(begin);
    world.subscribe::<SliceableFood, DoAfterDone<SliceFood>>(finish);
}

#[cfg(test)]
#[path = "slicing_tests.rs"]
mod tests;
