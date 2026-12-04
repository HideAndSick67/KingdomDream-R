//! Линейное изменение радиуса и яркости расходуемых светильников.
//! Источник: `Content.Client/Light/Components/LightBehaviourComponent.cs`,
//! FadeBehaviour @ bb84097c31a1bab3c6d1712fb9aab865ca1e56c4.
//! Нет пока: случайные, циклические и нелинейные анимации.

use astrocore_data::DataNode;
use astrocore_ecs::MetaData;
use astrocore_prototypes::Prototypes;
use bevy_ecs::{entity::Entity, world::World};

#[derive(Clone, Copy)]
pub(super) enum Property {
    Radius,
    Energy,
}

pub(super) struct Track {
    pub(super) property: Property,
    start: f32,
    end: f32,
    duration: f32,
}

impl Track {
    pub(super) fn value_at(&self, elapsed: f32) -> f32 {
        let fraction = (elapsed / self.duration).clamp(0.0, 1.0);
        self.start + (self.end - self.start) * fraction
    }
}

pub(super) fn tracks(world: &World, entity: Entity, behavior: &str) -> Vec<Track> {
    if behavior.is_empty() {
        return Vec::new();
    }
    let Some(nodes) = world.get::<MetaData>(entity)
        .and_then(|meta| meta.prototype.as_deref())
        .and_then(|id| world.get_resource::<Prototypes>()?.entity_or_abstract(id))
        .and_then(|prototype| prototype.component("LightBehaviour"))
        .and_then(|component| component.get("behaviours"))
        .and_then(DataNode::as_seq)
    else {
        return Vec::new();
    };
    nodes.iter().filter_map(|node| track(node, behavior)).collect()
}

fn track(node: &DataNode, behavior: &str) -> Option<Track> {
    let text = |key| node.get(key).and_then(DataNode::as_str);
    if node.tag.as_deref() != Some("type:FadeBehaviour")
        || text("id") != Some(behavior)
        || text("interpolate").is_some_and(|name| name != "Linear")
        || ["isLooped", "reverseWhenFinished"].iter()
            .any(|key| text(key).is_some_and(|value| value.eq_ignore_ascii_case("true")))
    {
        return None;
    }
    let number = |key, default| {
        let value = match text(key) {
            Some(value) => value.parse::<f32>().ok()?,
            None => default,
        };
        value.is_finite().then_some(value)
    };
    let duration = number("maxDuration", 2.0)?;
    if duration <= 0.0 || number("minDuration", -1.0)? > 0.0 {
        return None;
    }
    let property = match text("property").unwrap_or("AnimatedRadius") {
        "Radius" | "AnimatedRadius" => Property::Radius,
        "Energy" => Property::Energy,
        _ => return None,
    };
    Some(Track {
        property,
        start: number("startValue", 0.0)?.max(0.0),
        end: number("endValue", 2.0)?.max(0.0),
        duration,
    })
}

#[cfg(test)]
#[path = "fade_tests.rs"]
mod tests;
