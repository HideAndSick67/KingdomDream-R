//! Клиентское затухание PointLight по двум ключам, от исходной энергии до нуля.
//! Референс: `Content.Client/Light/{Components/LightFadeComponent,EntitySystems/LightFadeSystem}.cs`
//! KingdomDream @ bb84097c31a1bab3c6d1712fb9aab865ca1e56c4; кубический трек RobustToolbox
//! @ b6ddb30dd86d34f6772b7b063eca0438a82ce47b.
//! Нет пока: синхронизации фазы с серверными межэтажными проекциями.

use astrocore_ecs::RegistryWorldExt;
use bevy_ecs::component::Component;
use bevy_ecs::world::World;
use serde::{Deserialize, Serialize};

use crate::Side;

fn default_duration() -> f32 {
    0.5
}

#[derive(Component, Debug, Clone, Copy, Serialize, Deserialize)]
struct LightFade {
    #[serde(default = "default_duration")]
    duration: f32,
}

pub(crate) fn install(world: &mut World, side: Side) {
    world.register_data_component::<LightFade>();
    if !side.is_server() {
        #[cfg(feature = "client")]
        view::install(world);
    }
}

#[cfg(feature = "client")]
mod view {
    use astrocore_client::Game;
    use astrocore_ecs::{ComponentStartup, EventWorldExt};
    use astrocore_light::PointLight;
    use bevy::prelude::*;
    use bevy_ecs::entity::Entity as GameEntity;

    use super::{Component, LightFade, World};

    #[derive(Component, Debug, Clone, Copy)]
    struct Playback {
        energy: f32,
        elapsed: f32,
        duration: f32,
    }

    pub(super) fn install(world: &mut World) {
        world.subscribe::<LightFade, ComponentStartup>(|world, entity, _| {
            let (Some(fade), Some(light)) = (
                world.get::<LightFade>(entity),
                world.get::<PointLight>(entity),
            ) else {
                return;
            };
            let playback = Playback {
                energy: light.energy,
                elapsed: 0.0,
                duration: fade.duration,
            };
            world.entity_mut(entity).insert(playback);
        });
    }

    fn fade_energy(energy: f32, t: f32) -> f32 {
        // Два ключа Catmull–Rom: крайние опорные значения совпадают с ключами.
        energy * (1.0 - 0.5 * t * (1.0 + t * (3.0 - 2.0 * t)))
    }

    fn animate(time: Res<Time>, mut game: ResMut<Game>) {
        let world = &mut game.0;
        let mut finished = Vec::new();
        for (entity, mut fade, light, source) in world
            .query::<(GameEntity, &mut Playback, Option<&mut PointLight>, Option<&LightFade>)>()
            .iter_mut(world)
        {
            let (Some(mut light), Some(_)) = (light, source) else {
                finished.push(entity);
                continue;
            };
            fade.elapsed += time.delta_secs();
            if !fade.duration.is_finite() || fade.duration <= fade.elapsed {
                light.energy = 0.0;
                finished.push(entity);
            } else {
                light.energy = fade_energy(fade.energy, fade.elapsed / fade.duration);
            }
        }
        for entity in finished {
            world.entity_mut(entity).remove::<Playback>();
        }
    }

    pub struct LightFadeViewPlugin;

    impl Plugin for LightFadeViewPlugin {
        fn build(&self, app: &mut App) {
            app.add_systems(Update, (animate, crate::ce::spark_flicker::animate));
        }
    }
}

#[cfg(feature = "client")]
pub use view::LightFadeViewPlugin;
