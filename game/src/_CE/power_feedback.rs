//! Звук и свет под питанием: Content.Shared/_CE/Power/CESharedPowerSystem.cs,
//! KingdomDream @ bb84097c31a1bab3c6d1712fb9aab865ca1e56c4.

use astrocore_ecs::{EventWorldExt, RegistryWorldExt};
use astrocore_light::PointLight;
use bevy_ecs::{component::Component, world::World};
use serde::{Deserialize, Serialize};

use crate::{Side, ambient_sound::set_ambience, power::PowerChanged};

#[derive(Component, Debug, Default, Serialize, Deserialize)]
struct CEPowerAmbientSound {}

#[derive(Component, Debug, Default, Serialize, Deserialize)]
struct CEPowerPointLight {}

pub(crate) fn install(world: &mut World, side: Side) {
    world.register_data_component::<CEPowerAmbientSound>();
    world.register_data_component::<CEPowerPointLight>();
    if side.is_server() {
        world.subscribe::<CEPowerAmbientSound, PowerChanged>(|world, entity, event| {
            set_ambience(world, entity, event.powered);
        });
        world.subscribe::<CEPowerPointLight, PowerChanged>(|world, entity, event| {
            if let Some(mut light) = world.get_mut::<PointLight>(entity) {
                light.enabled = event.powered;
            }
        });
    }
}
