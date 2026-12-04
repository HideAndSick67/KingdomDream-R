//! Промышленная дробилка: Content.Server/_CE/Recycler/CERecyclerSystem.cs
//! и Content.Shared/_CE/Recycler/CERecyclerComponent.cs,
//! KingdomDream @ bb84097c31a1bab3c6d1712fb9aab865ca1e56c4.
//! Нет пока: подсказок направления в режиме маппинга.

use std::mem;

use astrocore_audio::{AudioParams, AudioWorldExt, SoundSpecifier};
use astrocore_ecs::{EventWorldExt, GameWorldExt, RegistryWorldExt, Update};
use astrocore_map::{EntityCoordinates, Transform, TransformWorldExt};
use astrocore_physics::StartCollide;
use bevy_ecs::{component::Component, entity::Entity, resource::Resource, world::World};
use serde::{Deserialize, Serialize};

use crate::ambient_sound::set_ambience;
use crate::damage::{DamageSpecifier, DamageableWorldExt};
use crate::destructible::{destroy_entity, is_destroyed};
use crate::fixed_point::FixedPoint2;
use crate::materials::{MaterialStorage, eject_material, try_change_material_amounts};
use crate::power::{PowerChanged, is_powered};
use crate::pricing::PhysicalComposition;
use crate::stack::StackWorldExt;
use crate::whitelist::EntityWhitelist;
use crate::Side;

#[derive(Component, Debug, Clone, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
struct CERecycler {
    fixture_id: String,
    whitelist: Option<EntityWhitelist>,
    blacklist: Option<EntityWhitelist>,
    spawn_offset: f32,
    recycle_sound: SoundSpecifier,
    damage: DamageSpecifier,
}

impl Default for CERecycler {
    fn default() -> Self {
        Self {
            fixture_id: "brrt".into(),
            whitelist: None,
            blacklist: None,
            spawn_offset: -0.75,
            recycle_sound: SoundSpecifier::path("/Audio/Effects/saw.ogg").with_params(AudioParams {
                variation: Some(0.1),
                ..AudioParams::default()
            }),
            damage: DamageSpecifier::new([("Blunt", FixedPoint2::new(40)), ("Slash", FixedPoint2::new(40))]),
        }
    }
}

#[derive(Resource, Default)]
struct Contacts(Vec<(Entity, Entity)>);

fn collect(world: &mut World, unit: Entity, event: &mut StartCollide) {
    if is_powered(world, unit)
        && world.get::<CERecycler>(unit).is_some_and(|c| c.fixture_id == event.our_fixture)
    {
        // Изменения Transform и удаление предметов выполняются вне обработки контактов.
        world.resource_mut::<Contacts>().0.push((unit, event.other_entity));
    }
}

fn recycle(world: &mut World, unit: Entity, item: Entity) {
    if unit == item || !is_powered(world, unit) || is_destroyed(world, item) {
        return;
    }
    let Some(recycler) = world.get::<CERecycler>(unit).cloned() else {
        return;
    };
    if world.get::<MaterialStorage>(unit).is_none()
        || recycler.whitelist.as_ref().is_some_and(|w| !w.is_valid(world, item))
        || recycler.blacklist.as_ref().is_some_and(|b| b.is_valid(world, item))
    {
        return;
    }
    let (Some(unit_at), Some(item_at), Some(coords), Some(transform)) = (
        world.map_coordinates(unit),
        world.map_coordinates(item),
        world.coordinates(unit),
        world.get::<Transform>(unit),
    ) else {
        return;
    };
    if unit_at.map != item_at.map || unit_at.z != item_at.z {
        return;
    }
    let out = EntityCoordinates::on_level(
        coords.parent,
        coords.position + transform.local_rotation().to_world_vec() * recycler.spawn_offset,
        coords.z,
    );
    world.play_at(&recycler.recycle_sound, unit_at, None);
    let _ = world.change_damage(item, &recycler.damage, false, true, None);

    if let Some(composition) = world.get::<PhysicalComposition>(item) {
        let count = world.stack_count(item);
        let materials = composition.material_composition.iter()
            .map(|(id, amount)| (id.clone(), amount.saturating_mul(count)))
            .collect();
        let _ = try_change_material_amounts(world, unit, &materials, false);
        let ids: Vec<_> = world.get::<MaterialStorage>(unit).into_iter()
            .flat_map(|storage| storage.storage.keys().cloned())
            .collect();
        for id in ids {
            let _ = eject_material(world, unit, &id, None, Some(out));
        }
        if !is_destroyed(world, item) {
            destroy_entity(world, item);
        }
    } else if !is_destroyed(world, item) {
        let _ = world.set_coordinates(item, out, None);
    }
}

fn process_contacts(world: &mut World) {
    let contacts = mem::take(&mut world.resource_mut::<Contacts>().0);
    let mut seen = std::collections::HashSet::new();
    for (unit, item) in contacts {
        if seen.insert((unit, item)) {
            recycle(world, unit, item);
        }
    }
}

pub(crate) fn install(world: &mut World, side: Side) {
    world.register_data_component::<CERecycler>();
    if side.is_server() {
        world.init_resource::<Contacts>();
        world.subscribe::<CERecycler, StartCollide>(collect);
        world.subscribe::<CERecycler, PowerChanged>(|world, unit, event| {
            set_ambience(world, unit, event.powered);
        });
        world.add_game_systems(Update, process_contacts);
    }
}
