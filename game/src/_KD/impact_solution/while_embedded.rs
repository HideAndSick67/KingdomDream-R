//! Content.Server/Chemistry/{Components/SolutionInjectWhileEmbeddedComponent,
//! EntitySystems/SolutionInjectWhileEmbeddedSystem}.cs, KingdomDream @ bb84097c31a1bab3c6d1712fb9aab865ca1e56c4.
//! Отсчёт идёт с MapInit и не сбрасывается при попадании или извлечении.

use astrocore_ecs::{EntityUnpaused, EventWorldExt, GameTime, GameWorldExt, MapInit, Paused, RegistryWorldExt, Update};
use bevy_ecs::{component::Component, entity::Entity, query::Without, world::World};
use serde::{Deserialize, Serialize};

use crate::{Side, projectiles::EmbeddableProjectile};

use super::{Settings, inject};

const fn default_interval() -> f64 {
    3.0
}

#[derive(Component, Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
struct SolutionInjectWhileEmbedded {
    #[serde(flatten)]
    settings: Settings,
    #[serde(default = "default_interval", deserialize_with = "crate::signal_timer::seconds")]
    update_interval: f64,
    #[serde(default)]
    next_update: f64,
}

fn tick(world: &mut World) {
    let now = world.resource::<GameTime>().cur_time().as_secs_f64();
    let mut query = world.query_filtered::<(Entity, &SolutionInjectWhileEmbedded, &EmbeddableProjectile), Without<Paused>>();
    let due: Vec<_> = query.iter(world).filter_map(|(item, delivery, projectile)| {
        if delivery.update_interval <= 0.0 || !delivery.update_interval.is_finite() || now < delivery.next_update {
            return None;
        }
        let injection = projectile.embedded_into.map(|target| (target, delivery.settings.clone()));
        Some((item, delivery.next_update + delivery.update_interval, injection))
    }).collect();
    for (item, next, injection) in due {
        if let Some(mut delivery) = world.get_mut::<SolutionInjectWhileEmbedded>(item) {
            delivery.next_update = next;
        }
        // Состояние вложения могло измениться в обработчике предыдущей инъекции.
        if let Some((target, settings)) = injection
            && world.get::<EmbeddableProjectile>(item).is_some_and(|projectile| projectile.embedded_into == Some(target))
        {
            inject(world, item, settings, &[target], None);
        }
    }
}

pub(super) fn install(world: &mut World, side: Side) {
    world.register_data_component::<SolutionInjectWhileEmbedded>();
    if !side.is_server() {
        return;
    }
    world.subscribe::<SolutionInjectWhileEmbedded, MapInit>(|world, item, _| {
        let now = world.resource::<GameTime>().cur_time().as_secs_f64();
        if let Some(mut delivery) = world.get_mut::<SolutionInjectWhileEmbedded>(item) {
            delivery.next_update = now + delivery.update_interval;
        }
    });
    world.subscribe::<SolutionInjectWhileEmbedded, EntityUnpaused>(|world, item, event| {
        if let Some(mut delivery) = world.get_mut::<SolutionInjectWhileEmbedded>(item) {
            delivery.next_update += event.paused_for.as_secs_f64();
        }
    });
    world.add_game_systems(Update, tick);
}

#[cfg(test)]
mod tests;
