//! RandomizeBehaviour, Content.Client/Light/{Components/LightBehaviourComponent,
//! EntitySystems/LightBehaviorSystem}.cs и _CE/Power/CEClientPowerSystem.cs,
//! KingdomDream @ bb84097c31a1bab3c6d1712fb9aab865ca1e56c4. Нативный вариант только для искр _CE.
//! Нет пока: других типов и свойств LightBehaviour и синхронизации случайных фаз.

use astrocore_ecs::RegistryWorldExt;
use bevy_ecs::{component::Component, world::World};
use serde::{Deserialize, Serialize};

#[derive(Component, Debug, Default, Deserialize, Serialize)]
#[serde(default)]
struct CEPowerSparkFlicker {
    automatic: bool,
}

pub(crate) fn install(world: &mut World) {
    world.register_data_component::<CEPowerSparkFlicker>();
}

#[cfg(feature = "client")]
mod view {
    use astrocore_client::Game;
    use astrocore_ecs::Paused;
    use astrocore_light::PointLight;
    use astrocore_net::{AppearanceValue, AppearanceWorldExt};
    use bevy::prelude::{Res, ResMut, Time};
    use bevy_ecs::{component::Component, entity::Entity, query::Without, world::World};

    use super::CEPowerSparkFlicker;
    use crate::{ce::energy_leak::ACTIVE, random::random};

    #[derive(Component, Clone, Copy)]
    struct Track {
        from: f32,
        to: f32,
        elapsed: f32,
        duration: f32,
    }

    impl Track {
        fn sample(self) -> f32 {
            if self.elapsed < self.duration * 0.5 { self.from } else { self.to }
        }
    }

    fn next_track(world: &mut World, from: f32, elapsed: f32) -> Track {
        let mut rng = random(world);
        Track {
            from,
            to: rng.next_f32_range(0.0, 3.0),
            elapsed,
            duration: rng.next_f32_range(0.02, 0.06),
        }
    }

    pub(crate) fn animate(time: Res<Time>, mut game: ResMut<Game>) {
        let world = &mut game.0;
        let dt = time.delta_secs().clamp(0.0, 0.25);
        let changed: Vec<_> = world.query_filtered::<
            (Entity, &CEPowerSparkFlicker, &PointLight, Option<&Track>), Without<Paused>,
        >().iter(world).filter_map(|(entity, marker, light, track)| {
            let active = marker.automatic || matches!(
                world.appearance(entity, ACTIVE),
                Some(AppearanceValue::Bool(true)),
            );
            (active || track.is_some()).then_some((entity, active, light.energy, track.copied()))
        }).collect();

        for (entity, active, energy, track) in changed {
            if !active {
                // Исходное StopLightBehaviour не сбрасывает свойства света.
                world.entity_mut(entity).remove::<Track>();
                continue;
            }
            let mut track = track.unwrap_or_else(|| next_track(world, energy, 0.0));
            track.elapsed += dt;
            while track.elapsed >= track.duration {
                track = next_track(world, track.to, track.elapsed - track.duration);
            }
            if let Some(mut light) = world.get_mut::<PointLight>(entity) {
                light.enabled = true;
                light.energy = track.sample();
            }
            world.entity_mut(entity).insert(track);
        }
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn nearest_interpolation_switches_at_half_the_segment() {
            let mut track = Track { from: 0.5, to: 2.5, elapsed: 0.019, duration: 0.04 };
            assert_eq!(track.sample(), 0.5);
            track.elapsed = 0.02;
            assert_eq!(track.sample(), 2.5);
        }
    }
}

#[cfg(feature = "client")]
pub(crate) use view::animate;
