//! Обновление визуала после применения состояния CEPlant/CEPlantProducing.
//! Источник: Content.Client/_CE/Farming/CEClientFarmingSystem.cs
//! @ bb84097c31a1bab3c6d1712fb9aab865ca1e56c4.
//! Пока передаётся полное состояние компонентов, без дельт по полям.

use astrocore_ecs::LifecycleWorldExt;
use astrocore_net::{NetComponent, NetError, WriteContext};
use bevy_ecs::{component::{Component, Mutable}, entity::Entity, world::World};
use serde::{Serialize, de::DeserializeOwned};

use super::{growth::Plant, produce::Producing};

fn write(value: &impl Serialize, out: &mut Vec<u8>) {
    if let Ok(bytes) = postcard::to_extend(value, std::mem::take(out)) {
        *out = bytes;
    }
}

fn apply<T>(world: &mut World, entity: Entity, bytes: &[u8]) -> Result<(), NetError>
where
    T: Component<Mutability = Mutable> + DeserializeOwned,
{
    let value = postcard::from_bytes::<T>(bytes)?;
    if let Some(mut current) = world.get_mut::<T>(entity) {
        *current = value;
    } else {
        world.add_comp(entity, value);
    }
    #[cfg(feature = "client")]
    super::visuals::queue_update(world, entity);
    Ok(())
}

macro_rules! plant_net_state {
    ($ty:ty, $name:literal) => {
        impl NetComponent for $ty {
            const NAME: &'static str = $name;

            fn write(&self, _: &World, _: Entity, _: &WriteContext, out: &mut Vec<u8>) {
                write(self, out);
            }

            fn apply(world: &mut World, entity: Entity, bytes: &[u8]) -> Result<(), NetError> {
                apply::<Self>(world, entity, bytes)
            }
        }
    };
}

plant_net_state!(Plant, "CEPlant");
plant_net_state!(Producing, "CEPlantProducing");
